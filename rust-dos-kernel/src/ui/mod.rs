//! Windows Manager L-SYSTEM - puente UI.
//! La lógica de runtime de escritorio está migrada en módulos; mod.rs queda como punto de entrada.

use crate::drivers::fb::Framebuffer;

mod icons;
pub mod game_icons;

pub mod gfx;
pub mod compositor;
pub mod events;
pub mod wm;
pub mod theme;
pub mod anim;
pub mod widgets;
pub mod desktop;
pub mod apps;
pub mod ozone_bridge;
pub mod desktop_runtime;

pub fn run(fb: &mut Framebuffer) -> ! {
    desktop_runtime::run(fb)
}
