//! Event handling for mouse and keyboard

pub type l_int = i32;
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_bool = i32;

#[repr(C)]
pub struct KeyEvent {
    pub code: u8,
    pub pressed: bool,
}

#[repr(C)]
pub struct MouseEvent {
    pub x: l_int,
    pub y: l_int,
    pub buttons: u8,
    pub moved: bool,
}

#[derive(Clone, Copy, PartialEq)]
#[repr(C)]
pub enum EventType {
    KeyDown,
    KeyUp,
    MouseMove,
    MouseDown,
    MouseUp,
}

pub struct Event {
    pub r#type: EventType,
    pub key: Option<KeyEvent>,
    pub mouse: Option<MouseEvent>,
}

impl Event {
    pub fn key_down(code: u8) -> Self {
        Event {
            r#type: EventType::KeyDown,
            key: Some(KeyEvent { code, pressed: true }),
            mouse: None,
        }
    }

    pub fn key_up(code: u8) -> Self {
        Event {
            r#type: EventType::KeyUp,
            key: Some(KeyEvent { code, pressed: false }),
            mouse: None,
        }
    }

    pub fn mouse_move(x: l_int, y: l_int) -> Self {
        Event {
            r#type: EventType::MouseMove,
            key: None,
            mouse: Some(MouseEvent { x, y, buttons: 0, moved: true }),
        }
    }

    pub fn mouse_down(button: u8) -> Self {
        Event {
            r#type: EventType::MouseDown,
            key: None,
            mouse: Some(MouseEvent { x: 0, y: 0, buttons: button, moved: false }),
        }
    }

    pub fn mouse_up(button: u8) -> Self {
        Event {
            r#type: EventType::MouseUp,
            key: None,
            mouse: Some(MouseEvent { x: 0, y: 0, buttons: button, moved: false }),
        }
    }
}
