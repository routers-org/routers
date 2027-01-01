use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use log::error;
use serde::{Deserialize, Deserializer, de};

const STORAGE_FORMAT: &str = "%y%m%d";
const REQUEST_FORMAT: &str = "%Y-%m-%d";

#[derive(Copy, Clone, Debug)]
pub struct UtcDate(pub Timestamp);

impl PartialOrd for UtcDate {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

impl PartialEq for UtcDate {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

pub fn format_date(date: &Timestamp) -> String {
    date.strftime(STORAGE_FORMAT).to_string()
}

impl<'de> Deserialize<'de> for UtcDate {
    fn deserialize<D>(deserializer: D) -> Result<UtcDate, D::Error>
    where
        D: Deserializer<'de>,
    {
        match String::deserialize(deserializer) {
            Err(err) => Err(err),
            Ok(date) => match Date::strptime(REQUEST_FORMAT, &date)
                .and_then(|date| date.to_zoned(TimeZone::UTC))
            {
                Err(err) => {
                    error!("{err}");
                    Err(de::Error::custom(err.to_string()))
                }
                Ok(date) => Ok(UtcDate(date.timestamp())),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query::range::DatedRange;

    #[test]
    fn parses_formats_and_filters_by_weekday() {
        let date: UtcDate = serde_json::from_str("\"2024-01-05\"").unwrap();
        assert_eq!(date.0.as_second(), 1_704_412_800);
        assert_eq!(format_date(&date.0), "240105");

        // 2024-01-05 is a Friday (4); 2024-01-06 a Saturday.
        let range: DatedRange = serde_json::from_str(
            r#"{"dates":{"start":"2024-01-01","end":"2024-01-31","variant":"Inclusive"},"days":"4"}"#,
        )
        .unwrap();
        assert!(range.within(1_704_412_800 + 3_600));
        assert!(!range.within(1_704_499_200 + 3_600));
    }
}
