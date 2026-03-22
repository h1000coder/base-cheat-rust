use std::collections::HashMap;
use std::ffi::c_void;
use libloading::{Library, Symbol};
use std::path::Path;

// Definições dos tipos das funções da DLL
type FnCPU = unsafe extern "system" fn(isize, u32) -> isize;
type FnInternalRead = unsafe extern "system" fn(isize, u64, isize, u32) -> i32;
type FnCast = unsafe extern "system" fn(isize, u64, *mut u64) -> i32;
type FnInternalWrite = unsafe extern "system" fn(isize, u64, isize, u32) -> i32;

pub struct InternalMemory {
    p_vm: isize,
    cpu: isize,
    cache: HashMap<u64, u64>,
    // Mantemos as funções carregadas aqui
    fn_cpu: Symbol<'static, FnCPU>,
    fn_read: Symbol<'static, FnInternalRead>,
    fn_cast: Symbol<'static, FnCast>,
    fn_write: Symbol<'static, FnInternalWrite>,
    _lib: &'static Library, // Mantém a DLL na memória
}

impl InternalMemory {
    /// Carrega a DLL dinamicamente e inicializa a estrutura
    pub fn new(p_vm: isize, dll_path: impl AsRef<Path>) -> Result<Self, String> {
        unsafe {
            // Carrega a biblioteca e "vaza" para ter tempo de vida 'static
            let lib = Library::new(dll_path.as_ref()).map_err(|e| format!("Erro ao carregar DLL: {}", e))?;
            let lib_static: &'static Library = Box::leak(Box::new(lib));

            // Obtém os símbolos das funções
            let fn_cpu: Symbol<FnCPU> = lib_static.get(b"CPU\0").map_err(|e| e.to_string())?;
            let fn_read: Symbol<FnInternalRead> = lib_static.get(b"InternalRead\0").map_err(|e| e.to_string())?;
            let fn_cast: Symbol<FnCast> = lib_static.get(b"Cast\0").map_err(|e| e.to_string())?;
            let fn_write: Symbol<FnInternalWrite> = lib_static.get(b"InternalWrite\0").map_err(|e| e.to_string())?;

            let cpu = (fn_cpu)(p_vm, 0);

            Ok(Self {
                p_vm,
                cpu,
                cache: HashMap::new(),
                fn_cpu: std::mem::transmute(fn_cpu),
                fn_read: std::mem::transmute(fn_read),
                fn_cast: std::mem::transmute(fn_cast),
                fn_write: std::mem::transmute(fn_write),
                _lib: lib_static,
            })
        }
    }

    pub fn convert(&mut self, address: u64) -> Option<u64> {
        if let Some(&phys) = self.cache.get(&address) {
            return Some(phys);
        }

        unsafe {
            self.cpu = (self.fn_cpu)(self.p_vm, 0);
            let mut phys: u64 = 0;
            let status = (self.fn_cast)(self.cpu, address, &mut phys);

            if status == 0 {
                self.cache.insert(address, phys);
                Some(phys)
            } else {
                None
            }
        }
    }

    pub fn read<T: Copy>(&mut self, address: u64) -> Option<T> {
        let phys = self.convert(address)?;
        let mut buffer: T = unsafe { std::mem::zeroed() };
        let size = std::mem::size_of::<T>() as u32;

        let status = unsafe {
            (self.fn_read)(
                self.p_vm,
                phys,
                &mut buffer as *mut _ as isize,
                size,
            )
        };

        if status == 0 { Some(buffer) } else { None }
    }

    pub fn read_array<T: Copy>(&mut self, address: u64, array: &mut [T]) -> bool {
        let phys = match self.convert(address) {
            Some(p) => p,
            None => return false,
        };

        let size = (std::mem::size_of::<T>() * array.len()) as u32;

        let status = unsafe {
            (self.fn_read)(
                self.p_vm,
                phys,
                array.as_mut_ptr() as isize,
                size,
            )
        };

        status == 0
    }

    pub fn read_string(&mut self, address: u64, size: usize, unicode: bool) -> Option<String> {
        let mut buf = vec![0u8; size];
        if !self.read_array(address, &mut buf) { return None; }

        let s = if unicode {
            let u16_slice = unsafe {
                std::slice::from_raw_parts(buf.as_ptr() as *const u16, buf.len() / 2)
            };
            String::from_utf16_lossy(u16_slice)
        } else {
            String::from_utf8_lossy(&buf).into_owned()
        };

        Some(s.trim_end_matches('\0').to_string())
    }

    pub fn write<T: Copy>(&mut self, address: u64, value: T) -> bool {
        let phys = match self.convert(address) {
            Some(p) => p,
            None => return false,
        };

        let size = std::mem::size_of::<T>() as u32;
        let status = unsafe {
            (self.fn_write)(
                self.p_vm,
                phys,
                &value as *const _ as isize,
                size,
            )
        };
        status == 0
    }
}