use std::ops::RangeInclusive;
use std::thread;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use super::MACROS_WINDOW_LABEL;
use super::apps::running_executables;
use super::engine::{MacroEngine, MacroStatus, PlayOrigin};
use super::model::{Macro, MacroImportPreview, SharedMacro};
use crate::launcher;
use crate::share::{self, ImportStatus, LocalCopy, ShareKind};

const WINDOW_WIDTH: f64 = 1000.0;
const WINDOW_HEIGHT: f64 = 680.0;
const WINDOW_MIN_WIDTH: f64 = 780.0;
const WINDOW_MIN_HEIGHT: f64 = 520.0;
// Debe coincidir con CURSOR_CAPTURE_SECONDS en src/macros/constants.ts
const CAPTURE_DELAY_SECONDS: RangeInclusive<u8> = 1..=10;

/// Píxeles físicos del escritorio virtual, el mismo sistema que usan los pasos de ratón.
#[derive(Serialize)]
pub struct CursorPosition {
    x: i32,
    y: i32,
}

/**
 * Abrir gestor de macros
 *
 * Crea la ventana de macros o la trae al frente si ya existe. Oculta el launcher
 * mientras está abierta y lo restaura al cerrarla.
 *
 * [Entrada]: Handle de la aplicación.
 * [Salida]: Error descriptivo si falla la creación de la ventana.
 */
// Async: en Windows crear ventanas desde un comando síncrono bloquea el hilo principal.
#[tauri::command]
pub async fn open_macros(app: AppHandle) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window(MACROS_WINDOW_LABEL) {
        existing.show().map_err(|e| e.to_string())?;
        existing.unminimize().map_err(|e| e.to_string())?;
        return existing.set_focus().map_err(|e| e.to_string());
    }

    let window = WebviewWindowBuilder::new(
        &app,
        MACROS_WINDOW_LABEL,
        WebviewUrl::App("index.html".into()),
    )
    .title("Macros")
    .inner_size(WINDOW_WIDTH, WINDOW_HEIGHT)
    .min_inner_size(WINDOW_MIN_WIDTH, WINDOW_MIN_HEIGHT)
    .center()
    .build()
    .map_err(|e| e.to_string())?;

    let app_handle = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Destroyed = event {
            let _ = launcher::show(&app_handle);
        }
    });

    launcher::hide(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_macros(engine: State<'_, MacroEngine>) -> Vec<Macro> {
    engine.macros()
}

#[tauri::command]
pub fn create_macro(engine: State<'_, MacroEngine>) -> Result<Macro, String> {
    engine.create_empty()
}

#[tauri::command]
pub fn save_macro(
    app: AppHandle,
    engine: State<'_, MacroEngine>,
    item: Macro,
) -> Result<Macro, String> {
    engine.save(&app, item)
}

#[tauri::command]
pub fn delete_macro(app: AppHandle, engine: State<'_, MacroEngine>, id: u64) -> Result<(), String> {
    engine.delete(&app, id)
}

#[tauri::command]
pub fn start_recording(
    app: AppHandle,
    engine: State<'_, MacroEngine>,
    record_mouse_moves: bool,
) -> Result<(), String> {
    engine.start_recording(&app, record_mouse_moves)
}

#[tauri::command]
pub fn play_macro(app: AppHandle, engine: State<'_, MacroEngine>, id: u64) -> Result<(), String> {
    engine.play(&app, id, PlayOrigin::Window)
}

#[tauri::command]
pub fn stop_macro(app: AppHandle, engine: State<'_, MacroEngine>) {
    engine.stop(&app);
}

#[tauri::command]
pub fn get_macro_status(engine: State<'_, MacroEngine>) -> MacroStatus {
    engine.status()
}

/// Código de una línea con la versión guardada (sin atajo ni disparador, que son personales).
#[tauri::command]
pub fn export_macro(engine: State<'_, MacroEngine>, id: u64) -> Result<String, String> {
    let item = engine
        .macros()
        .into_iter()
        .find(|m| m.id == id)
        .ok_or_else(|| format!("La macro {id} no existe"))?;
    share::encode(ShareKind::Macro, &SharedMacro::from_macro(&item))
}

#[tauri::command]
pub fn preview_macro_import(
    engine: State<'_, MacroEngine>,
    code: String,
) -> Result<MacroImportPreview, String> {
    let shared = decode_shared(&code)?;
    let existing = engine.find_by_uuid(shared.uuid);
    let local = existing.as_ref().map(|m| LocalCopy {
        id: m.id,
        revision: m.revision,
    });
    let identical = existing.as_ref().is_some_and(|m| shared.matches(m));
    Ok(MacroImportPreview {
        status: ImportStatus::compare(local, identical, shared.revision),
        step_count: shared.steps.len(),
        name: shared.name,
        revision: shared.revision,
        local,
    })
}

#[tauri::command]
pub fn import_macro(engine: State<'_, MacroEngine>, code: String) -> Result<Macro, String> {
    engine.import(decode_shared(&code)?)
}

fn decode_shared(code: &str) -> Result<SharedMacro, String> {
    share::decode::<SharedMacro>(code, ShareKind::Macro)?.normalized()
}

#[tauri::command]
pub async fn list_running_apps() -> Result<Vec<String>, String> {
    let mut names: Vec<String> = running_executables()?.into_iter().collect();
    names.sort_unstable();
    Ok(names)
}

/**
 * Capturar posición del cursor
 *
 * Oculta la ventana de macros, espera a que el usuario coloque el cursor sobre
 * el objetivo y lee su posición. La ventana vuelve a mostrarse aunque falle.
 *
 * [Entrada]: Segundos de cuenta atrás (1–10).
 * [Salida]: Posición en píxeles físicos; error si Windows no la proporciona.
 */
#[tauri::command]
pub async fn capture_cursor_position(
    app: AppHandle,
    delay_seconds: u8,
) -> Result<CursorPosition, String> {
    if !CAPTURE_DELAY_SECONDS.contains(&delay_seconds) {
        return Err(format!(
            "La cuenta atrás debe estar entre {} y {} s",
            CAPTURE_DELAY_SECONDS.start(),
            CAPTURE_DELAY_SECONDS.end()
        ));
    }
    let window = app.get_webview_window(MACROS_WINDOW_LABEL);
    if let Some(window) = &window {
        window.hide().map_err(|e| e.to_string())?;
    }
    let delay = Duration::from_secs(u64::from(delay_seconds));
    let position = tauri::async_runtime::spawn_blocking(move || {
        thread::sleep(delay);
        let mut point = POINT::default();
        unsafe { GetCursorPos(&mut point) }
            .map(|()| CursorPosition {
                x: point.x,
                y: point.y,
            })
            .map_err(|e| format!("No se pudo leer la posición del cursor: {e}"))
    })
    .await
    .map_err(|e| e.to_string())?;
    if let Some(window) = &window {
        let _ = window.show();
        let _ = window.set_focus();
    }
    position
}
