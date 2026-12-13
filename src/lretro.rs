use libloading::Library;
use std::path::Path;

pub fn test_load_core(dll_path: &Path) -> Result<Library, libloading::Error> {
    unsafe {
        let lib = Library::new(dll_path)?;
        println!("SUCCESS: DLL loaded into memory!");
        Ok(lib)
    }
}