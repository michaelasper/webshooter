# Webshooter Engine Design (Draft)

## Goals & Constraints
- Rust-first, deterministic simulation with fixed-step `Game::step` for rollback/netcode and replay.
- Targets: WASM/WebGPU (browser) and native (tools/tests/headless bots).
- Keep engine rendering-agnostic; expose camera/view/projection and state snapshots for any frontend.
- Simple, debuggable data structures; avoid macros/codegen where not needed.
- Performance: predictable allocations, no per-frame heap churn; SIMD-friendly math (via `glam`).
- Portability: WebGPU backend via `wgpu` with WebGL fallback; no platform-specific code inside core sim.

## Architecture Overview
- **Engine Core (`engine` crate)**: Pure simulation; owns world state, players, physics, collision, camera math.
- **Frontend Adapters**: WASM/WebGPU renderer + input capture (`webshooter-wasm`), potential native renderer/tooling apps.
- **Networking Layer (future)**: Deterministic rollback-ready API; stateless input frames, snapshot/restore hooks.
- **Assets/Content (future)**: Data-driven world/weapon definitions; pluggable loaders for web/native.

## Engine Core Components
- **Config**: Tunable parameters (movement speeds, friction, gravity, jump, slope limits, crouch heights, look sensitivity, timestep cap). Loadable from JSON/TOML; support runtime overrides.
- **State**:
  - `PlayerState`: position/velocity, yaw/pitch, on_ground, stance (stand/crouch), timers (coyote time, jump buffer).
  - `WorldState`: static geometry refs (BSP/lightweight AABB map), dynamic entities (pickups, projectiles).
  - `Rng`/seed (optional) for deterministic events.
- **Input** (`InputFrame`): digital movement (WASD), look deltas, jump, sprint, crouch, fire, use; all frame-stamped.
- **Systems**:
  - **Camera**: view/projection matrices from yaw/pitch + offsets; head bob/lean optional; FOV configurable.
  - **Movement**: air/ground accel, friction, sprint, crouch, slope handling, step-up, ground resolve; max delta clamp.
  - **Collision**: start with ground-plane + simple AABB vs world; evolve to swept capsule vs static meshes; resolve penetration.
  - **Physics**: gravity, jump, fall damage hooks; future: projectiles with simple integration.
  - **Abilities/Weapons** (later): hitscan/projectile firing, ammo, rate-limiting, recoil/spread; deterministic randomness.
  - **Telemetry**: `FrameOutcome` (position, velocity, on_ground, forward, speed) plus optional debug channels (slope normal, collisions, perf counters).
- **Timestep**: fixed `dt` (e.g., 1/120 or 1/60); accumulator in frontend drives multiple steps per render.
- **Serialization Hooks**: `to_bytes`/`from_bytes` or `serde` for state snapshots (rollback/replay); optional compression.

## Rendering Layer (WASM/WebGPU)
- **Surface/Pipeline**: WebGPU with GL fallback; SRGB swapchain; depth buffer; module for shaders (e.g., WGSL).
- **Scene Data**: camera matrices from engine, simple world representations (grid/AABB debug), weapon viewmodel stub.
- **UI/Overlay**: debug HUD (FPS, pos/vel, on_ground flags), netstate indicators.
- **Asset Path**: inline WGSL for bootstrap; later a shader module system + texture buffers; consider KTX2 for compressed tex on web.
- **Render Loop**: requestAnimationFrame -> accumulate -> `Game::step` (N times) -> render; frame pacing cap.

## Input Handling (WASM)
- Pointer lock for look deltas; keyboard for movement/actions.
- Sensitivity/scalars configurable; deadzones/clamping handled before `InputFrame`.
- Pause/unlock handling; focus/blur resets input.

## Networking (Future)
- Deterministic sim ensures rollback-friendly.
- API:
  - `apply_input(frame: InputFrame, tick: u32)`
  - `step(dt) -> FrameOutcome`
  - `snapshot()` / `restore(snapshot)`
  - `checksum()` for state validation.
- Out-of-scope now: transport; but align data structures to be compact and endian-safe.

## Tooling & Tests
- **Native tests**: unit tests for movement, friction, jumping, collisions; property tests for invariants (no NaNs, energy bounds).
- **Browser tests**: wasm-bindgen headless Chrome (`make test-wasm`) validate sim parity and WebGPU bootstrap.
- **Benchmarks** (native): step perf, collision perf.
- **Debug Views**: feature-gated overlays for collision normals/volumes; optional CPU-side sim trace.

## Roadmap (Incremental)
1) Strengthen core movement: crouch/stand, slopes, step-up, coyote/jump-buffer timers.
2) Collision: move to swept capsule vs simple BSP/AABB map; add ground tagging and friction per surface.
3) Camera: expose view/proj; add head bob/lean toggles; configurable FOV.
4) Rendering: skybox or gradient background; simple level mesh; gun billboard/viewmodel; basic lighting (Lambert/unlit).
5) Loop/Pacing: fixed timestep accumulator; frame pacing cap; telemetry HUD.
6) Networking hooks: snapshot/restore, checksums, deterministic seeds; add rollback test harness.
7) Content pipeline: config files for weapons/movement; asset loader for web/native.

## Repository Layout (proposed)
- `engine/` (crate): pure sim + tests.
- `webshooter-wasm/` (crate): wasm_bindgen entry, WebGPU rendering, input.
- `shaders/`: WGSL sources shared by wasm crate.
- `assets/`: optional textures/models packed for web.
- `docs/`: design and tech notes (this doc).
