use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut, ShortcutEvent, ShortcutState};

use super::PEN_WINDOW_LABEL;

// Debe coincidir con PASSTHROUGH_EVENT en src/pen/api/penBridge.ts
const PASSTHROUGH_EVENT: &str = "pen:passthrough";

/// Estado del modo trabajo: la superposición deja pasar el ratón a las ventanas de debajo.
#[derive(Default)]
pub struct PenState {
    passthrough: AtomicBool,
}

impl PenState {
    pub(super) fn reset(&self) {
        self.passthrough.store(false, Ordering::Relaxed);
    }
}

// Global: en modo trabajo la superposición no recibe teclado ni ratón.
pub(crate) fn passthrough_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyD)
}

/**
 * Aplicar modo trabajo
 *
 * Activa o desactiva el paso del ratón a través de la superposición y notifica
 * a la vista. Al volver a dibujar, recupera el foco para los atajos locales.
 *
 * [Entrada]: Handle de la aplicación y estado deseado.
 * [Salida]: Error de Tauri si falla la ventana o la emisión; no hace nada si no está abierta.
 */
pub(super) fn apply_passthrough(app: &AppHandle, enabled: bool) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(PEN_WINDOW_LABEL) else {
        return Ok(());
    };
    window.set_ignore_cursor_events(enabled)?;
    if !enabled {
        window.set_focus()?;
    }
    app.state::<PenState>().passthrough.store(enabled, Ordering::Relaxed);
    app.emit(PASSTHROUGH_EVENT, enabled)
}

pub fn on_shortcut(app: &AppHandle, shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() != ShortcutState::Pressed || *shortcut != passthrough_shortcut() {
        return;
    }
    let enabled = !app.state::<PenState>().passthrough.load(Ordering::Relaxed);
    if let Err(e) = apply_passthrough(app, enabled) {
        eprintln!("No se pudo cambiar el modo trabajo: {e}");
    }
}
