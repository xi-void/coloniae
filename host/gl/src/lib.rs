//! Portable frame descriptions. Only Linux builds the EGL presenter.
#![deny(unsafe_op_in_unsafe_fn)]
use std::sync::Arc;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::Presenter;

#[derive(Clone, Copy)]
pub enum Pixels<'a> {
    Rgb(&'a [u32]),
    Composed(&'a [u32], &'a [Decal]),
    Indexed(&'a [u8], &'a [u32; 256]),
    /// R8 indices beneath a premultiplied AARRGGBB texture.
    Layered(&'a [u8], &'a [u32; 256], &'a [u32]),
}

pub struct Decal {
    pub pixels: Arc<Vec<u32>>,
    pub width: usize,
    pub at: [f32; 2],
    pub zoom: f32,
    pub transform: Transform,
}

pub enum Transform {
    Flat,
    Bend {
        root: [f32; 2],
        amplitude: [f32; 2],
        sway: f32,
        tip: f32,
    },
    Rotate {
        pivot: [f32; 2],
        angle: f32,
        projection: f32,
        // A displacement and receiver for the shadow pass.
        shadow: Option<(Arc<Vec<u32>>, usize, [f32; 2])>,
    },
}
