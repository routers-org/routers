# Changelog

All notable changes to this project will be documented in this file.

## [0.3.2] - 2026-11-29

### 🐛 Bug Fixes

- Re-license to Polyform Noncommercial 1.0.0



## [0.3.1] - 2026-10-07

### 🚀 Features

- *(trellis)* Build without std

### ⚙️ Miscellaneous Tasks

- Drop unused deps and spell core/alloc paths ahead of no_std



## [0.3.0] - 2026-08-11

### 🚀 Features

- Require PartialEq on the network runtime type

### 🚜 Refactor

- *(routers_network)* [**breaking**] Replace rstar spatial indices with geo-index RowIndex



## [0.2.0] - 2026-07-30

### 🚀 Features

- *(trait)* Use associated types for Metadata and Entry traits on Network



## [0.1.5] - 2026-07-17

### 🚀 Features

- *(network)* Simplify and extract mock network testing abstraction
- *(transition)* Complete overhaul-refactor, written to support the trellis data structure
- *(transition)* Include examples of batch and streaming matches

### 🐛 Bug Fixes

- *(root)* Update imports of tests and examples



## [0.1.4] - 2026-06-13

### 🚀 Features

- WASM Support ([#147](https://github.com/routers-org/routers/pull/147))
- Allow Compiling with `--all-features` ([#149](https://github.com/routers-org/routers/pull/149))

### 🐛 Bug Fixes

- Double-Copying and Padded Strategy in Sharding ([#151](https://github.com/routers-org/routers/pull/151))



## [0.1.3] - 2026-05-18

### 🐛 Bug Fixes

- *(changelog)* Remove footer



## [0.1.2] - 2026-05-05

### 🚀 Features

- Allow Saving to File ([#109](https://github.com/routers-org/routers/pull/109))

### 🐛 Bug Fixes

- Initial and Final Accuracies ([#98](https://github.com/routers-org/routers/pull/98))


## [0.1.1] - 2026-03-01

### 🚀 Features

- Impl for edges

### 💼 Other

- Dump changes
- Fixing more type resolutiosn
- Isolated trait definitions and with-knowledge based implementation strategy
- Formatting
- Knock off some more bugs
- Finalize as to work without req.
- Keep intersecting query

### 🐛 Bug Fixes

- Use generics to allow monomorphising the network trait
- As iterators to take adv. of parallelism

