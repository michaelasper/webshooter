# Changelog

## Unreleased
### Added
- Space-gun viewmodel (low-poly) rendered in canvas; firing spawns engine projectiles from the camera toward crosshair.
- Basic projectile firing: primary click spawns a small cube projectile moving forward from camera; HUD updates with engine telemetry.
- Full pose-aware save/load flow wired to the engine: position, yaw, and pitch persist in `localStorage` and restore on Continue; New Game clears the save.
- In-canvas Doom-style menus with pause overlay (Save/Options/Return) that call into the WASM exports.
- HUD overlay showing engine `FrameOutcome` (tick, position, yaw/pitch, speed).
- Modularized wasm frontend (canvas/input/renderer/app) and integrated shared engine crate.

### Fixed
- Engine borrow issues in scene graph and FrameOutcome completeness to support the new HUD/saving.
