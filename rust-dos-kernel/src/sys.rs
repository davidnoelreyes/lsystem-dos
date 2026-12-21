//! Subsistema base (usuarios/sesión) - base real mínima.

#[derive(Clone, Copy)]
pub struct User {
    pub name: &'static [u8],
    pub uid: u16,
    pub gid: u16,
}

const USERS: &[User] = &[
    User { name: b"root", uid: 0, gid: 0 },
    User { name: b"user", uid: 1000, gid: 1000 },
];

static mut CURRENT_UID: u16 = 0;

pub fn current_uid() -> u16 { unsafe { CURRENT_UID } }
pub fn set_current_uid(uid: u16) { unsafe { CURRENT_UID = uid; } }

pub fn current_user_name() -> &'static [u8] {
    let uid = current_uid();
    for u in USERS { if u.uid == uid { return u.name; } }
    b"unknown"
}

pub fn login(name: &[u8]) -> bool {
    for u in USERS {
        if u.name == name { unsafe { CURRENT_UID = u.uid; } return true; }
    }
    false
}

pub fn users() -> &'static [User] { USERS }
