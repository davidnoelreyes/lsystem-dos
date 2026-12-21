//! VFS mínimo (aislado).
#[derive(Clone,Copy,Debug)]
pub struct VfsEntry { pub name: [u8;64], pub name_len: usize, pub size: u32, pub is_dir: bool, pub attr: u8 }

pub trait FileSystem {
    fn name(&self) -> &'static str;
    fn read_file(&mut self, path:&[u8], out:&mut [u8]) -> Result<usize, &'static str>;
    fn write_file(&mut self, path:&[u8], data:&[u8]) -> Result<usize, &'static str>;
    fn list_dir(&mut self, path:&[u8], out:&mut [VfsEntry]) -> Result<usize, &'static str>;
}
