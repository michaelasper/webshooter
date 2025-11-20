# Handoff: Webshooter Rust/WebGPU FPS bootstrap

## Current state
- Rust crate with wasm entrypoint (`src/wasm.rs`) and shared engine core (`src/engine.rs`).
- Engine covers player controller fundamentals: yaw/pitch look with clamping, configurable move speeds (walk/sprint), air control, friction, gravity, jump, ground resolve, deterministic `Game::step`, and telemetry (`FrameOutcome`).
- WASM bootstrap creates/stylizes a canvas, requests WebGPU adapter/device, runs a warm-up sim tick, and renders a simple 2D overlay by default.
- Tooling: `wasm-pack`, target `wasm32-unknown-unknown`, `glam` for math, `wgpu` (webgl feature), `web-sys` for DOM/canvas.
- ChromeDriver bundled at `.bin/chromedriver` (142.0.7444.175); useful for headless wasm tests.
- Makefile added for common tasks (build, serve, fmt, fmt-check, clippy lint, native tests, wasm tests, clean).
- Python pinned via pyenv: `.python-version` set to `3.12.6`; zsh initialization in `~/.zshrc` loads pyenv + virtualenv if installed.

## How to run/build/test
- Build wasm: `make build` (dev) or `make build-release` (outputs `pkg/`).
- Serve locally: `make serve` then open `http://localhost:8080/index.html` (port via `HTTP_PORT`, interpreter via `PYTHON`).
- Native tests: `make test`.
- Browser tests (headless): `make test-wasm` (uses `.bin/chromedriver` by default; override `CHROMEDRIVER` if needed).
- Lint/format: `make fmt`, `make fmt-check`, `make lint`.

## Open problems / future ambitions
- Rendering: hook a real wgpu surface/swapchain to the canvas and add a clear pass, then start a render loop.
- Game loop: fixed timestep accumulator driving `Game::step`, decoupled from rendering; include frame pacing caps.
- Input: capture mouse-lock + pointer deltas and WASD keys; translate to `InputFrame` with sensitivity/scalar controls.
- Camera: expose view/projection matrices from yaw/pitch + position for rendering; consider head bob/lean parameters.
- Physics/world: stub collision beyond ground plane (AABB vs simple level geometry), add crouch height, slope handling.
- Networking hooks: keep the deterministic `step` interface ready for rollback/netcode; add seed/state serialization later.
- Content pipeline: assets for retro UI/skybox/weapons; choose formats and loading strategy (embed vs fetch).
- Performance/QA: measure wasm size and perf; replace deprecated canvas 2D fill calls; add lint/CI; fill in Cargo package metadata (description/repo/license).
