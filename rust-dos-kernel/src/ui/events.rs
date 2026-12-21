//! Sistema de eventos UI (inspirado en oZone GUI events/mouse/keyboard).
use super::gfx::Rect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton { Left, Right, Middle }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiEvent {
    MouseMove { x:i32, y:i32 },
    MouseDown { x:i32, y:i32, button:MouseButton },
    MouseUp { x:i32, y:i32, button:MouseButton },
    MouseDoubleClick { x:i32, y:i32, button:MouseButton },
    MouseScroll { x:i32, y:i32, delta:i32 },
    KeyDown { scancode:u8, ch:Option<u8> },
    KeyUp { scancode:u8 },
    FocusGained,
    FocusLost,
    TimerTick { ticks:u64 },
    CloseRequested,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Hit {
    pub hit: bool,
    pub local_x: i32,
    pub local_y: i32,
}

pub fn point_in(r:Rect, x:i32, y:i32)->bool{ r.contains(x,y) }
