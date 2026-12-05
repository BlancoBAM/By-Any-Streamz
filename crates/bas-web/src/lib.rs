mod api;
mod components;
mod pages;
mod types;
mod ui;

pub use components::App;
pub use types::*;
pub use ui::ThemeState;

// HLS.js bindings - conditionally compiled
#[cfg(target_arch = "wasm32")]
#[path = "wasm/hls_bindings.rs"]
pub mod wasm_hls;

#[cfg(not(target_arch = "wasm32"))]
#[path = "wasm/hls_stub.rs"]
pub mod hls_stub;
