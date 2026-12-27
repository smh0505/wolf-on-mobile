//! Frame loop gluing the VM, renderer, audio and input together; save/load.

/// Renderer used by the hosts. Re-exported so hosts depend only on `wolf-runtime`.
pub use wolf_render as render;
