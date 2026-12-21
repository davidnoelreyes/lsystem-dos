//! Interfaz unificada de NIC.
pub trait NetDevice {
    fn name(&self) -> &'static str;
    fn mac(&self) -> [u8;6];
    fn is_ready(&self) -> bool;
    fn send(&mut self, frame:&[u8]) -> Result<(), &'static str>;
    fn poll_rx(&mut self, out:&mut [u8]) -> Option<usize>;
}
