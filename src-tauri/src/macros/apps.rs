use std::collections::HashSet;
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};

use super::MacroEngine;

/// Frecuencia de sondeo de procesos: equilibrio entre latencia del disparo y consumo.
const APP_POLL_INTERVAL: Duration = Duration::from_millis(1000);

/// Nombres de ejecutable en minúsculas de todos los procesos en ejecución.
pub fn running_executables() -> Result<HashSet<String>, String> {
    let mut names = HashSet::new();
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
            .map_err(|e| format!("No se pudo listar los procesos: {e}"))?;
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut found = Process32FirstW(snapshot, &mut entry).is_ok();
        while found {
            let len = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            names.insert(String::from_utf16_lossy(&entry.szExeFile[..len]).to_lowercase());
            found = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    Ok(names)
}

/**
 * Vigilar aperturas de aplicaciones
 *
 * Sondea los procesos y avisa al motor de los ejecutables que acaban de aparecer.
 * Las apps ya abiertas al arrancar no disparan macros.
 *
 * [Entrada]: Handle de la aplicación; el motor debe estar gestionado.
 */
pub fn spawn_watcher(app: AppHandle) {
    thread::spawn(move || {
        // Sin una primera foto válida, todo lo abierto parecería recién lanzado.
        let mut previous: Option<HashSet<String>> = None;
        loop {
            if let Ok(current) = running_executables() {
                if let Some(previous) = &previous {
                    let launched: HashSet<&String> = current.difference(previous).collect();
                    if !launched.is_empty() {
                        app.state::<MacroEngine>().on_apps_launched(&app, &launched);
                    }
                }
                previous = Some(current);
            }
            thread::sleep(APP_POLL_INTERVAL);
        }
    });
}
