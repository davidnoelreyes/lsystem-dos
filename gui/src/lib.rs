#![no_std]
extern crate alloc;

// NOTA: allocator/panic_handler los provee rust-dos-kernel cuando se enlaza como dependencia.

pub mod screen;
pub mod grfx2;
pub mod events;
pub mod keyboard;
pub mod mouse;
pub mod error;
pub mod window;
pub mod xapps;
pub mod xlib;

pub use screen::{OzoneBuffer, TRect};
