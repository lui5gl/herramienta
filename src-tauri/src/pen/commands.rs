use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

use super::PEN_WINDOW_LABEL;
use super::passthrough::{PenState, apply_passthrough, passthrough_shortcut};
use crate::launcher;

#[tauri::command]
pub fn set_pen_passthrough(app: AppHandle, enabled: bool) -> Result<(), String> {
    apply_passthrough(&app, enabled).map_err(|e| e.to_string())
}

/**
 * Abrir Epic Pen
 *
 * Crea una ventana transparente a pantalla completa sobre el monitor primario
 * para dibujar encima del escritorio. Si ya existe, solo la enfoca.
 * Oculta el launcher mientras la superposición está abierta y lo restaura al cerrarla.
 *
 * [Entrada]: Handle de la aplicación.
 * [Salida]: Error descriptivo si no hay monitor o falla la creación de la ventana.
 */
// Async: en Windows crear ventanas desde un comando síncrono bloquea el hilo principal.
#[tauri::command]
pub async fn open_pen(app: AppHandle) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window(PEN_WINDOW_LABEL) {
        return existing.set_focus().map_err(|e| e.to_string());
    }

    let monitor = app
        .primary_monitor()
        .map_err(|e| e.to_string())?
        .ok_or("No se encontró un monitor primario")?;

    // Sin el atajo no habría forma de salir del modo trabajo, así que es requisito para abrir.
    app.global_shortcut()
        .register(passthrough_shortcut())
        .map_err(|e| format!("No se pudo registrar el atajo Ctrl+Alt+D (¿lo usa otra aplicación?): {e}"))?;
    app.state::<PenState>().reset();

    let window = WebviewWindowBuilder::new(&app, PEN_WINDOW_LABEL, WebviewUrl::App("index.html".into()))
        .title("Epic Pen")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .visible(false)
        .build()
        .map_err(|e| {
            let _ = app.global_shortcut().unregister(passthrough_shortcut());
            e.to_string()
        })?;

    let app_handle = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Destroyed = event {
            let _ = app_handle.global_shortcut().unregister(passthrough_shortcut());
            app_handle.state::<PenState>().reset();
            let _ = launcher::show(&app_handle);
        }
    });

    window.set_position(*monitor.position()).map_err(|e| e.to_string())?;
    window.set_size(*monitor.size()).map_err(|e| e.to_string())?;
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())?;

    launcher::hide(&app).map_err(|e| e.to_string())
}
