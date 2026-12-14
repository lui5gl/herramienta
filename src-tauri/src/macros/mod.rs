// Público: generate_handler! necesita la ruta real de los comandos, no un re-export.
mod apps;
pub mod commands;
mod engine;
mod model;
mod player;
mod recorder;
mod store;

use std::sync::{Mutex, MutexGuard, PoisonError};

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{
    Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutEvent, ShortcutState,
};

pub use engine::MacroEngine;
use store::MacroStore;

// Deben coincidir con src/macros/api/macrosBridge.ts
const MACROS_WINDOW_LABEL: &str = "macros";
const STATUS_EVENT: &str = "macros:status";
const RECORDED_EVENT: &str = "macros:recorded";
const ERROR_EVENT: &str = "macros:error";
// Debe coincidir con stop_shortcut() y con STOP_SHORTCUT_KEYS en src/macros/constants.ts
pub const STOP_SHORTCUT_LABEL: &str = "Ctrl+Alt+F12";

// Tecla F: con AltGr (= Ctrl+Alt) no produce caracteres en ninguna distribución de teclado.
fn stop_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::F12)
}

// Un pánico en un hook no debe inutilizar el motor para el resto de la sesión.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/**
 * Iniciar macros
 *
 * Carga las macros guardadas, registra el atajo de parada y los atajos de cada
 * macro, y arranca la vigilancia de aplicaciones.
 *
 * [Entrada]: Handle de la aplicación durante el setup.
 * [Salida]: Error si no se puede resolver o leer el directorio de datos.
 */
pub fn setup(app: &AppHandle) -> Result<(), String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se encontró el directorio de datos: {e}"))?;
    app.manage(MacroEngine::new(MacroStore::load(dir)?));
    if let Err(e) = app.global_shortcut().register(stop_shortcut()) {
        eprintln!("No se pudo registrar {STOP_SHORTCUT_LABEL} para detener macros: {e}");
    }
    app.state::<MacroEngine>().register_saved_hotkeys(app);
    apps::spawn_watcher(app.clone());
    Ok(())
}

pub fn on_shortcut(app: &AppHandle, shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() != ShortcutState::Pressed {
        return;
    }
    let engine = app.state::<MacroEngine>();
    if shortcut.id() == stop_shortcut().id() {
        engine.stop(app);
    } else if let Some(id) = engine.macro_for_shortcut(shortcut) {
        engine.toggle_from_hotkey(app, id);
    }
}
