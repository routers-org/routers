//! Real-time map matching over NATS and Valkey.
//!
//! `routers_realtime` turns a stream of raw vehicle observations into a durable,
//! revisable history of matched output. [`ingress`] publishes observations to
//! a durable raw journal; an [`orchestrator`] owns each vehicle's continuity,
//! sends transient requests to a stateless [`matcher`], and commits durable
//! output. The [`materializer`] applies committed output to the served view.
//!
//! Bus and checkpoint adapters have in-memory implementations for tests.

extern crate alloc;

pub mod bus;
pub mod event;
pub mod health;
pub mod ingress;
pub mod lifecycle;
pub mod matcher;
pub mod materializer;
pub mod metrics;
pub mod orchestrator;
pub mod partition;
pub mod protocol;
pub mod region;
pub mod secret;
pub mod store;
pub mod telemetry;
pub mod topology;

/// Parses a CLI duration such as `20s`, `500ms` or `1h 30m`.
pub fn parse_duration(s: &str) -> Result<core::time::Duration, jiff::Error> {
    s.parse::<jiff::SignedDuration>()?.try_into()
}

#[cfg(test)]
mod tests {
    use core::time::Duration;

    #[test]
    fn parses_cli_durations() {
        assert_eq!(
            super::parse_duration("500ms").unwrap(),
            Duration::from_millis(500)
        );
        assert_eq!(
            super::parse_duration("15m").unwrap(),
            Duration::from_secs(900)
        );
        assert_eq!(
            super::parse_duration("1h 30m").unwrap(),
            Duration::from_secs(5400)
        );
        assert!(super::parse_duration("-5s").is_err());
    }
}
