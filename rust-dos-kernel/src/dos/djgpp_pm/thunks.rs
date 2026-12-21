//! Thunks PM<->RM (0300h/0301h/0302h) - base aislada.
use super::context::DpmiRegs;

pub fn simulate_rm_int(int_no:u8, regs:&mut DpmiRegs) -> Result<(), &'static str> {
    // Integración real: la ruta 0300h del emu86 usa DPMI_REGS; esta API queda para el subsistema PM.
    let _ = (int_no, regs);
    Err("Thunk PM->RM físico no activo (requiere VM86/monitor)")
}
