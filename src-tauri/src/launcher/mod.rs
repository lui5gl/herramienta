use tauri::{AppHandle, Manager, PhysicalPosition, WindowEvent};

/// Debe coincidir con la etiqueta de la ventana en tauri.conf.json.
const LAUNCHER_WINDOW_LABEL: &str = "main";
/// Margen inferior (px lógicos) para no tapar la barra de tareas.
const BOTTOM_MARGIN: f64 = 60.0;
/// Margen lateral (px lógicos) respecto al borde derecho.
const SIDE_MARGIN: f64 = 12.0;

/// Coloca el launcher en la esquina inferior derecha del monitor primario.
pub fn anchor_bottom_right(app: &AppHandle) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(LAUNCHER_WINDOW_LABEL) else {
        return Ok(());
    };
    let Some(monitor) = window.primary_monitor()? else {
        return Ok(());
    };

    let scale = monitor.scale_factor();
    let size = window.outer_size()?;
    let screen = monitor.size();

    let x = screen.width as f64 - size.width as f64 - SIDE_MARGIN * scale;
    let y = screen.height as f64 - size.height as f64 - BOTTOM_MARGIN * scale;

    window.set_position(PhysicalPosition::new(x as i32, y as i32))
}

pub fn show(app: &AppHandle) -> tauri::Result<()> {
    match app.get_webview_window(LAUNCHER_WINDOW_LABEL) {
        Some(window) => window.show(),
        None => Ok(()),
    }
}

pub fn hide(app: &AppHandle) -> tauri::Result<()> {
    match app.get_webview_window(LAUNCHER_WINDOW_LABEL) {
        Some(window) => window.hide(),
        None => Ok(()),
    }
}

pub fn show_and_focus(app: &AppHandle) -> tauri::Result<()> {
    match app.get_webview_window(LAUNCHER_WINDOW_LABEL) {
        Some(window) => {
            window.show()?;
            window.set_focus()
        }
        None => Ok(()),
    }
}

pub fn toggle(app: &AppHandle) -> tauri::Result<()> {
    match app.get_webview_window(LAUNCHER_WINDOW_LABEL) {
        Some(window) if window.is_visible()? => window.hide(),
        Some(_) => show_and_focus(app),
        None => Ok(()),
    }
}

// Cerrar el launcher lo oculta: la app sigue en la bandeja para atender atajos y disparadores.
pub fn keep_resident(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LAUNCHER_WINDOW_LABEL) else {
        return;
    };
    let handle = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let _ = handle.hide();
        }
    });
}
