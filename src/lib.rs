//! Bootstrap for a WebGPU-driven browser shooter prototype.
//!
//! The wasm entrypoint is only compiled for `wasm32` targets; the shared Rust bits
//! stay testable from `cargo test` on your host.

pub const BOOT_MESSAGE: &str = "Halo-style WebGPU bootstrap online";

pub mod engine;

#[cfg(target_arch = "wasm32")]
mod wasm;

#[cfg(target_arch = "wasm32")]
pub use wasm::run;

/// Returns a short status string used by both native tests and the wasm UI.
pub fn greeting() -> &'static str {
    BOOT_MESSAGE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_is_consistent() {
        assert_eq!(greeting(), BOOT_MESSAGE);
    }

    #[test]
    fn greeting_mentions_webgpu() {
        assert!(greeting().to_lowercase().contains("webgpu"));
    }
}
