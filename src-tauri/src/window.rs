use tauri::{AppHandle, Manager, PhysicalPosition};

/// Margen inferior (px lógicos) para no tapar la barra de tareas.
const BOTTOM_MARGIN: f64 = 60.0;
/// Margen lateral (px lógicos) respecto al borde derecho.
const SIDE_MARGIN: f64 = 12.0;

/// Coloca la ventana principal en la esquina inferior derecha del monitor primario.
pub fn anchor_bottom_right(app: &AppHandle) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window("main") else {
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
