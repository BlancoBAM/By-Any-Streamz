// HLS.js bindings are defined in lib.rs at the crate root level
// This file re-exports them for convenient importing

pub use crate::{Hls, is_supported, new, load_source, attach_media, on};