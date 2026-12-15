// Público: generate_handler! necesita la ruta real de los comandos, no un re-export.
pub mod commands;
mod history;
mod job;
mod model;
mod runner;
mod runs;
mod store;

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tauri::{AppHandle, Manager};

use job::Job;
use runner::Runner;
use runs::ScriptRunLog;
use store::ScriptStore;

// Deben coincidir con src/scripts/api/scriptsBridge.ts
const SCRIPTS_WINDOW_LABEL: &str = "scripts";
const OUTPUT_EVENT: &str = "scripts:output";
const FINISHED_EVENT: &str = "scripts:finished";
const RUNNER_SUBDIR: &str = "scripts";

struct RunningScript {
    job: Job,
    killed: bool,
    /// Milisegundos desde la época Unix.
    started_at: u64,
}

// Orden de bloqueo: `running` antes que `store`.
pub struct ScriptsState {
    store: Mutex<ScriptStore>,
    running: Mutex<HashMap<u64, RunningScript>>,
    runs: ScriptRunLog,
    runner: Runner,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn setup(app: &AppHandle) -> Result<(), String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se encontró el directorio de datos: {e}"))?;
    let runner_dir = app
        .path()
        .app_cache_dir()
        .map_err(|e| format!("No se encontró el directorio de caché: {e}"))?
        .join(RUNNER_SUBDIR);
    let runs = ScriptRunLog::new(&dir);
    app.manage(ScriptsState {
        store: Mutex::new(ScriptStore::load(dir)?),
        running: Mutex::new(HashMap::new()),
        runs,
        runner: Runner::install(runner_dir)?,
    });
    Ok(())
}

/// Mata los scripts en curso al salir: sin la app nadie podría detenerlos.
pub fn shutdown(app: &AppHandle) {
    let Some(state) = app.try_state::<ScriptsState>() else {
        return;
    };
    for running in lock(&state.running).values() {
        let _ = running.job.terminate();
    }
}
