//! Capa 2 (`win11-shell`): biblioteca `#![no_std]` independiente del kernel.
//!
//! En el Hito 1 aporta los tipos base de color y formato de pixel que usa el
//! framebuffer del kernel. En los hitos 3 y 4 crecera aqui el compositor de
//! ventanas, el motor 2D y los widgets con estetica Windows 11, sin depender
//! de Linux, Windows ni de la libreria estandar.

#![no_std]

pub mod color;
pub mod geom;
pub mod theme;

pub use color::{Color, PixelFormat};
pub use geom::{Point, Rect, Size};
