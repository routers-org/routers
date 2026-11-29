# Changelog

All notable changes to this project will be documented in this file.

## [0.2.3] - 2026-11-29

### 🐛 Bug Fixes

- Re-license to Polyform Noncommercial 1.0.0



## [0.2.2] - 2026-10-07

### 🚀 Features

- *(realtime)* Bound the carried match state
- *(trellis)* Build without std

### 🐛 Bug Fixes

- Explicit removals, stronger test harness with scenario testing

### ⚙️ Miscellaneous Tasks

- Drop unused deps and spell core/alloc paths ahead of no_std



## [0.2.1] - 2026-08-11

### 🚀 Features

- *(trellis)* Report the convergence point of a solve



## [0.2.0] - 2026-07-17

### 🚀 Features

- *(trellis)* Re-write the viterbi solver to be more idiomatic, reduce mutation, and become stateless
- *(transition)* Complete overhaul-refactor, written to support the trellis data structure

### 🐛 Bug Fixes

- *(trellis)* Move trellis bench to `benches` (canonical) and create transition crate template
- *(trellis)* Update benchmark location for trellis
- *(trellis)* Look over and review PR
- *(transition)* Convert `generate` trait-function to use LayerId


