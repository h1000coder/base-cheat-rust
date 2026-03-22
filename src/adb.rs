use std::process::{Command, Stdio, Child};
use std::io::{Write, BufRead, BufReader};
use std::sync::{Arc, Mutex};
use std::thread;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ,
};
use windows::Win32::System::ProcessStatus::K32GetModuleFileNameExW;
use windows::Win32::Foundation::{CloseHandle, MAX_PATH};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW,
    PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};

use std::time::Duration;

pub struct Adb {
    path: String,
    output: Arc<Mutex<String>>,
    process: Option<Child>,
}

impl Adb {
    pub fn new(path: &str) -> Self {
        Self {
            path: path.to_string(),
            output: Arc::new(Mutex::new(String::new())),
            process: None,
        }
    }

    pub fn kill(&self) {
        let _ = Command::new(&self.path)
            .arg("kill-server")
            .status();

        let _ = Command::new("taskkill")
            .args(["/F", "/IM", "HD-Adb.exe"])
            .status();
    }

    pub fn start(&mut self) -> bool {
        let _ = Command::new(&self.path)
            .arg("kill-server")
            .status();

        let _ = Command::new(&self.path)
            .arg("devices")
            .status();

        let mut child = Command::new(&self.path)
            .args([
                "shell",
                "getprop ro.secure ; /boot/android/android/system/xbin/bstk/su",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("Failed to start adb");

        let output = self.output.clone();

        // Thread para ler stdout
        if let Some(stdout) = child.stdout.take() {
            thread::spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.lines().flatten() {
                    output.lock().unwrap().push_str(&line);
                    output.lock().unwrap().push('\n');
                }
            });
        }

        self.process = Some(child);

        // Espera algum output
        while self.output.lock().unwrap().is_empty() {
            thread::sleep(std::time::Duration::from_millis(1));
        }

        true
    }

    pub fn find_module(&mut self, process_name: &str, module_name: &str) -> Option<u32> {
    let child = self.process.as_mut()?;
    let stdin = child.stdin.as_mut()?;

    // 1. Limpa o buffer e envia "ps"
    self.output.lock().unwrap().clear();
    writeln!(stdin, "ps").ok()?;

    // 2. Aguarda a resposta do PS
    let mut pid = String::new();
    let mut attempts = 0;

    while pid.is_empty() && attempts < 100 {
        thread::sleep(Duration::from_millis(10));
        let text = self.output.lock().unwrap().clone();
        
        if text.is_empty() { 
            attempts += 1;
            continue; 
        }

        for line in text.lines() {
            if line.contains(process_name) {
                // Lógica de extração de PID mais segura que a do C#
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() > 1 {
                    // No Android/Linux, a segunda coluna do ps costuma ser o PID
                    pid = parts[1].to_string();
                    break;
                }
            }
        }
        attempts += 1;
    }

    if pid.is_empty() { return None; }

    // 3. Segunda etapa: Pegar o maps do PID encontrado
    self.output.lock().unwrap().clear();
    writeln!(stdin, "cat /proc/{}/maps", pid).ok()?;

    // Aguarda o output do maps
    let mut maps_text = String::new();
    attempts = 0;
    while maps_text.is_empty() && attempts < 100 {
        thread::sleep(Duration::from_millis(10));
        let text = self.output.lock().unwrap().clone();
        
        // Filtra pelo módulo (o grep manual no Rust é mais confiável que o do shell às vezes)
        for line in text.lines() {
            if line.contains(module_name) {
                maps_text = line.to_string();
                break;
            }
        }
        attempts += 1;
    }

    if maps_text.is_empty() { return None; }

    // 4. Extrai o endereço base (primeira parte antes do '-')
    // Exemplo de linha: "7f88000-7f89000 r-xp ..."
    let base_str = maps_text.split('-').next()?;
    let base_addr = u32::from_str_radix(base_str, 16).ok()?;

    // 5. Finaliza o processo conforme o C#
    if let Some(mut child) = self.process.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
    self.kill(); // Assume que existe um método kill() no seu impl

    Some(base_addr)
}
}

pub fn get_hd_adb_path() -> Option<String> {
    unsafe {
        let snapshot =
            CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;

        let mut entry = PROCESSENTRY32W::default();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snapshot, &mut entry).is_err() {
            return None;
        }

        loop {
            let exe_name = String::from_utf16_lossy(
                &entry.szExeFile,
            )
            .trim_end_matches('\0')
            .to_string();

            if exe_name.eq_ignore_ascii_case("HD-Player.exe") {
                let handle = OpenProcess(
                    PROCESS_QUERY_INFORMATION | PROCESS_VM_READ,
                    false,
                    entry.th32ProcessID,
                )
                .ok()?;

                let mut buf = [0u16; MAX_PATH as usize];

                let len = K32GetModuleFileNameExW(
                    handle,
                    None,
                    &mut buf,
                );

                let _ = CloseHandle(handle);

                if len == 0 {
                    return None;
                }

                let full_path =
                    String::from_utf16_lossy(&buf[..len as usize]);

                // 🔥 Troca o nome
                let adb_path =
                    full_path.replace("HD-Player.exe", "HD-Adb.exe");

                return Some(adb_path);
            }

            if Process32NextW(snapshot, &mut entry).is_err() {
                break;
            }
        }
    }

    None
}