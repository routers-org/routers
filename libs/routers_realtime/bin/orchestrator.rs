//! The partition orchestrator.
//!
//! One orchestrator process owns a disjoint slice of the vehicle partition
//! space and runs one
//! [`PartitionWorker`]
//! per owned partition, with no cross-partition sharing. This binary is only
//! wiring: connect NATS and Valkey, reconcile durable raw/output before any
//! worker reads, recover each partition, and spawn the workers.

extern crate alloc;

use alloc::sync::Arc;
use core::net::SocketAddr;
use core::num::NonZeroUsize;
use core::ops::RangeInclusive;
use jiff::SignedDuration;
use std::collections::HashMap;

use anyhow::{Context as _, Result};
use async_nats::{ConnectOptions, ServerAddr, jetstream};
use clap::Parser;
use tokio::net::TcpListener;
use tracing::{error, info};

use routers_codec::osm::OsmEntryId;
use routers_realtime::bus::core::{CoreAck, CorePublisher, CoreSource};
use routers_realtime::bus::jetstream::{JetStreamAck, JetStreamPublisher, JetStreamSource};
use routers_realtime::health::health_router;
use routers_realtime::lifecycle::{DrainReason, Readiness, ReadyState, Shutdown};
use routers_realtime::matcher::pull::RawBytes;
use routers_realtime::metrics::Metrics;
use routers_realtime::orchestrator::admission::{Admission, AdmissionConfig};
use routers_realtime::orchestrator::commit::{CommitConfig, CommitMode, Committer};
use routers_realtime::orchestrator::dispatch::{DispatchConfig, Dispatcher};
use routers_realtime::orchestrator::recovery::{RecoveryReport, recover_partition};
use routers_realtime::orchestrator::scheduler::SchedulerConfig;
use routers_realtime::orchestrator::sharded::{partition_routes, raw_replay_start, route};
use routers_realtime::orchestrator::worker::{
    CheckpointPolicy, PartitionWorker, WorkerConfig, WorkerStats,
};
use routers_realtime::partition::{PARTITIONS, ShardCount, ShardId};
use routers_realtime::protocol::output::CommittedOutput;
use routers_realtime::protocol::result::SolveResult;
use routers_realtime::region::catalog::Catalog;
use routers_realtime::secret::SecretUrl;
use routers_realtime::store::valkey::{ValkeyCheckpointStore, ValkeyConfig, ValkeyEndpoint};
use routers_realtime::topology::{
    OutputConfig, RawConfig, ensure_output_stream, ensure_raw_stream, raw_shard_consumer,
    raw_stream_index, reply_filter,
};

/// The network entry type the fleet solves against.
type E = OsmEntryId;

/// Raw source fetch size. Broker credit and bounded internal queues remain
/// the ownership bound; this amortises continuous-pull control traffic.
const PARTITION_SOURCE_BATCH: NonZeroUsize = NonZeroUsize::new(64).unwrap();

const DEFAULT_HEALTH_ADDR: &str = "0.0.0.0:9092";

/// One long-lived task owned by the process supervisor.
enum TaskExit {
    Worker {
        partition: u16,
        result: anyhow::Result<WorkerStats>,
    },
    Router {
        plane: &'static str,
        shard: String,
        result: anyhow::Result<()>,
    },
}

/// Validated broker/fleet geometry used for the lifetime of this process.
struct RuntimeLayout {
    partitions: RangeInclusive<u64>,
    shards: ShardCount,
    owned_shards: RangeInclusive<ShardId>,
    queue_capacity: NonZeroUsize,
}

/// "start-end" (inclusive), or a single partition.
fn parse_partitions(s: &str) -> core::result::Result<RangeInclusive<u64>, String> {
    let (start, end) = s.split_once('-').unwrap_or((s, s));

    let start: u64 = start
        .trim()
        .parse()
        .map_err(|e| format!("bad start: {e}"))?;
    let end: u64 = end.trim().parse().map_err(|e| format!("bad end: {e}"))?;

    if start > end {
        return Err(format!("start {start} beyond end {end}"));
    }
    if end >= PARTITIONS {
        return Err(format!("partition {end} outside 0..{PARTITIONS}"));
    }
    Ok(start..=end)
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// URL of the NATS server.
    #[arg(short, env, long)]
    nats: SecretUrl,

    /// Valkey primaries as stable-id=URL, comma-separated. Stable ids must not
    /// change when credentials or network addresses rotate.
    #[arg(short, env, long, value_delimiter = ',')]
    valkey: Vec<ValkeyEndpoint>,

    /// Path to the region catalog (TOML): regions, graph versions, and cell coverage.
    #[arg(short, env, long)]
    catalog: std::path::PathBuf,

    /// The vehicle partitions this pod owns, as an inclusive range ("0-255"); or derive from --pod-name and --fleet.
    #[arg(short, env, long, value_parser = parse_partitions, conflicts_with_all = ["pod_name", "fleet"])]
    partitions: Option<RangeInclusive<u64>>,

    /// This pod's StatefulSet name (e.g. `orchestrator-3`); the trailing ordinal picks its slice. Pair with --fleet.
    #[arg(long, env = "POD_NAME", requires = "fleet")]
    pod_name: Option<String>,

    /// Total pods in the StatefulSet; every pod must be given the same value.
    #[arg(long, env, requires = "pod_name")]
    fleet: Option<u64>,

    /// How many raw streams the partition space divides across, fleet-wide (fixed config, not a tuning knob).
    #[arg(long, env, default_value_t = 4)]
    streams: u64,

    /// Fixed number of broker consumer shards. Must divide 1024 and divide evenly across raw streams.
    #[arg(long, env, default_value_t = 64)]
    shards: u16,

    /// Bounded deliveries waiting for each partition worker from each shared durable.
    #[arg(long, env, default_value_t = 8)]
    shard_queue_capacity: usize,

    /// How long the raw journal retains an event — the bound on how far recovery can rewind.
    #[arg(long, env, default_value = "15m")]
    raw_retention: SignedDuration,

    /// Unacknowledged raw events each partition's consumer may hold; the stream buffers, nothing is dropped.
    #[arg(long, env, default_value_t = 8)]
    raw_max_ack_pending: i64,

    /// How long the broker waits for a raw ack before redelivering.
    #[arg(long, env, default_value = "60s")]
    raw_ack_wait: SignedDuration,

    /// How long committed matched output is retained for materialisers and observers to catch up.
    #[arg(long, env, default_value = "15m")]
    output_retention: SignedDuration,

    /// How long a committed checkpoint survives without a fresh commit.
    #[arg(long, env, default_value = "10m")]
    checkpoint_ttl: SignedDuration,

    /// Most solve jobs that may be outstanding across the whole process.
    #[arg(long, env, default_value_t = 4096)]
    admit_global_jobs: u64,

    /// Most solve-job bytes that may be outstanding across the whole process.
    #[arg(long, env, default_value_t = 512 * 1024 * 1024)]
    admit_global_bytes: u64,

    /// Default per-region ceiling on outstanding solve jobs.
    #[arg(long, env, default_value_t = 1024)]
    admit_region_jobs: u64,

    /// Default per-region ceiling on outstanding solve-job bytes.
    #[arg(long, env, default_value_t = 128 * 1024 * 1024)]
    admit_region_bytes: u64,

    /// The largest time gap between committed observations that still continues one journey; a larger gap resets the segment.
    #[arg(long, env, default_value = "120s")]
    gap: SignedDuration,

    /// The largest straight-line jump (metres) not treated as a teleport.
    #[arg(long, env, default_value_t = 2_000.0)]
    jump_distance: f64,

    /// Most early solve results parked per vehicle before further ones are dropped.
    #[arg(long, env, default_value_t = 4)]
    parked_limit: usize,

    /// How long a vehicle may sit idle before its checkpoint is evicted from the worker's local map.
    #[arg(long, env, default_value = "10m")]
    idle_ttl: SignedDuration,

    /// How long shutdown waits for in-flight commits to quiesce before the worker returns.
    #[arg(long, env, default_value = "20s")]
    grace: SignedDuration,

    /// How long a publish waits for the broker's ack before being retried byte-identically.
    #[arg(long, env, default_value = "5s")]
    ack_timeout: SignedDuration,

    /// Address for Kubernetes liveness and readiness probes.
    #[arg(long, env, default_value = DEFAULT_HEALTH_ADDR)]
    health_addr: SocketAddr,

    /// How commits become durable. `direct` publishes then compare-and-sets the
    /// checkpoint in one store round trip and relies on deterministic re-solves
    /// for crash recovery; `staged` keeps the prepare → publish → promote record;
    /// `deferred` publishes only and persists checkpoints periodically (see
    /// `--checkpoint-every`), replaying unpersisted commits after a crash.
    #[arg(long, env, value_enum, default_value_t = CommitModeArg::Direct)]
    commit_mode: CommitModeArg,

    /// With `--commit-mode deferred`: unpersisted commits that make a vehicle's
    /// checkpoint due.
    #[arg(long, env, default_value_t = 16)]
    checkpoint_every: usize,

    /// With `--commit-mode deferred`: the oldest an unpersisted commit may get
    /// before its vehicle's checkpoint is due. Bounds replay after a crash;
    /// raw retention must comfortably exceed it.
    #[arg(long, env, default_value = "2s")]
    checkpoint_interval: SignedDuration,

    /// With `--commit-mode deferred`: checkpoint persists in flight per partition.
    #[arg(long, env, default_value_t = 32)]
    checkpoint_in_flight: usize,

    /// How long a trip-less request to a vehicle's sticky matcher may go
    /// unanswered before the full request is resent to the matcher queue group.
    #[arg(long, env, default_value = "500ms")]
    sticky_request_retry: SignedDuration,
}

/// The command-line spelling of [`CommitMode`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum CommitModeArg {
    Direct,
    Staged,
    Deferred,
}

/// The commit policy every committer in this process shares.
fn commit_config(args: &Args) -> CommitConfig {
    CommitConfig {
        mode: match args.commit_mode {
            CommitModeArg::Direct => CommitMode::Direct,
            CommitModeArg::Staged => CommitMode::Staged,
            CommitModeArg::Deferred => CommitMode::Deferred,
        },
        ..CommitConfig::default()
    }
}

/// The slice of the partition space this pod owns; explicit, or derived from its
/// StatefulSet identity (contiguous ordinal blocks, last pod takes the remainder).
fn owned_partitions(args: &Args) -> Result<RangeInclusive<u64>> {
    if let Some(partitions) = &args.partitions {
        return Ok(partitions.clone());
    }

    let (Some(name), Some(fleet)) = (&args.pod_name, args.fleet) else {
        anyhow::bail!("provide --partitions, or --pod-name with --fleet");
    };
    anyhow::ensure!(
        (1..=PARTITIONS).contains(&fleet),
        "fleet size {fleet} outside 1..={PARTITIONS}"
    );

    let ordinal: u64 = name
        .rsplit('-')
        .next()
        .unwrap_or_default()
        .parse()
        .with_context(|| format!("pod name {name:?} carries no trailing ordinal"))?;
    anyhow::ensure!(
        ordinal < fleet,
        "ordinal {ordinal} outside fleet of {fleet}"
    );

    let chunk = PARTITIONS / fleet;
    let start = ordinal * chunk;
    let end = if ordinal == fleet - 1 {
        PARTITIONS - 1
    } else {
        (ordinal + 1) * chunk - 1
    };
    Ok(start..=end)
}

/// Validate the fixed shard layout before opening any external connection.
fn runtime_layout(args: &Args) -> Result<RuntimeLayout> {
    let partitions = owned_partitions(args)?;
    let shards = ShardCount::new(args.shards).map_err(anyhow::Error::msg)?;
    shards
        .validate_streams(args.streams)
        .map_err(anyhow::Error::msg)?;
    if let Some(fleet) = args.fleet {
        anyhow::ensure!(
            u64::from(shards.get()) % fleet == 0,
            "consumer shards ({}) must divide evenly across fleet replicas ({fleet})",
            shards.get()
        );
    }
    let owned_shards = shards
        .owned_shards(&partitions)
        .map_err(anyhow::Error::msg)?;
    let queue_capacity = NonZeroUsize::new(args.shard_queue_capacity)
        .context("shard queue capacity must be non-zero")?;
    anyhow::ensure!(
        args.raw_max_ack_pending > 0,
        "raw max_ack_pending must be positive"
    );
    let shard_credit = u64::try_from(args.raw_max_ack_pending)?
        .checked_mul(u64::from(shards.width()))
        .context("raw shard max_ack_pending overflows")?;
    let pending_limit = u64::try_from(SchedulerConfig::default().pending_limit)
        .context("per-vehicle pending limit does not fit u64")?;
    anyhow::ensure!(
        shard_credit <= pending_limit,
        "raw shard max_ack_pending ({shard_credit}) exceeds the per-vehicle pending limit ({pending_limit}); a full vehicle queue could redeliver observations out of order"
    );
    Ok(RuntimeLayout {
        partitions,
        shards,
        owned_shards,
        queue_capacity,
    })
}

/// The static per-worker configuration derived from the CLI args.
fn worker_config(args: &Args, partition: u16) -> WorkerConfig {
    WorkerConfig {
        scheduler: SchedulerConfig {
            idle_ttl: args.idle_ttl.unsigned_abs(),
            ..SchedulerConfig::default()
        },
        parked_limit: args.parked_limit,
        dispatch: dispatch_config(args),
        commit: commit_config(args),
        grace: args.grace.unsigned_abs(),
        sticky_retry: args.sticky_request_retry.unsigned_abs(),
        checkpoint: CheckpointPolicy {
            every: args.checkpoint_every.max(1),
            interval: args.checkpoint_interval.unsigned_abs(),
            in_flight: args.checkpoint_in_flight.max(1),
        },
        ..WorkerConfig::new(partition)
    }
}

/// The dispatcher's continuity/publish knobs from the CLI args.
fn dispatch_config(args: &Args) -> DispatchConfig {
    DispatchConfig {
        gap: args.gap.unsigned_abs(),
        jump_distance_m: args.jump_distance,
        ..DispatchConfig::default()
    }
}

/// The admission controller's ceilings from the CLI args.
fn admission_config(args: &Args) -> AdmissionConfig {
    AdmissionConfig {
        global_jobs: args.admit_global_jobs,
        global_bytes: args.admit_global_bytes,
        region_jobs: args.admit_region_jobs,
        region_bytes: args.admit_region_bytes,
        overrides: HashMap::new(),
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let _telemetry = routers_realtime::telemetry::init("routers-orchestrator");
    // Built after telemetry so instruments bind to the installed meter.
    let metrics = Metrics::new();

    let args = Args::parse();
    for (flag, duration) in [
        ("raw-retention", args.raw_retention),
        ("raw-ack-wait", args.raw_ack_wait),
        ("output-retention", args.output_retention),
        ("checkpoint-ttl", args.checkpoint_ttl),
        ("gap", args.gap),
        ("idle-ttl", args.idle_ttl),
        ("grace", args.grace),
        ("ack-timeout", args.ack_timeout),
        ("checkpoint-interval", args.checkpoint_interval),
        ("sticky-request-retry", args.sticky_request_retry),
    ] {
        anyhow::ensure!(!duration.is_negative(), "--{flag} must not be negative");
    }
    info!("orchestrator started: {args:?}");

    // Shard, stream, and fleet geometry is wire/control-plane configuration.
    // Refuse an ambiguous layout before touching NATS or Valkey.
    let layout = runtime_layout(&args)?;

    let shutdown = Shutdown::from_signals();

    let (readiness, watcher) = Readiness::new();
    let health_listener = TcpListener::bind(args.health_addr)
        .await
        .with_context(|| format!("could not bind health endpoint at {}", args.health_addr))?;
    let health_shutdown = shutdown.clone();
    let health_task = tokio::spawn(async move {
        let graceful = health_shutdown.clone();
        let result = axum::serve(health_listener, health_router(watcher))
            .with_graceful_shutdown(async move { graceful.triggered().await })
            .await;
        if result.is_err() {
            health_shutdown.trigger(DrainReason::Fatal);
        }
        result
    });
    let drain_signal = shutdown.clone();
    let drain_readiness = readiness.clone();
    tokio::spawn(async move {
        drain_signal.triggered().await;
        drain_readiness.set(ReadyState::Draining);
    });

    let nats_url =
        ServerAddr::from_url(args.nats.connection_url()).context("could not create NATS url")?;
    let client = ConnectOptions::new()
        .name("OrchestratorService")
        .connect(nats_url)
        .await
        .context("could not connect to NATS")?;
    let context = jetstream::new(client.clone());

    let catalog = Arc::new(
        Catalog::load(&args.catalog)
            .with_context(|| format!("could not load catalog from {}", args.catalog.display()))?,
    );

    // Reconcile every plane before any worker reads.
    let raw_cfg = RawConfig {
        streams: args.streams,
        max_age: args.raw_retention.unsigned_abs(),
        max_ack_pending: args.raw_max_ack_pending,
        ack_wait: args.raw_ack_wait.unsigned_abs(),
    };
    let stream_count = usize::try_from(args.streams).context("raw stream count overflow")?;
    let mut raw_streams = Vec::with_capacity(stream_count);
    for index in 0..args.streams {
        raw_streams.push(ensure_raw_stream(&context, index, args.streams, &raw_cfg).await?);
    }

    let output_cfg = OutputConfig {
        max_age: args.output_retention.unsigned_abs(),
    };
    ensure_output_stream(&context, &output_cfg).await?;

    let store = ValkeyCheckpointStore::connect(ValkeyConfig {
        checkpoint_ttl: args.checkpoint_ttl.unsigned_abs(),
        ..ValkeyConfig::new(args.valkey.clone())
    })
    .await
    .context("could not connect to the Valkey checkpoint store")?
    .with_metrics(metrics.clone());
    let admission = Admission::new(
        admission_config(&args),
        catalog.regions.iter().map(|r| &r.id),
    );

    // Register process-scoped admission gauges once, not per worker.
    let _admission_gauges = admission.register_gauges(&metrics);

    // Publishers are shared by every partition and retry ambiguous publishes.
    let job_publisher = CorePublisher::new(client.clone());
    let reply_prefix = client.new_inbox();
    let reply_subscription = client
        .subscribe(reply_filter(&reply_prefix))
        .await
        .context("could not subscribe to transient solve replies")?;
    client
        .flush()
        .await
        .context("could not activate solve reply subscription")?;
    let output_publisher = JetStreamPublisher::<CommittedOutput<E>>::new(
        context.clone(),
        args.ack_timeout.unsigned_abs(),
    )
    .with_metrics(metrics.clone());

    info!(
        partitions = ?layout.partitions,
        shards = layout.shards.get(),
        streams = args.streams,
        queue_capacity = layout.queue_capacity.get(),
        "orchestrator layout validated"
    );

    let partitions = layout
        .partitions
        .clone()
        .map(u16::try_from)
        .collect::<core::result::Result<Vec<_>, _>>()
        .context("owned partition does not fit its wire identifier")?;
    let shard_start = layout.owned_shards.start().get();
    let shard_end = layout.owned_shards.end().get();
    let owned_shards = (shard_start..=shard_end)
        .map(|number| {
            layout
                .shards
                .shard(number)
                .expect("validated owned shard range")
        })
        .collect::<Vec<_>>();

    // Recover every partition before any shared raw durable is opened. That
    // gives each shard a complete set of store-backed replay seams.
    let recovery_committer = Committer::new(
        store.clone(),
        output_publisher.clone(),
        commit_config(&args),
    );
    let mut reports = HashMap::<u16, RecoveryReport>::with_capacity(partitions.len());
    for &partition in &partitions {
        let report = recover_partition(&store, &recovery_committer, partition)
            .await
            .with_context(|| format!("could not recover partition {partition}"))?;
        info!(
            partition,
            frontier = ?report.frontier,
            prepared_found = report.prepared_found,
            prepared_finished = report.prepared_finished,
            prepared_failed = report.prepared_failed.len(),
            "partition recovered"
        );
        reports.insert(partition, report);
    }

    let (raw_routes, mut raw_sources) = partition_routes::<RawBytes, JetStreamAck>(
        partitions.iter().copied(),
        layout.queue_capacity,
    );
    let (result_routes, mut result_sources) = partition_routes::<SolveResult<E>, CoreAck>(
        partitions.iter().copied(),
        layout.queue_capacity,
    );

    // Reconcile every durable before spawning work. Continuous pull streams
    // are opened inside supervised router tasks after workers are ready.
    let mut prepared_shards = Vec::with_capacity(owned_shards.len());
    for shard in owned_shards {
        let shard_partitions = layout.shards.partitions(shard).collect::<Vec<_>>();
        let stream_index = raw_stream_index(u64::from(shard_partitions[0]), args.streams);
        let start = raw_replay_start(
            shard_partitions
                .iter()
                .map(|partition| reports[partition].frontier),
        );

        let raw_consumer = raw_shard_consumer(
            &raw_streams[usize::try_from(stream_index).context("raw stream index overflow")?],
            stream_index,
            layout.shards,
            shard,
            &shard_partitions,
            &raw_cfg,
            start,
        )
        .await?;
        let shard_raw_routes = shard_partitions
            .iter()
            .map(|partition| (*partition, raw_routes[partition].clone()))
            .collect();
        prepared_shards.push((shard, raw_consumer, shard_raw_routes));
    }

    // Only router-owned senders keep channels open from here onward.
    drop(raw_routes);

    let mut tasks = tokio::task::JoinSet::new();
    for &partition in &partitions {
        let report = reports
            .remove(&partition)
            .expect("every owned partition was recovered");
        let raw = raw_sources
            .remove(&partition)
            .expect("every owned partition has a raw route");
        let results = result_sources
            .remove(&partition)
            .expect("every owned partition has a result route");

        let committer = Committer::new(
            store.clone(),
            output_publisher.clone(),
            commit_config(&args),
        );
        let dispatcher = Dispatcher::new(
            job_publisher.clone(),
            dispatch_config(&args),
            reply_prefix.clone(),
        );
        let worker = PartitionWorker::new(
            worker_config(&args, partition),
            catalog.clone(),
            admission.clone(),
            store.clone(),
            dispatcher,
            committer,
            raw,
            results,
            &report,
            shutdown.clone(),
        )
        .with_metrics(metrics.clone());
        tasks.spawn(async move {
            TaskExit::Worker {
                partition,
                result: worker.run().await,
            }
        });
    }
    debug_assert!(reports.is_empty());
    debug_assert!(raw_sources.is_empty());
    debug_assert!(result_sources.is_empty());

    for (shard, raw_consumer, shard_raw_routes) in prepared_shards {
        let raw_source =
            JetStreamSource::<RawBytes>::from_consumer(&raw_consumer, PARTITION_SOURCE_BATCH)
                .await
                .with_context(|| format!("could not open raw source for shard {shard}"))?;
        let raw_shutdown = shutdown.clone();
        tasks.spawn(async move {
            TaskExit::Router {
                plane: "raw",
                shard: shard.to_string(),
                result: route(raw_source, shard_raw_routes, raw_shutdown).await,
            }
        });
    }

    let result_shutdown = shutdown.clone();
    tasks.spawn(async move {
        TaskExit::Router {
            plane: "result",
            shard: "all".to_owned(),
            result: route(
                CoreSource::<SolveResult<E>>::new(reply_subscription),
                result_routes,
                result_shutdown,
            )
            .await,
        }
    });

    readiness.set(ReadyState::Ready);

    // Any unexpected task exit initiates a fleet-local drain. Join every task
    // so workers can persist their safe frontiers and unacked routed messages
    // return to their durable instead of being silently abandoned.
    let mut failed = false;
    while let Some(joined) = tasks.join_next().await {
        match joined {
            Ok(TaskExit::Worker {
                partition,
                result: Ok(stats),
            }) => {
                if !shutdown.is_triggered() {
                    failed = true;
                    shutdown.trigger(DrainReason::Fatal);
                    error!(partition, "partition worker stopped before shutdown");
                }
                log_stats(partition, &stats);
            }
            Ok(TaskExit::Worker {
                partition,
                result: Err(err),
            }) => {
                failed = true;
                shutdown.trigger(DrainReason::Fatal);
                error!(partition, "partition worker failed: {err:#}");
            }
            Ok(TaskExit::Router {
                plane,
                shard,
                result: Ok(()),
            }) => {
                if !shutdown.is_triggered() {
                    failed = true;
                    shutdown.trigger(DrainReason::Fatal);
                    error!(plane, %shard, "consumer router stopped before shutdown");
                }
            }
            Ok(TaskExit::Router {
                plane,
                shard,
                result: Err(err),
            }) => {
                failed = true;
                shutdown.trigger(DrainReason::Fatal);
                error!(plane, %shard, "consumer router failed: {err:#}");
            }
            Err(join_err) => {
                failed = true;
                shutdown.trigger(DrainReason::Fatal);
                error!("orchestrator task panicked: {join_err}");
            }
        }
    }

    health_task
        .await
        .context("health server task failed")?
        .context("health server failed")?;

    anyhow::ensure!(!failed, "one or more orchestrator tasks failed");
    Ok(())
}

/// Log one partition worker's exit summary. Every field is a bounded, label-free
/// count, so it is safe to emit at `info`.
fn log_stats(partition: u16, stats: &WorkerStats) {
    info!(
        partition,
        observed = stats.observed,
        queued = stats.queued,
        dispatched = stats.dispatched,
        accepted = stats.accepted,
        committed = stats.committed,
        terminal = stats.terminal,
        resets = stats.resets,
        conflicts = stats.conflicts,
        poison = stats.poison,
        frontier = stats.frontier,
        "partition worker stopped"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(extra: &[&str]) -> Args {
        let base = [
            "orchestrator",
            "--nats",
            "nats://localhost",
            "--valkey",
            "primary=redis://localhost",
            "--catalog",
            "/tmp/catalog.toml",
        ];
        Args::parse_from(base.iter().copied().chain(extra.iter().copied()))
    }

    /// Every fleet size slices the space disjointly and completely, ordinal
    /// blocks in order, the last pod absorbing the remainder.
    #[test]
    fn fleet_slices_cover_the_space_disjointly() {
        for fleet in [1u64, 3, 4, 7, 16] {
            let mut next = 0;
            for ordinal in 0..fleet {
                let name = format!("orchestrator-{ordinal}");
                let range =
                    owned_partitions(&args(&["--pod-name", &name, "--fleet", &fleet.to_string()]))
                        .unwrap();

                assert_eq!(*range.start(), next, "fleet {fleet} ordinal {ordinal}");
                next = range.end() + 1;
            }
            assert_eq!(next, PARTITIONS, "fleet {fleet} must cover the space");
        }
    }

    #[test]
    fn partition_ranges_parse_and_validate() {
        assert_eq!(parse_partitions("0-255").unwrap(), 0..=255);
        assert_eq!(parse_partitions("7").unwrap(), 7..=7);
        assert!(parse_partitions("5-4").is_err());
        assert!(parse_partitions("0-1024").is_err());
    }

    #[test]
    fn fleet_rejects_a_nameless_or_oversized_ordinal() {
        assert!(owned_partitions(&args(&["--pod-name", "orchestrator", "--fleet", "4"])).is_err());
        assert!(
            owned_partitions(&args(&["--pod-name", "orchestrator-4", "--fleet", "4"])).is_err()
        );
        assert!(owned_partitions(&args(&[])).is_err());
    }

    #[test]
    fn runtime_layout_requires_aligned_shards_streams_and_fleet() {
        let valid = args(&["--pod-name", "orchestrator-1", "--fleet", "4"]);
        let layout = runtime_layout(&valid).unwrap();
        assert_eq!(layout.shards.get(), 64);
        assert_eq!(layout.partitions, 256..=511);
        assert_eq!(layout.owned_shards.start().get(), 16);
        assert_eq!(layout.owned_shards.end().get(), 31);

        assert!(runtime_layout(&args(&["--pod-name", "orchestrator-1", "--fleet", "3"])).is_err());
        assert!(
            runtime_layout(&args(&[
                "--pod-name",
                "orchestrator-1",
                "--fleet",
                "4",
                "--shards",
                "32",
                "--streams",
                "64",
            ]))
            .is_err()
        );
        assert!(
            runtime_layout(&args(&["--pod-name", "orchestrator-1", "--fleet", "128",])).is_err()
        );
        assert!(runtime_layout(&args(&["--partitions", "10-20"])).is_err());
        assert!(
            runtime_layout(&args(&[
                "--partitions",
                "0-15",
                "--shard-queue-capacity",
                "0",
            ]))
            .is_err()
        );
        let raw_credit = |shards: &str, per_partition: &str| {
            runtime_layout(&args(&[
                "--pod-name",
                "orchestrator-1",
                "--fleet",
                "4",
                "--shards",
                shards,
                "--raw-max-ack-pending",
                per_partition,
            ]))
        };
        assert!(raw_credit("64", "16").is_ok());
        assert!(raw_credit("64", "17").is_err());
        assert!(raw_credit("64", "32").is_err());
        assert!(raw_credit("128", "32").is_ok());
    }

    #[test]
    fn explicit_partitions_win_over_identity() {
        let parsed = args(&["--partitions", "10-20"]);
        assert_eq!(owned_partitions(&parsed).unwrap(), 10..=20);
    }

    #[test]
    fn valkey_urls_split_on_commas() {
        // A comma-separated value splits into one URL per entry; this second
        // `--valkey` occurrence adds two to the base helper's single URL.
        let parsed = args(&["--valkey", "a=redis://a:6379,b=redis://b:6379"]);
        assert_eq!(parsed.valkey.len(), 3);
    }

    /// The config derivations thread the CLI knobs into the right nested config,
    /// and keep the worker's mirror of the dispatch knobs in step with the
    /// dispatcher the worker is handed.
    #[test]
    fn config_derivation_threads_the_knobs() {
        let parsed = args(&[
            "--gap",
            "30s",
            "--jump-distance",
            "1500",
            "--parked-limit",
            "9",
            "--idle-ttl",
            "3m",
            "--grace",
            "7s",
            "--admit-global-jobs",
            "10",
        ]);

        let dispatch = dispatch_config(&parsed);
        assert_eq!(dispatch.gap, core::time::Duration::from_secs(30));
        assert_eq!(dispatch.jump_distance_m, 1500.0);

        let worker = worker_config(&parsed, 5);
        assert_eq!(worker.partition, 5);
        assert_eq!(worker.parked_limit, 9);
        assert_eq!(
            worker.scheduler.idle_ttl,
            core::time::Duration::from_secs(180)
        );
        assert_eq!(worker.grace, core::time::Duration::from_secs(7));
        // The worker's mirror of the dispatch knobs matches the dispatcher's.
        assert_eq!(worker.dispatch, dispatch);

        let admission = admission_config(&parsed);
        assert_eq!(admission.global_jobs, 10);
        assert_eq!(admission.region_jobs, 1024);
    }
}
