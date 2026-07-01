//! Bridge to the local Uncaged engine.
//!
//! The `warp` app crate also compiles to wasm (the web-compiled terminal),
//! where `uncaged_engine` (tokio + native HTTP + filesystem) is not
//! available. This tiny wasm-safe shim lets gate/onboarding code ask "is the
//! local bring-your-own-model engine active?" on every target without
//! sprinkling `cfg` at each call site.

/// Whether the local Uncaged engine is configured and active. Always
/// `false` on wasm (no local engine there).
#[cfg(not(target_family = "wasm"))]
pub fn engine_active() -> bool {
    uncaged_engine::is_active()
}

#[cfg(target_family = "wasm")]
pub fn engine_active() -> bool {
    false
}