//! Realtime Data Viewer
//!
//! Subscribes to the matched event subject on NATS and draws each vehicle's
//! latest matched path on a map, grouped (and coloured) by vehicle id.

#![warn(clippy::all, rust_2018_idioms)]

extern crate alloc;

mod app;
mod plugin;
mod store;

use jiff::SignedDuration;

use anyhow::{Context, Result};
use clap::Parser;
use log::info;
use routers_codec::osm::OsmEntryId;
use routers_realtime::bus::NATSStream;
use routers_realtime::protocol::CommittedOutput;

use crate::app::RealtimeApp;

type E = OsmEntryId;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// URL of the NATS server
    #[arg(short, env, long)]
    nats: String,

    /// The inbound NATS subject to subscribe to, for committed matched output
    /// (the whole matched plane, `events.matched.v1.>`).
    #[arg(short, env, long, default_value = "events.matched.v1.>")]
    inbound_subject: String,

    /// Maximum path points retained per vehicle, across all matched
    /// windows. Whole windows are evicted oldest-first once exceeded.
    #[arg(long, env, default_value = "1000")]
    trace_capacity: usize,

    /// Vehicles with no events for this many seconds are evicted.
    #[arg(long, env, default_value = "120s")]
    idle_ttl: SignedDuration,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();
    env_logger::init();

    let args = Args::parse();
    anyhow::ensure!(
        !args.idle_ttl.is_negative(),
        "--idle-ttl must not be negative"
    );
    info!("realtime viewer started: {:?}", args);

    let client = async_nats::ConnectOptions::new()
        .name("RealtimeViewer")
        .connect(&args.nats)
        .await
        .context("could not connect to NATS")?;

    let subscriber = client
        .subscribe(args.inbound_subject)
        .await
        .context("could not subscribe to NATS subject")?;
    let source = NATSStream::<CommittedOutput<E>>::new(subscriber);

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("realtime viewer")
            .with_inner_size([1500.0, 950.0])
            .with_min_inner_size([600.0, 400.0]),
        ..Default::default()
    };

    // Share the "routers" storage namespace so the Mapbox API key configured
    // in the main viewer applies here too.
    eframe::run_native(
        "routers",
        native_options,
        Box::new(move |ctx| {
            Ok(Box::new(RealtimeApp::new(
                ctx,
                source,
                args.trace_capacity,
                args.idle_ttl.unsigned_abs(),
            )))
        }),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}
