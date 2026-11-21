# Changelog

## [Unreleased]

### 🚀 Features

- Add support for the newer D6 hardware revision `3142:0060` (enumerates as `HOTSPOTEKUSB HID DEMO`): detection via `QUERIES`, protocol v3 (MaxOutputReportSize 1024), 112x112 image format, and Lanczos3 pre-scaling of button images (thanks @jacob5948, #7). Pending validation on real 0060 hardware.

### 🐛 Bug Fixes

- Fix button images on the 0007 revision being cropped on the top/left edges (icons looked stuck to the top-left with dead space bottom/right): the panel is 100x100, not 105x105. Measured on real hardware with a calibration grid.



### 🐛 Bug Fixes

- Fix ghost click on profile switch by forcing the event reader to protocol v3 and reading the actual key state byte instead of emitting a synthetic down+up pair (thanks @theGENreel, #3)
- Sync manifest.json version with Cargo.toml

## [0.2.1] - 2026-02-23

### 🚀 Features

- Add build to release

### 🐛 Bug Fixes

- correct cargo edition to 2024
- remove ref of template plugin name

## [0.2.0] - 2026-01-23

### 🚀 Features

- Adapt size of logo for Ampligame D6 - #1
- Change namespace from 99 to d6 to avoid duplication with the akp153 plugin

## [0.1.0] - 2025-11-28

### 🚀 Features

- First version, fork for akp153 Plugin with modification to work with Fifine Ampligame D6
