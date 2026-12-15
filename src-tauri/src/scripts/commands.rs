use std::thread;
use std::time::Instant;

use tauri::{
    AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

use super::job::Job;
use super::model::{
    LintReport, RunningInfo, Script, ScriptFinished, ScriptImportPreview, ScriptLanguage,
    ScriptOutput, ScriptRunRecord, ScriptVersion, SharedScript, check_content,
};
use super::{
    FINISHED_EVENT, OUTPUT_EVENT, RunningScript, SCRIPTS_WINDOW_LABEL, ScriptsState, lock, runner,
};
use crate::launcher;
use crate::share::{self, ImportStatus, LocalCopy, ShareKind};
use crate::storage::now_ms;

const WINDOW_WIDTH: f64 = 1000.0;
const WINDOW_HEIGHT: f64 = 680.0;
const WINDOW_MIN_WIDTH: f64 = 780.0;
const WINDOW_MIN_HEIGHT: f64 = 520.0;

/**
 * Abrir gestor de scripts
 *
 * Crea la ventana de scripts o la trae al frente si ya existe. Oculta el launcher
 * mientras está abierta y lo restaura al cerrarla.
 *
 * [Entrada]: Handle de la aplicación.
 * [Salida]: Error descriptivo si falla la creación de la ventana.
 */
// Async: en Windows crear ventanas desde un comando síncrono bloquea el hilo principal.
#[tauri::command]
pub async fn open_scripts(app: AppHandle) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window(SCRIPTS_WINDOW_LABEL) {
        existing.show().map_err(|e| e.to_string())?;
        existing.unminimize().map_err(|e| e.to_string())?;
        return existing.set_focus().map_err(|e| e.to_string());
    }

    let window = WebviewWindowBuilder::new(
        &app,
        SCRIPTS_WINDOW_LABEL,
        WebviewUrl::App("index.html".into()),
    )
    .title("Scripts")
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
pub fn list_scripts(state: State<'_, ScriptsState>) -> Vec<Script> {
    lock(&state.store).scripts().to_vec()
}

#[tauri::command]
pub fn create_script(
    state: State<'_, ScriptsState>,
    language: ScriptLanguage,
) -> Result<Script, String> {
    lock(&state.store).create(language)
}

/// Solo nombre y código son editables: identidad, revisión y fechas las gestiona el almacén.
#[tauri::command]
pub fn save_script(
    state: State<'_, ScriptsState>,
    id: u64,
    name: String,
    content: String,
) -> Result<Script, String> {
    lock(&state.store).update(id, &name, content)
}

#[tauri::command]
pub fn list_script_history(
    state: State<'_, ScriptsState>,
    id: u64,
) -> Result<Vec<ScriptVersion>, String> {
    lock(&state.store).history(id)
}

#[tauri::command]
pub fn delete_script(state: State<'_, ScriptsState>, id: u64) -> Result<(), String> {
    let running = lock(&state.running);
    if running.contains_key(&id) {
        return Err("Detén el script antes de eliminarlo".into());
    }
    let mut store = lock(&state.store);
    let uuid = store.get(id).map(|s| s.uuid);
    store.delete(id)?;
    if let Some(uuid) = uuid {
        state.runs.remove(uuid);
    }
    Ok(())
}

/// Ejecuciones terminadas del script, de la más reciente a la más antigua.
#[tauri::command]
pub fn list_script_runs(
    state: State<'_, ScriptsState>,
    id: u64,
) -> Result<Vec<ScriptRunRecord>, String> {
    let uuid = lock(&state.store)
        .get(id)
        .map(|s| s.uuid)
        .ok_or_else(|| format!("El script {id} no existe"))?;
    state.runs.list(uuid)
}

#[tauri::command]
pub fn list_running_scripts(state: State<'_, ScriptsState>) -> Vec<RunningInfo> {
    lock(&state.running)
        .iter()
        .map(|(id, r)| RunningInfo {
            script_id: *id,
            started_at: r.started_at,
        })
        .collect()
}

/**
 * Iniciar script guardado
 *
 * Lanza la versión persistida (no el borrador de la vista) y vuelve enseguida.
 * La salida llega por lotes en `scripts:output` y el final en `scripts:finished`;
 * el script puede quedarse abierto indefinidamente hasta que se detenga.
 *
 * [Entrada]: Id del script.
 * [Salida]: Script con la fecha de esta ejecución; error si no existe, ya está en marcha o no se pudo lanzar.
 */
#[tauri::command]
pub fn start_script(
    app: AppHandle,
    state: State<'_, ScriptsState>,
    id: u64,
) -> Result<Script, String> {
    let mut running = lock(&state.running);
    if running.contains_key(&id) {
        return Err("El script ya se está ejecutando".into());
    }
    let script = lock(&state.store)
        .get(id)
        .cloned()
        .ok_or_else(|| format!("El script {id} no existe"))?;
    let (uuid, revision) = (script.uuid, script.revision);
    let working_dir = app
        .path()
        .home_dir()
        .map_err(|e| format!("No se encontró la carpeta del usuario: {e}"))?;

    let (mut child, temp) =
        state
            .runner
            .spawn(&working_dir, id, script.language, &script.content)?;
    let job = match Job::for_process(&child) {
        Ok(job) => job,
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
    };
    let started = Instant::now();
    let started_at = now_ms();
    running.insert(
        id,
        RunningScript {
            job,
            killed: false,
            started_at,
        },
    );
    // Ya está en marcha: si no se puede anotar la fecha, se avisa en el log sin abortar.
    let script = lock(&state.store)
        .mark_run(id, started_at)
        .unwrap_or_else(|e| {
            eprintln!("No se pudo guardar la última ejecución del script {id}: {e}");
            script
        });
    drop(running);

    let output_app = app.clone();
    let pump = runner::pump_output(&mut child, move |lines| {
        let _ = output_app.emit(OUTPUT_EVENT, ScriptOutput { script_id: id, lines });
    });
    thread::spawn(move || {
        let status = child.wait();
        // Toda la salida se entrega antes del aviso de fin.
        let _ = pump.join();
        drop(temp);
        let killed = lock(&app.state::<ScriptsState>().running)
            .remove(&id)
            .is_some_and(|r| r.killed);
        let exit_code = status.ok().and_then(|s| s.code());
        let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        // Antes del aviso: la vista relee la bitácora al recibirlo.
        let record = ScriptRunRecord {
            started_at,
            duration_ms,
            exit_code,
            killed,
            revision,
        };
        if let Err(e) = app.state::<ScriptsState>().runs.push(uuid, record) {
            eprintln!("No se pudo anotar la ejecución del script {id}: {e}");
        }
        let _ = app.emit(
            FINISHED_EVENT,
            ScriptFinished {
                script_id: id,
                exit_code,
                duration_ms,
                killed,
            },
        );
    });
    Ok(script)
}

/// Mata el script y todos los procesos que haya lanzado.
#[tauri::command]
pub fn stop_script(state: State<'_, ScriptsState>, id: u64) -> Result<(), String> {
    let mut running = lock(&state.running);
    let entry = running
        .get_mut(&id)
        .ok_or("El script no se está ejecutando")?;
    entry.killed = true;
    entry.job.terminate()
}

#[tauri::command]
pub async fn lint_script(
    state: State<'_, ScriptsState>,
    language: ScriptLanguage,
    content: String,
) -> Result<LintReport, String> {
    check_content(&content)?;
    let runner = state.runner.clone();
    tauri::async_runtime::spawn_blocking(move || runner.lint(language, &content))
        .await
        .map_err(|e| e.to_string())?
}

/*
|-------------------------------------------------------------------------------
| Compartir e importar
|-------------------------------------------------------------------------------
*/

/// Código de una línea con la versión guardada del script.
#[tauri::command]
pub fn export_script(state: State<'_, ScriptsState>, id: u64) -> Result<String, String> {
    let store = lock(&state.store);
    let script = store
        .get(id)
        .ok_or_else(|| format!("El script {id} no existe"))?;
    share::encode(
        ShareKind::Script,
        &SharedScript {
            uuid: script.uuid,
            revision: script.revision,
            name: script.name.clone(),
            language: script.language,
            content: script.content.clone(),
        },
    )
}

#[tauri::command]
pub fn preview_script_import(
    state: State<'_, ScriptsState>,
    code: String,
) -> Result<ScriptImportPreview, String> {
    let shared = decode_shared(&code)?;
    let store = lock(&state.store);
    let existing = store.find_by_uuid(shared.uuid);
    let local = existing.map(|s| LocalCopy {
        id: s.id,
        revision: s.revision,
    });
    let identical = existing.is_some_and(|s| shared.matches(s));
    Ok(ScriptImportPreview {
        status: ImportStatus::compare(local, identical, shared.revision),
        line_count: shared.content.lines().count(),
        name: shared.name,
        language: shared.language,
        revision: shared.revision,
        local,
    })
}

/// Crea el script o actualiza el que tenga el mismo UUID (la copia local pasa al historial).
#[tauri::command]
pub fn import_script(state: State<'_, ScriptsState>, code: String) -> Result<Script, String> {
    let shared = decode_shared(&code)?;
    let running = lock(&state.running);
    let mut store = lock(&state.store);
    if let Some(existing) = store.find_by_uuid(shared.uuid)
        && running.contains_key(&existing.id)
    {
        return Err("Detén el script antes de actualizarlo".into());
    }
    store.import(shared)
}

fn decode_shared(code: &str) -> Result<SharedScript, String> {
    share::decode::<SharedScript>(code, ShareKind::Script)?.normalized()
}
