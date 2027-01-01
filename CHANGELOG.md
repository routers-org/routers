# Changelog

All notable changes to this project will be documented in this file.

## [0.7.1] - 2027-01-01

### 🐛 Bug Fixes

- Re-license to Polyform Noncommercial 1.0.0
- Rm file from git track
- *(deps)* Resolve RUSTSEC advisories via patch upgrades
- *(deps)* Bump ab_glyph to 0.2.33 for owned_ttf_parser 0.25.3
- *(deps)* Upgrade geo to 0.34 to build against patched heapless
- *(deps)* Move from chrono/humantime/polars to jiff and csv
- *(deps)* Keep polars in replay; parse CLI durations as jiff SignedDuration
- *(deps)* Read replay CSV with csv + serde, reject negative CLI durations
- *(deps)* Ignore chrono unmaintained advisory
- *(deps)* Drop viewer screen-reader support and titlebar font

### ⚡ Performance

- *(tz)* Return static zone refs inline instead of cloned Vec
- Static Zone References & Inlining Results ([#400](https://github.com/routers-org/routers/pull/400))

### ⚙️ Miscellaneous Tasks

- Drop viewer dependency comments



## [0.7.0] - 2026-11-16

### 🚀 Features

- *(tz)* [**breaking**] Return every zone where timezone polygons overlap
- *(wasm)* Build and run the components for wasm32-wasip3
- *(transition)* Trace the phases of a match
- Better Tracing and Examples ([#343](https://github.com/routers-org/routers/pull/343))

### 💼 Other

- Move to Rust 1.100
- *(wasm)* Build the components under a `wasm` profile

### 🐛 Bug Fixes

- *(tz)* Partition the globe into disjoint s2 cells
- *(tz)* Build the rtree index from disjoint lng/lat boxes

### ⚡ Performance

- *(tz)* Store s2cell zone indices as runs
- *(transition)* Cheaper searches and short trajectories
- *(transition)* Weigh a boundary as a batch, from shared geometry
- *(wasm)* Keep the reachability cache between matches
- *(transition)* A summarised path's lengths need no candidate lookup
- Reachability Cache in WASM ([#344](https://github.com/routers-org/routers/pull/344))

### 🚜 Refactor

- *(transition)* Cost a summarised hop through `calculate`

### ⚙️ Miscellaneous Tasks

- *(wasm)* Drop the WASI 0.3 README section and trim comments
- Trim comments; drop the README note
- Trim comments
- Trim comments
- Trim comments
- Trim comments

### 🧪 Testing

- *(tz)* Check the partition and every backend against more places
- *(tz)* Check the rtree backend and run it in CI



## [0.6.0] - 2026-11-11

### 🚀 Features

- *(wasm)* [**breaking**] Ship the timezone resolver as its own component
- *(tz)* [**breaking**] Resolve zones from jiff's bundled tz database

### 🐛 Bug Fixes

- *(rpc)* [**breaking**] Resolve timezone offsets at an instant, as clock parts
- *(ci)* Check out LFS data for wasm releases

### ⚡ Performance

- *(tz)* [**breaking**] Delta-encode the s2 cell index
- *(tz)* [**breaking**] Resolve each zone once and read its offset in one search

### ⚙️ Miscellaneous Tasks

- *(schema)* Declare the timezone request API break as 0.4.0
- *(tz)* Declare the S2StorageBackend API break as 0.2.0
- *(tz)* Declare the TimeZone API break as 0.2.0



## [0.5.1] - 2026-11-10

### 🐛 Bug Fixes

- *(transition)* Start interpolated path at the matched origin
- Update snapshots



## [0.5.0] - 2026-11-02

### 🚀 Features

- *(realtime)* [**breaking**] Emit the edge ids driven across each hop

### 🐛 Bug Fixes

- *(shard)* [**breaking**] Keep source edge ids on shard edges
- Refresh lockfile and bump async-nats to resolve RUSTSEC advisories
- Upgrade scc, s2, wasmtime, tabled and codspeed for RUSTSEC advisories
- Pick up zstd 0.13.4 / zstd-safe 7.4.0 backported safety fixes
- Bump connectrpc to 0.8.2 for RUSTSEC-2026-0304
- *(viewer)* Upgrade egui/eframe to 0.37 and walkers to 0.65
- Bump `connectrpc` to `0.8.2` ([#319](https://github.com/routers-org/routers/pull/319))
- Upgrade `egui/eframe` to `0.37` ([#320](https://github.com/routers-org/routers/pull/320))

### 🎨 Styling

- *(viewer)* Cargo fmt

### ⚙️ Miscellaneous Tasks

- *(shard)* Declare the ShardSource API break as 0.3.0
- *(realtime)* Declare the hop-edge API break as 0.7.0
- Drop temporary zstd audit ignores
- Declare the buffa 0.8 API break in schema, codec, rpc, realtime and routers



## [0.4.0] - 2026-10-07

### 🚀 Features

- *(trellis)* Build without std

### 🐛 Bug Fixes

- Pin buffa-packaging, perform semver in-worktree
- Setup docker buildx
- Check all crates using cargo-semver-checks
- Migrate docker base to rustc 1.98
- *(ci)* Check supported API configurations on PRs and main
- *(ci)* Derive API check eligibility from Cargo metadata
- *(transition)* Retain published Cargo feature names
- *(realtime)* [**breaking**] Declare pipeline API break as 0.6.0

### ⚡ Performance

- *(ci)* Narrow test builds and retain PR caches

### 🚜 Refactor

- *(ci)* Use one workspace compatibility check

### ⚙️ Miscellaneous Tasks

- *(ci)* Trim workflow comments
- Drop unused deps and spell core/alloc paths ahead of no_std
- Use `rustls` instead of OpenSSL ([#277](https://github.com/routers-org/routers/pull/277))



## [0.3.13] - 2026-09-07

### 🐛 Bug Fixes

- *(shards)* Only generate indicies when requested



## [0.3.12] - 2026-09-06

### 🚀 Features

- *(terraform)* Terragrunt units, cluster-free registry and shard cache, infracost
- *(shard)* Implement partitioning
- S2 Cell Sharding Strategy ([#256](https://github.com/routers-org/routers/pull/256))
- *(release)* Workflow should inherit version from `routers` root-crate
- Schema-Hash Fingerprinting ([#258](https://github.com/routers-org/routers/pull/258))

### 🐛 Bug Fixes

- Remove `infrastructure` module ([#254](https://github.com/routers-org/routers/pull/254))

### ⚙️ Miscellaneous Tasks

- *(infra)* Move terraform to routers-org/infrastructure



## [0.3.11] - 2026-09-04

### 🚀 Features

- *(wasm)* Flat entry point for @routers-org/wasm

### 🐛 Bug Fixes

- *(release)* Let release-plz version routers_wasm
- *(release)* Drop release-plz.toml comment

### ⚙️ Miscellaneous Tasks

- *(wasm)* Trim index.js comment



## [0.3.10] - 2026-09-01

### 🚀 Features

- *(wasm)* Publish @routers-org/wasm with a wasm-opt -Oz core

### 🐛 Bug Fixes

- *(shard)* Honour --output in generate-shards
- *(transition)* Swap the match cache to a TLS-free backing on wasm32
- *(wasm)* Link WASI into the wasmtime host example
- *(deploy)* Use managed versioning workflow
- *(deploy)* Simplify docs
- Merge



## [0.3.9] - 2026-08-30

### 🚀 Features

- *(wasm)* Shard-loaded map-matching + routing WebAssembly component

### 🐛 Bug Fixes

- *(transition)* Use cfg-if to feature-gate
- *(transition)* Restore weigh_boundary parallel pipeline
- *(wasm)* Re-write documentation

### ⚙️ Miscellaneous Tasks

- *(wasm)* Publish the component as a release artifact



## [0.3.8] - 2026-08-26

### 🚀 Features

- *(examples)* Compare map matching across osm and overture

### 🐛 Bug Fixes

- *(codec)* Fully feature-gate the downstream implementation

### 🚜 Refactor

- *(examples)* Unify map matching across codecs



## [0.3.7] - 2026-08-13

### ⚙️ Miscellaneous Tasks

- Updated the following local packages: routers_shard, routers_shard, routers_transition, routers_transition, routers_rpc, routers_realtime



## [0.3.6] - 2026-08-13

### ⚙️ Miscellaneous Tasks

- Updated the following local packages: routers_rpc, routers_realtime



## [0.3.5] - 2026-08-11

### 🚀 Features

- Include licensing section in README



## [0.3.4] - 2026-07-30

### ⚙️ Miscellaneous Tasks

- Updated the following local packages: routers_network, routers_network, routers_schema, routers_codec, routers_codec, routers_shard, routers_shard, routers_transition, routers_transition, routers_rpc, routers_realtime, routers_geo, routers_tiles



## [0.3.3] - 2026-07-22

### ⚙️ Miscellaneous Tasks

- Updated the following local packages: routers_rpc



## [0.3.2] - 2026-07-22

### ⚙️ Miscellaneous Tasks

- Updated the following local packages: routers_shard, routers_shard, routers_rpc, routers_realtime, routers_transition, routers_transition



## [0.3.0] - 2026-07-17

### 🚀 Features

- *(trellis)* Initial revision of a trellis graphs structure
- *(trellis)* Use `criteron` for benchmarking to integrate with CI
- *(realtime)* Add partial historian implementation
- *(network)* Simplify and extract mock network testing abstraction
- *(transition)* Port testing suite into transition crate
- *(tz)* Create release workflow for a timezone binary
- *(viewer)* Snapshot diff binary
- *(transition)* Complete overhaul-refactor, written to support the trellis data structure

### 🐛 Bug Fixes

- *(trellis)* Include tracing on methods and in statements
- *(trellis)* Allow data structure to be serialized
- *(*)* Add both to manifest
- *(transition)* Migrate all transition content into sub-crate
- *(root)* Re-export sub-crates under modules
- *(root)* Update imports of tests and examples
- *(realtime)* Re-write replay script to use polars as a dataframe layer
- *(realtime)* Abstract NATS into a futures-impl send/sync, use in replay
- *(realtime)* Cleanup directory, move replay into binaries
- *(realtime)* Reorganise cargo toml
- *(realtime)* Include a well-formatted progress bar
- *(realtime)* Operational historian against a cluster
- *(shard)* Include a binary to generate files into the shard cache from a given sourcefile
- *(trellis)* Don't limit codegen units, parallel build jobs
- *(routers)* Update imports for the transition crate



## [0.2.7] - 2026-06-14

### 🚀 Features

- New Costing Functions ([#143](https://github.com/routers-org/routers/pull/143))



## [0.2.6] - 2026-06-13

### 🚀 Features

- Upgrade to `buffa/0.6.0` ([#145](https://github.com/routers-org/routers/pull/145))
- WASM Support ([#147](https://github.com/routers-org/routers/pull/147))
- Allow Compiling with `--all-features` ([#149](https://github.com/routers-org/routers/pull/149))
- Sharding Implementation ([#148](https://github.com/routers-org/routers/pull/148))
- Employ Component Model for Viewer Application ([#150](https://github.com/routers-org/routers/pull/150))

### 🐛 Bug Fixes

- Cleanup of Angular Complexity Calculation ([#142](https://github.com/routers-org/routers/pull/142))
- Consider Intra-Transitions Costs ([#141](https://github.com/routers-org/routers/pull/141))
- Double-Copying and Padded Strategy in Sharding ([#151](https://github.com/routers-org/routers/pull/151))
- Remove `tonic` Dependency ([#152](https://github.com/routers-org/routers/pull/152))



## [0.2.5] - 2026-05-18

### 🚀 Features

- *(conf.)* Basic conformance testing for valhalla, grasshopper and fmm
- *(schema)* Unified schema crate
- *(routers_grpc)* Migrated to connect-rpc
- *(routers_grpc)* Rename to routers_rpc
- *(schema)* Include formatted pbf, along with required crates for future WKT involvement
- *(timezone)* Base implementation
- *(timezone)* Type implementations for timezone
- *(timezone)* Build scripts to create implementation backends
- *(timezone)* Inline `_build` crate into `_tz` crate
- *(timezone)* Move crates into base `libs/` directory

### 💼 Other

- *(routers_grpc)* Migration to connectrpc

### 🐛 Bug Fixes

- *(schema)* Use generated connect-rpc spec
- *(routers_codec)* Update osm implementation to use `buffa`
- *(timezone)* Iterator for s2 implementation
- *(timezone)* Prefer postcard to bincode (no longer maintained)
- *(timezone)* Dependencies provided by workspace
- *(timezone)* Assign schema crate a version
- *(autorelease)* Rename schema crate to routers_schema
- *(autorelease)* Rename schema crate to routers_schema
- *(autorelease)* Force-include package contents
- *(routers_tz)* Use a pre-build strategy, only ship the prebuilt indexes



## [0.2.4] - 2026-05-05

### 🚀 Features

- Allow Saving to File ([#109](https://github.com/routers-org/routers/pull/109))
- Realtime Map-Matching via. RabbitMQ ([#113](https://github.com/routers-org/routers/pull/113))
- Visualisation Utility ([#111](https://github.com/routers-org/routers/pull/111))

### 🐛 Bug Fixes

- Initial and Final Accuracies ([#98](https://github.com/routers-org/routers/pull/98))


## [0.2.3] - 2026-03-11

### 🐛 Bug Fixes

- Multiple Fixes to Route-Base Costing Heuristics ([#97](https://github.com/routers-org/routers/pull/97))


## [0.2.2] - 2026-03-01

### 🚀 Features

- *(routers)* Add enumeration variant for solver
- *(opts)* Prefer param as map-matching options
- *(routers)* Constructor for candidates using open (unlocked) graph, utility to create square bounding box on graph
- *(generator)* Reduce search complexity by performing r* intersection over linear recollection for reduced contention
- *(generator)* Describe generator using trait, allow as a plugin
- *(snapshot)* Install `insta` dependency
- *(snapshot)* Include test for specific route, assert snapshot is equivalent from debug
- *(test)* Use insta::ron, require serde on structs
- Updated README
- *(network)* Create new crate, move common primitives and traits into it
- Impl for edges

### 🔐 Security

- *(dependencies)* Updates relevant dependencies to free crate of two vuln.

### 💼 Other

- *(ingest)* Try using contention-less metadata ingestion pattern
- *(ingest)* Preserve Fx hashing pattern
- Dump changes
- Fixing more type resolutiosn
- Isolated trait definitions and with-knowledge based implementation strategy
- Fix up some easy imports
- Getting there...
- Knock off some more bugs
- Fix solver
- Finalize as to work without req.
- Keep intersecting query
- Update snapshot

### 🐛 Bug Fixes

- *(lint)* Update to 1.88 clippy lints
- *(locking)* Do not hold lock whilst calculating
- *(routers)* Provide simplified match trait, with *_simple methods, using sensible defaults
- *(routers)* Provide helper method, Metadata::default_runtime()
- *(routers)* Clear clippy warnings, provide explicit lifetimes
- *(routers)* Update dependencies
- *(routers)* Make appropriate changes to grpc build step
- *(distace)* Use existing search distance
- *(types)* Describe locked graph from graph itself, importing from candidate
- *(types)* Describe locked graph from graph itself, importing from candidate
- *(types)* Utilities to dump geometries to a file for debugging
- *(gitignore)* Ignore specific fixtures: wkt, geojson
- *(distance)* Reduce to 50 meters
- *(dump)* Naming
- *(inst)* Rename file, specify `.snap` only
- *(inst)* Consistent sorting over metadata collections
- *(lint)* Remove leaked-in code from cherrypicked branch
- *(snap)* Update snapshot
- *(snap)* Use redactions to ease float comparison
- *(snap)* Perform recursive case
- *(snap)* Replace all x and y values
- *(codec)* Update to use network definitions
- *(routers)* Update base crate to point to network definitions
- *(grpc)* Update grpc bindings to use network definitions
- Use shared cache to improve benchmarking perf
- Use generics to allow monomorphising the network trait
- As iterators to take adv. of parallelism
- Preserve cache

### ⚙️ Miscellaneous Tasks

- Bump codspeed to v3


## [0.2.1] - 2025-06-24

### 🚀 Features

- *(structure)* Restructure routers to split responsibility into individual traits and separate concrete graph implementation
- *(bench)* Benchmarks verified against edges, edge vec implementation and initial sdk buildout
- *(match)* Remove cache from match trait, implementation-specific (i.e. on graph struct.)
- *(proto)* Split into route segment, add generic entry to services and abstract match/snap common functionality
- *(api)* Translate internal structure to protobuf repr
- *(grpc)* Add builder to sdk and types, move pick method to metadata trait and simplify service translation
- *(solver)* Add optional precomute: solver slower but easier to verify

### 💼 Other

- *(node)* Abstract map protoc. over codec::Entry impl
- *(proto)* Re-define edge information
- *(trait)* Rename Scan to Proximity
- *(api)* Decide on verb-service and verb-trait nomenclature
- *(model)* Working toward new internal routing response model
- *(metadata)* Add metadata trait into relevant definitions and structures
- *(transition)* Remove unecessary cases, add stub runtime
- *(direction)* Split into owning filter operations
- *(cache)* Gather inputs, no run
- *(cache)* Just return true
- *(pr)* Add benches for each solver, add invariant warning in cache

### 🐛 Bug Fixes

- *(routers)* Re-organise imports
- *(tests)* Update parameters to use osm by default
- *(osm)* Do not risk regression behaviour
- *(codec)* Simplify export path for osm entry id
- *(simpl)* Simplify path definitions, docs and remove Arc<..> wrapper
- *(transform)* Add transformer from collapsed to routed path
- *(cfg)* Simplify restriction patterns and take into account edge direction
- *(filter)* Remove tmp.
- *(map-op)* Assume sorted
- *(imports)* Normalize `codec` -> `routers_codec`
- *(workflow)* Update crate and workspace versioning
- *(imports)* Move prost and types to workspace-known version

### 🧪 Testing

- *(filter)* Remove filter to probe performance regression
- *(filter)* Re-add filter with unchecked fetch

### ⚙️ General Changes

- *(bench)* Probe for flaky behaviour
- Apply to config
- *(dep)* Update deps.
- *(docs)* Fill in doc comments
- Settle on petgraph 0.8.2, restore road classes bar pedestrian
- *(direction)* Use edge dynamic direction
- *(filter)* Reintroduce functionality which didnt not impact performance
- *(cfg)* Staged configurations with adapters
- *(simplify)* Statements and rename
- *(transport-mode)* Make const lookup with bitflags
- *(transport-mode)* Reduce, reduce, reduce
- *(?)* Try running function with no side effects
- *(?)* Remove paralell
- *(?)* Verify w/ blackbox
- *(?)* Perf. known, probing retaliation
- *(cache)* Move filter up a layer to preserve successor purity
- *(cache)* Unilateral filter fn
- *(hash)* Apply at the end
- *(precomp)* Simplify functionality
- *(test)* Use release mode in tests
- *(test)* Concurrent hashmap

