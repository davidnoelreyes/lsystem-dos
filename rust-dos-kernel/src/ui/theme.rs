//! Tema Windows Manager L-SYSTEM inspirado en oZone GUI r248 (Phoenix).
//! Referencias extraídas de ozonegui-code-r248-trunk:
//! - src/xlib/skin.c: SysColors[0]=3dtext, [1]=3dface, [2]=3dlight, [3]=3ddark, [4]=3dover
//! - bin/SYSTEM/SKINS/Classix.ini: 3dtext="0,0,0", 3dface="212,208,200"
//! - bin/SYSTEM/SKINS/ozone.ini: WindowTitleActive color="255,255,255", WindowTitlePassive color="0,0,0",
//!   Button color="0,0,0", ButtonDisabled color="100,100,100"; bordes left/right/top/bottom=6 (ozone) / 4-5 (classix)
use win11_shell::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeKind { Dark, Light }

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub kind: ThemeKind,
    pub desktop_top: Color,
    pub desktop_bottom: Color,
    pub window_bg: Color,
    pub title_focused: Color,
    pub title_unfocused: Color,
    pub text: Color,
    pub text_dim: Color,
    pub accent: Color,
    pub border: Color,
    pub taskbar: Color,
    pub button: Color,
    pub button_hover: Color,
    pub button_press: Color,
}

impl Theme {
    pub const fn dark() -> Self {
        Self {
            kind: ThemeKind::Dark,
            // Phoenix/oZone-inspired desktop (teal/blue)
            desktop_top: Color::rgb(0x0B, 0x4A, 0x6A),
            desktop_bottom: Color::rgb(0x1A, 0x7A, 0x9A),
            window_bg: Color::rgb(0xD4, 0xD0, 0xC8), // 3dface (212,208,200)
            title_focused: Color::rgb(0x00, 0x58, 0xA8), // active title blue
            title_unfocused: Color::rgb(0x7A, 0x7A, 0x7A),
            text: Color::rgb(0x00, 0x00, 0x00), // 3dtext
            text_dim: Color::rgb(0x64, 0x64, 0x64),
            accent: Color::rgb(0x2E, 0x8B, 0xC0),
            border: Color::rgb(0x40, 0x40, 0x40),
            taskbar: Color::rgb(0xC0, 0xC8, 0xD0),
            button: Color::rgb(0xD4, 0xD0, 0xC8),
            button_hover: Color::rgb(0xE4, 0xE0, 0xD8),
            button_press: Color::rgb(0xB8, 0xB4, 0xAC),
        }
    }
    pub const fn light() -> Self {
        Self {
            kind: ThemeKind::Light,
            desktop_top: Color::rgb(0x3A, 0x8F, 0xB5),
            desktop_bottom: Color::rgb(0x7E, 0xC8, 0xDE),
            window_bg: Color::rgb(0xD4, 0xD0, 0xC8),
            title_focused: Color::rgb(0x00, 0x58, 0xA8),
            title_unfocused: Color::rgb(0x88, 0x88, 0x88),
            text: Color::rgb(0x00, 0x00, 0x00),
            text_dim: Color::rgb(0x64, 0x64, 0x64),
            accent: Color::rgb(0x2E, 0x8B, 0xC0),
            border: Color::rgb(0x40, 0x40, 0x40),
            taskbar: Color::rgb(0xD4, 0xD0, 0xC8),
            button: Color::rgb(0xD4, 0xD0, 0xC8),
            button_hover: Color::rgb(0xE8, 0xE4, 0xDC),
            button_press: Color::rgb(0xB8, 0xB4, 0xAC),
        }
    }
    pub fn toggle(&self)->Self{ match self.kind { ThemeKind::Dark=>Self::light(), ThemeKind::Light=>Self::dark() } }
}

pub static mut CURRENT_THEME: Theme = Theme::dark();
pub fn current() -> Theme { unsafe { CURRENT_THEME } }
pub fn set_theme(t:Theme){ unsafe { CURRENT_THEME = t; } }
pub fn toggle_theme(){ unsafe { CURRENT_THEME = CURRENT_THEME.toggle(); } }
