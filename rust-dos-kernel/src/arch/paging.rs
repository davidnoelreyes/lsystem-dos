//! Paginación x86/x86_64 (base real). Ver también `crate::paging_gdt`.
pub use crate::paging_gdt::{init_paging_identity_16mb, paging_cr3, PageTable, PD, PT0, PT1, PT2, PT3};
