//! Paleta base inspirada en Windows 11 (tema oscuro Mica/Acrylic).
//! Se usara en el Hito 3 por el compositor y los widgets.

use crate::color::Color;

/// Fondo tipo "Mica" oscuro.
pub const MICA_BASE: Color = Color::rgb(0x1F, 0x1F, 0x1F);
/// Superficie de ventana / panel elevado.
pub const SURFACE: Color = Color::rgb(0x2B, 0x2B, 0x2B);
/// Superficie de ventana inactiva.
pub const SURFACE_INACTIVE: Color = Color::rgb(0x20, 0x20, 0x20);
/// Capa translucida simulada (Acrylic) sobre el fondo.
pub const ACRYLIC_TINT: Color = Color::rgb(0x2C, 0x2C, 0x2C);
/// Azul de acento de Windows 11.
pub const ACCENT: Color = Color::rgb(0x60, 0xCD, 0xFF);
/// Acento mas profundo (botones, foco).
pub const ACCENT_DARK: Color = Color::rgb(0x00, 0x78, 0xD4);
/// Texto principal.
pub const TEXT_PRIMARY: Color = Color::rgb(0xFF, 0xFF, 0xFF);
/// Texto secundario.
pub const TEXT_SECONDARY: Color = Color::rgb(0xC8, 0xC8, 0xC8);
/// Texto deshabilitado.
pub const TEXT_DISABLED: Color = Color::rgb(0x8A, 0x8A, 0x8A);
/// Borde sutil de ventanas.
pub const BORDER_SUBTLE: Color = Color::rgb(0x3A, 0x3A, 0x3A);
/// Resaltado al pasar el raton (hover).
pub const HOVER: Color = Color::rgb(0x3A, 0x3A, 0x3A);
/// Rojo del boton cerrar.
pub const CLOSE_RED: Color = Color::rgb(0xC4, 0x2B, 0x1C);

/// Radios de esquina (en pixeles) usados por el lenguaje visual Windows 11.
pub const RADIUS_WINDOW: u32 = 8;
pub const RADIUS_FLYOUT: u32 = 12;
pub const RADIUS_PILL: u32 = 999;
