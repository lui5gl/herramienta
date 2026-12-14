use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::launcher;
use crate::macros::{MacroEngine, STOP_SHORTCUT_LABEL};
use crate::proxy;

const TRAY_ID: &str = "main";
const MENU_SHOW: &str = "show";
const MENU_STOP_MACRO: &str = "stop-macro";
const MENU_QUIT: &str = "quit";
const MENU_PROXY_NONE: &str = "proxy:none";
const MENU_PROXY_PREFIX: &str = "proxy:";

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let show = MenuItem::with_id(app, MENU_SHOW, "Mostrar Taller", true, None::<&str>)?;
    let stop = MenuItem::with_id(
        app,
        MENU_STOP_MACRO,
        format!("Detener macro ({STOP_SHORTCUT_LABEL})"),
        true,
        None::<&str>,
    )?;
    let proxy_menu = build_proxy_menu(app)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, MENU_QUIT, "Salir", true, None::<&str>)?;
    Menu::with_items(app, &[&show, &stop, &proxy_menu, &separator, &quit])
}

// Sin estado legible no se marca ninguna opción: el menú sigue siendo útil para cambiar de proxy.
fn build_proxy_menu(app: &AppHandle) -> tauri::Result<Submenu<Wry>> {
    let status = proxy::status(app)
        .map_err(|e| eprintln!("No se pudo leer el proxy: {e}"))
        .ok();
    let active_id = status.as_ref().and_then(|s| s.active_id);
    let direct = status.as_ref().is_some_and(|s| !s.enabled);

    let mut items = vec![CheckMenuItem::with_id(
        app,
        MENU_PROXY_NONE,
        "Sin proxy",
        true,
        direct,
        None::<&str>,
    )?];
    for profile in proxy::profiles(app) {
        items.push(CheckMenuItem::with_id(
            app,
            format!("{MENU_PROXY_PREFIX}{}", profile.id),
            &profile.name,
            true,
            active_id == Some(profile.id),
            None::<&str>,
        )?);
    }
    let refs: Vec<&dyn IsMenuItem<Wry>> = items.iter().map(|i| i as &dyn IsMenuItem<Wry>).collect();
    Submenu::with_items(app, "Proxy", true, &refs)
}

/// Reconstruye el menú para reflejar perfiles y proxy activo actuales.
pub fn refresh(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    match build_menu(app) {
        Ok(menu) => {
            if let Err(e) = tray.set_menu(Some(menu)) {
                eprintln!("No se pudo actualizar el menú de la bandeja: {e}");
            }
        }
        Err(e) => eprintln!("No se pudo construir el menú de la bandeja: {e}"),
    }
}

fn on_proxy_selected(app: &AppHandle, menu_id: &str) {
    let id = if menu_id == MENU_PROXY_NONE {
        None
    } else {
        match menu_id[MENU_PROXY_PREFIX.len()..].parse::<u64>() {
            Ok(id) => Some(id),
            Err(_) => return,
        }
    };
    // Escribir en el registro y avisar al sistema puede tardar: no se bloquea el hilo del menú.
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(e) = proxy::activate(&app, id) {
            eprintln!("No se pudo cambiar el proxy: {e}");
            // El check ya cambió en el menú: se repone el estado real.
            refresh(&app);
        }
    });
}

/**
 * Crear icono de bandeja
 *
 * Mantiene la app accesible con el launcher oculto: clic izquierdo alterna el
 * launcher y el menú permite detener macros, cambiar de proxy o salir.
 *
 * [Entrada]: Handle de la aplicación.
 * [Salida]: Error de Tauri si falla la creación del menú o del icono.
 */
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app)?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Taller")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            MENU_SHOW => {
                let _ = launcher::show_and_focus(app);
            }
            MENU_STOP_MACRO => app.state::<MacroEngine>().stop(app),
            MENU_QUIT => app.exit(0),
            id if id.starts_with(MENU_PROXY_PREFIX) => on_proxy_selected(app, id),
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
