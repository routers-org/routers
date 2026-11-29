# Changelog

All notable changes to this project will be documented in this file.

## [0.3.4] - 2026-11-29

### 🐛 Bug Fixes

- Re-license to Polyform Noncommercial 1.0.0



## [0.3.3] - 2026-11-16

### ⚙️ Miscellaneous Tasks

- Update Cargo.lock dependencies



## [0.3.2] - 2026-11-11

### ⚙️ Miscellaneous Tasks

- Update Cargo.lock dependencies



## [0.3.1] - 2026-11-02

### ⚙️ Miscellaneous Tasks

- Declare the buffa 0.8 API break in schema, codec, rpc, realtime and routers



## [0.2.8] - 2026-10-07

### 🚀 Features

- *(trellis)* Build without std

### ⚙️ Miscellaneous Tasks

- Drop unused deps and spell core/alloc paths ahead of no_std



## [0.2.7] - 2026-09-21

### 🚀 Features

- *(realtime, shard)* Add graph artifact manifests with checksum verification



## [0.2.6] - 2026-09-07

### 🐛 Bug Fixes

- *(shards)* Only generate indicies when requested



## [0.2.5] - 2026-09-06

### 🚀 Features

- *(shard)* Implement partitioning
- S2 Cell Sharding Strategy ([#256](https://github.com/routers-org/routers/pull/256))
- Schema-Hash Fingerprinting ([#258](https://github.com/routers-org/routers/pull/258))



## [0.2.4] - 2026-09-01

### 🐛 Bug Fixes

- *(shard)* Honour --output in generate-shards
- Merge



## [0.2.3] - 2026-08-30

### 🚀 Features

- *(wasm)* Shard-loaded map-matching + routing WebAssembly component

### 💼 Other

- Isolate heavy dependency trees from everyday builds



## [0.2.2] - 2026-08-26

### ⚙️ Miscellaneous Tasks

- Updated the following local packages: routers_codec, routers_codec



## [0.2.1] - 2026-08-13

### ⚙️ Miscellaneous Tasks

- Update Cargo.lock dependencies



## [0.2.0] - 2026-08-11

### 🚜 Refactor

- *(routers_shard)* [**breaking**] Port sharded networks to RowIndex



## [0.1.4] - 2026-07-30

### 🚀 Features

- *(trait)* Use associated types for Metadata and Entry traits on Network



## [0.1.3] - 2026-07-22

### ⚙️ Miscellaneous Tasks

- Update Cargo.lock dependencies



## [0.1.1] - 2026-07-17

### 🐛 Bug Fixes

- *(root)* Update imports of tests and examples
- *(shard)* Include a binary to generate files into the shard cache from a given sourcefile
- *(infra)* Allow pbf and rt as args on their own

