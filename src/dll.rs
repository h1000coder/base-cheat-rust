use std::{fs, env, path::PathBuf};
use dll_syringe::{Syringe, process::OwnedProcess};

pub fn inject_dll(path_dll: &str) {
    let target_process = OwnedProcess::find_first_by_name("HD-Player.exe").expect("Falha ao encontrar o processo do emulador");
    let syringe = Syringe::for_process(target_process);
    let _ = syringe.inject(path_dll).expect("Erro ao injetar dll");
}

pub fn extract_dll(name: &str, data: &[u8]) -> PathBuf {
    let path = env::temp_dir().join(name);
    fs::write(&path, data).expect("Falha do extrair");
    path
}