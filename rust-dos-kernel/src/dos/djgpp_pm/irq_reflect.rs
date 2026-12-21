//! Reflexión IRQ/excepciones a Ring 3 (0202h-0205h base).

pub static mut PM_IRQ_HANDLER: [(u16,u32); 256] = [(0,0);256];
pub static mut PM_EXC_HANDLER: [(u16,u32); 32] = [(0,0);32];

pub fn set_irq(irq:u8, sel:u16, off:u32) { unsafe { PM_IRQ_HANDLER[irq as usize]=(sel,off); } }
pub fn get_irq(irq:u8) -> (u16,u32) { unsafe { PM_IRQ_HANDLER[irq as usize] } }
pub fn set_exc(exc:u8, sel:u16, off:u32) { if exc<32 { unsafe { PM_EXC_HANDLER[exc as usize]=(sel,off); } } }
pub fn get_exc(exc:u8) -> (u16,u32) { if exc<32 { unsafe { PM_EXC_HANDLER[exc as usize] } } else { (0,0) } }
