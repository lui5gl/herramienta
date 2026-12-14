use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::launcher;
use crate::macros::{MacroEngine, STOP_SHORTCUT_LABEL};

const TRAY_ID: &str = "main";
const MENU_SHOW: &str = "show";
const MENU_STOP_MACRO: &str = "stop-macro";
const MENU_QUIT: &str = "quit";

/**
 * Crear icono de bandeja
 *
 * Mantiene la app accesible con el launcher oculto: clic izquierdo alterna el
 * launcher y el menú permite detener macros o salir.
 *
 * [Entrada]: Handle de la aplicación.
 * [Salida]: Error de Tauri si falla la creación del menú o del icono.
 */
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, MENU_SHOW, "Mostrar herramientas", true, None::<&str>)?;
    let stop = MenuItem::with_id(
        app,
        MENU_STOP_MACRO,
        format!("Detener macro ({STOP_SHORTCUT_LABEL})"),
        true,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, MENU_QUIT, "Salir", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &stop, &separator, &quit])?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Herramientas")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            MENU_SHOW => {
                let _ = launcher::show_and_focus(app);
            }
            MENU_STOP_MACRO => app.state::<MacroEngine>().stop(app),
            MENU_QUIT => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let _ = launcher::toggle(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}
