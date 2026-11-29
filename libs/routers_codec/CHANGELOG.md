# Changelog

All notable changes to this project will be documented in this file.

## [0.3.1] - 2026-11-29

### 🐛 Bug Fixes

- Re-license to Polyform Noncommercial 1.0.0
- Rm file from git track



## [0.3.0] - 2026-11-02

### ⚙️ Miscellaneous Tasks

- Declare the buffa 0.8 API break in schema, codec, rpc, realtime and routers



## [0.2.3] - 2026-10-07

### 🚀 Features

- *(trellis)* Build without std

### ⚙️ Miscellaneous Tasks

- Drop unused deps and spell core/alloc paths ahead of no_std



## [0.2.2] - 2026-08-30

### 🚀 Features

- *(transition,codec)* Gate rayon behind a parallel feature



## [0.2.1] - 2026-08-26

### 🚀 Features

- *(codec)* Add overture maps codec
- *(codec)* Add overture geoparquet reader

### 🐛 Bug Fixes

- *(codec)* Fully feature-gate the downstream implementation
- *(codec)* Discrinimated feature union feature flags
- *(codec)* Cleanup doc items

### 🎨 Styling

- *(codec)* Apply rustfmt to overture additions

### 🧪 Testing

- *(codec)* Validate overture ingestion against the sydney extract
- *(codec)* Cover conditional restriction and parsing edge cases



## [0.2.0] - 2026-08-11

### 🚀 Features

- Require PartialEq on the network runtime type

### 🚜 Refactor

- *(routers_codec)* [**breaking**] Port OsmNetwork to RowIndex



## [0.1.8] - 2026-07-30

### 🚀 Features

- *(trait)* Use associated types for Metadata and Entry traits on Network



## [0.1.7] - 2026-06-13

### 🚀 Features

- WASM Support ([#147](https://github.com/routers-org/routers/pull/147))

### 🐛 Bug Fixes

- Double-Copying and Padded Strategy in Sharding ([#151](https://github.com/routers-org/routers/pull/151))



## [0.1.6] - 2026-05-18

### 🚀 Features

- *(routers_grpc)* Migrated to connect-rpc
- *(codec)* Utilising refs to improve decode perf.

### 🐛 Bug Fixes

- *(routers_codec)* Update osm implementation to use `buffa`
- *(codec)* Pre-compile regex
- *(codec)* Use `|&v| v` instead of |v| *v
- *(autorelease)* Rename schema crate to routers_schema



## [0.1.5] - 2026-05-08

### 🐛 Bug Fixes

- *(flate.)* Use zlib


## [0.1.4] - 2026-05-05

### 🚀 Features

- Allow Saving to File ([#109](https://github.com/routers-org/routers/pull/109))


## [0.1.3] - 2026-03-01

### 🚀 Features

- *(routers_grpc)* Propagate search distance from api to match opts
- *(test)* Use insta::ron, require serde on structs

### 💼 Other

- Isolated trait definitions and with-knowledge based implementation strategy
- Fix up some easy imports
- Formatting
- Knock off some more bugs
- Finalize as to work without req.
- Keep intersecting query
- Formatting

### 🐛 Bug Fixes

- *(lint)* Update to 1.88 clippy lints
- *(routers)* Provide helper method, Metadata::default_runtime()
- *(routers)* Clear clippy warnings, provide explicit lifetimes
- *(routers_codec)* Number of blocks reduced from minification; snapshots updated
- *(routers_codec)* Benchmark snapshots updated
- *(inst)* Consistent sorting over metadata collections
- *(codec)* Update to use network definitions
- Use generics to allow monomorphising the network trait
- As iterators to take adv. of parallelism


## [0.1.2] - 2025-06-24

### 🚀 Features

- *(structure)* Restructure routers to split responsibility into individual traits and separate concrete graph implementation
- *(grpc)* Add builder to sdk and types, move pick method to metadata trait and simplify service translation
- *(impl)* Introduce for edge metadata
- *(config)* Add more options to the runtime config
- *(solver)* Add optional precomute: solver slower but easier to verify

### 💼 Other

- *(node)* Abstract map protoc. over codec::Entry impl
- *(metadata)* Add metadata trait into relevant definitions and structures
- *(speed-limit)* Parser structure
- *(speed-limit)* Stabilise structures and formalise solution tests
- *(primitives)* Removing dsb
- *(probe)* Verify perf. due to higher searchable zone
- *(transition)* Remove unecessary cases, add stub runtime
- *(direction)* Split into owning filter operations
- *(cache)* Gather inputs, no run
- *(cache)* Just return true
- *(cache)* Try non-functional approach

### 🐛 Bug Fixes

- *(osm)* Do not risk regression behaviour
- *(osm)* Clippy lints, enable member type in debug but keep disabled for release perf.
- *(clippy)* Clippy lints on benchmarks
- *(proto)* Format proto files
- *(codec)* Simplify export path for osm entry id
- *(docs)* Document and format
- *(clippy)* Resolve lint failures
- *(clippy)* Convert to Display impl for Condition
- *(tests)* Resolve failing cases
- *(srv)* Provide ctx to make filter runtime-passable
- *(tests)* Correct test invariant
- *(osm)* Restore pedestrian road class
- *(cfg)* Simplify restriction patterns and take into account edge direction
- *(filter)* Remove tmp.
- *(filter)* Repr directionality as u8
- *(filter)* Remove tmp.
- *(filter)* Remove other properties to probe benchmarker
- *(map-op)* Assume sorted
- *(imports)* Normalize `codec` -> `routers_codec`
- *(imports)* Move prost and types to workspace-known version

### 🧪 Testing

- *(filter)* Without sort, const restr
- *(filter)* Reorder filters

### ⚙️ General Changes

- *(split)* Split as terminator
- *(tests)* Add furthers tests
- *(tests)* Test transport and direction
- *(primitives)* Require From<&M> to elide dsb
- *(modules)* Reorganise modules
- *(modules)* Isolate access tag and road classification, preferring the classified road type in graph creation & weighting
- *(inline)* Inline and const weighting fn
- *(dep)* Update deps.
- *(docs)* Fill in doc comments
- Settle on petgraph 0.8.2, restore road classes bar pedestrian
- *(access)* Derive accessablility checks
- *(cond)* Flip conditions
- *(filter)* Represent as u8; bitpacks restriction to 16bit
- *(filter)* Reintroduce functionality which didnt not impact performance
- *(access)* Rename from LandAccess to Access
- *(access)* Restore builder parser (not performance breaking
- *(default)* Use breaking default from 2c36a0
- *(cfg)* Staged configurations with adapters
- *(transport-mode)* Make const lookup with bitflags
- *(transport-mode)* Reduce, reduce, reduce
- *(?)* Try running function with no side effects
- *(?)* Perf. known, probing retaliation
- *(cache)* Move filter up a layer to preserve successor purity
- *(trace)* Remove trace-log

