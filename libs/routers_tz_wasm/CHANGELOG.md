# Changelog

All notable changes to this project will be documented in this file.

## [0.2.2] - 2027-01-01

### 🐛 Bug Fixes

- Re-license to Polyform Noncommercial 1.0.0

### ⚡ Performance

- *(tz)* Return static zone refs inline instead of cloned Vec



## [0.2.1] - 2026-11-16

### ⚙️ Miscellaneous Tasks

- Updated the following local packages: routers_tz



## [0.2.0] - 2026-11-11

### 🚀 Features

- *(tz)* [**breaking**] Resolve zones from jiff's bundled tz database

### ⚡ Performance

- *(tz)* [**breaking**] Delta-encode the s2 cell index
- *(tz)* [**breaking**] Resolve each zone once and read its offset in one search


