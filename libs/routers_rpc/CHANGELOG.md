# Changelog

All notable changes to this project will be documented in this file.

## [0.3.2] - 2027-01-01

### 🐛 Bug Fixes

- Re-license to Polyform Noncommercial 1.0.0

### ⚡ Performance

- *(tz)* Return static zone refs inline instead of cloned Vec



## [0.3.1] - 2026-11-16

### ⚙️ Miscellaneous Tasks

- Update Cargo.lock dependencies



## [0.3.0] - 2026-11-11

### 🚀 Features

- *(tz)* [**breaking**] Resolve zones from jiff's bundled tz database

### 🐛 Bug Fixes

- *(rpc)* [**breaking**] Resolve timezone offsets at an instant, as clock parts

### ⚡ Performance

- *(tz)* [**breaking**] Resolve each zone once and read its offset in one search



## [0.2.1] - 2026-11-10

### ⚙️ Miscellaneous Tasks

- Updated the following local packages: routers_transition



## [0.2.0] - 2026-11-02

### 🐛 Bug Fixes

- Bump connectrpc to 0.8.2 for RUSTSEC-2026-0304

### ⚙️ Miscellaneous Tasks

- Declare the buffa 0.8 API break in schema, codec, rpc, realtime and routers



## [0.1.17] - 2026-10-07

### 🚀 Features

- *(trellis)* Build without std

### ⚙️ Miscellaneous Tasks

- Drop unused deps and spell core/alloc paths ahead of no_std



## [0.1.16] - 2026-09-07

### ⚙️ Miscellaneous Tasks

- Updated the following local packages: routers_transition



## [0.1.15] - 2026-09-06

### ⚙️ Miscellaneous Tasks

- Update Cargo.lock dependencies



## [0.1.14] - 2026-09-01

### ⚙️ Miscellaneous Tasks

- Updated the following local packages: routers_transition



## [0.1.13] - 2026-08-30

### 💼 Other

- Isolate heavy dependency trees from everyday builds



## [0.1.12] - 2026-08-26

### 🚀 Features

- *(rpc)* Support overture metadata in the match sdk

### 🐛 Bug Fixes

- *(codec)* Discrinimated feature union feature flags
- *(codec)* Cleanup doc items



## [0.1.11] - 2026-08-13

### ⚙️ Miscellaneous Tasks

- Updated the following local packages: routers_transition



## [0.1.10] - 2026-08-13

### ⚙️ Miscellaneous Tasks

- Update Cargo.lock dependencies



## [0.1.9] - 2026-08-11

### 🚀 Features

- *(transition)* Configurable Dijkstra reach distance



## [0.1.8] - 2026-07-30

### 🚀 Features

- *(trait)* Use associated types for Metadata and Entry traits on Network

### 🐛 Bug Fixes

- *(tz)* Return 1:1



## [0.1.7] - 2026-07-22

### 🐛 Bug Fixes

- *(tz)* Propagate UTC offset(s) as well



## [0.1.6] - 2026-07-22

### ⚙️ Miscellaneous Tasks

- Update Cargo.lock dependencies



## [0.1.4] - 2026-07-17

### 🚀 Features

- *(tz)* Create release workflow for a timezone binary

### 🐛 Bug Fixes

- Round three - winner!
- *(transition)* Imports, compilation issues, ..



## [0.1.3] - 2026-06-13

### ⚙️ Miscellaneous Tasks

- Update Cargo.toml dependencies



## [0.1.2] - 2026-05-05

### 🚀 Features

- Allow Saving to File ([#109](https://github.com/routers-org/routers/pull/109))


## [0.1.1] - 2026-03-01

### 🚀 Features

- *(routers)* Add enumeration variant for solver
- *(routers_grpc)* Propagate search distance from api to match opts
- *(generator)* Describe generator using trait, allow as a plugin

### 💼 Other

- Finalize as to work without req.

### 🐛 Bug Fixes

- *(lint)* Update to 1.88 clippy lints
- *(rpc)* Reorders point rpcs in scan service
- *(routers)* Make appropriate changes to grpc build step
- *(distace)* Use existing search distance
- *(snap)* Replace all x and y values
- *(grpc)* Update grpc bindings to use network definitions
- As iterators to take adv. of parallelism


## [0.1.0] - 2025-06-24

### 🚀 Features

- *(server)* Re-enable tracing, rename to `grpc` as it is more descriptive
- *(codec)* Enable tests for member crate
- *(structure)* Restructure routers to split responsibility into individual traits and separate concrete graph implementation
- *(bench)* Benchmarks verified against edges, edge vec implementation and initial sdk buildout
- *(match)* Remove cache from match trait, implementation-specific (i.e. on graph struct.)
- *(proto)* Split into route segment, add generic entry to services and abstract match/snap common functionality
- *(api)* Translate internal structure to protobuf repr
- *(grpc)* Add builder to sdk and types, move pick method to metadata trait and simplify service translation
- *(config)* Add more options to the runtime config
- *(solver)* Add optional precomute: solver slower but easier to verify

### 💼 Other

- *(deps)* Require no dangling dependencies
- *(node)* Abstract map protoc. over codec::Entry impl
- *(proto)* Re-define edge information
- *(trait)* Rename Scan to Proximity
- *(api)* Decide on verb-service and verb-trait nomenclature
- *(proto)* Final sweep
- *(model)* Working toward new internal routing response model
- *(metadata)* Add metadata trait into relevant definitions and structures

### 🐛 Bug Fixes

- *(server)* Update paths
- *(tiles)* Implement required functionality for operational server example
- *(tiles)* Allow publishing by using fqn for fixture crate
- *(routers)* Local path dep
- *(clippy)* Clippy lints on benchmarks
- *(proto)* Format proto files
- *(codec)* Simplify export path for osm entry id
- *(simpl)* Simplify path definitions, docs and remove Arc<..> wrapper
- *(docs)* Document and format
- *(srv)* Provide ctx to make filter runtime-passable
- *(imports)* Normalize `codec` -> `routers_codec`
- *(imports)* Move prost and types to workspace-known version

### 📚 Documentation

- *(proto)* Match service rpcs

### ⚙️ General Changes

- *(primitives)* Require From<&M> to elide dsb
- *(access)* Derive accessablility checks
- *(proto)* Re-define costing heuristics
- *(cfg)* Staged configurations with adapters

