# Webshooter (Rust + WebGPU bootstrap)

Rust-first hello-world scaffold for a Halo-esque arena shooter that runs in the browser via WebGPU.

## Prereqs
- Rust toolchain (`rustup.rs`) with `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`
- [`wasm-pack`](https://rustwasm.github.io/wasm-pack/installer/)
- A simple static file server (e.g. `python -m http.server 8080`)
- Chrome/Edge/Safari TP with WebGPU enabled

## Building
```bash
wasm-pack build --target web --dev
```
This outputs the wasm + JS shims to `./pkg`.

## Running locally
```bash
python -m http.server 8080
# visit http://localhost:8080/index.html
```
The canvas will report WebGPU adapter/device info in the browser console and draw a bootstrap overlay.

## Testing
- Native/unit tests: `cargo test`
- Browser tests (headless): `wasm-pack test --headless --chrome` (set `CHROMEDRIVER` if ChromeDriver isn’t on PATH; repo includes `.bin/chromedriver`)

## What this includes
- Rust `cdylib`/`rlib` crate with a wasm entrypoint and a host-testable core API.
- Core FPS engine module (`engine`) with:
  - Configurable physics (gravity, walk/sprint speeds, air control, friction).
  - Player controller (yaw/pitch, jump, ground resolve) and deterministic step function.
  - Unit tests for ground friction, forward motion, jumping, and view clamping.
- WebGPU handshake (adapter + device request) to prove the GPU stack is reachable.
- A styled landing page and canvas bootstrap ready for gameplay rendering.

### Engine usage (native or wasm)
```rust
use webshooter::engine::{Game, InputFrame};
use glam::Vec2;

let mut game = Game::new();
let input = InputFrame {
    movement: Vec2::new(0.0, 1.0),
    look_delta: Vec2::new(0.01, -0.02),
    jump: false,
    sprint: true,
};
let frame = game.step(&input, 1.0 / 60.0);
println!("player at {:?}, speed {}", frame.position, frame.speed);
```

## Next steps
- Wire a real render surface to the canvas (swapchain and clear pass).
- Integrate input handling (mouse-look + movement) and a fixed timestep.
- Add an asset pipeline (binary blobs or `include_bytes!`) for retro UI + arena geometry.
