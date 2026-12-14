use std::collections::{HashMap, HashSet};
use std::mem;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use super::model::{Hotkey, Macro, MacroStep, SharedMacro};
use super::recorder::{self, Recorder};
use super::store::MacroStore;
use super::{
    ERROR_EVENT, MACROS_WINDOW_LABEL, RECORDED_EVENT, STATUS_EVENT, STOP_SHORTCUT_LABEL, lock,
    player, stop_shortcut,
};
use crate::pen;

const BUSY_MESSAGE: &str = "Ya hay una macro grabando o en reproducción";
/// Margen para que la ventana de macros desaparezca antes de que la reproducción haga clic.
const WINDOW_HIDE_DELAY: Duration = Duration::from_millis(300);

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(
    tag = "state",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum MacroStatus {
    Idle,
    Recording,
    Playing { macro_id: u64 },
}

enum Activity {
    Idle,
    Recording(Recorder),
    Playing {
        macro_id: u64,
        cancel: Arc<AtomicBool>,
        restore_window: bool,
    },
}

/// Quién lanzó la reproducción: determina el retardo inicial y si se oculta la ventana.
pub enum PlayOrigin {
    Window,
    Hotkey,
    App { start_delay: Duration },
}

/**
 * Motor de macros
 *
 * Solo admite una actividad a la vez (grabar o reproducir). Los locks nunca se
 * mantienen al registrar atajos: el plugin espera al hilo principal y podría bloquearse.
 */
pub struct MacroEngine {
    store: Mutex<MacroStore>,
    activity: Mutex<Activity>,
    hotkeys: Mutex<HashMap<u64, Shortcut>>,
}

impl MacroEngine {
    pub fn new(store: MacroStore) -> Self {
        Self {
            store: Mutex::new(store),
            activity: Mutex::new(Activity::Idle),
            hotkeys: Mutex::new(HashMap::new()),
        }
    }

    pub fn status(&self) -> MacroStatus {
        match &*lock(&self.activity) {
            Activity::Idle => MacroStatus::Idle,
            Activity::Recording(_) => MacroStatus::Recording,
            Activity::Playing { macro_id, .. } => MacroStatus::Playing {
                macro_id: *macro_id,
            },
        }
    }

    pub fn macros(&self) -> Vec<Macro> {
        lock(&self.store).macros().to_vec()
    }

    /*
    |---------------------------------------------------------------------------
    | Atajos de teclado
    |---------------------------------------------------------------------------
    */

    /// Registra los atajos guardados al arrancar; los que fallan se registran en el log sin bloquear el resto.
    pub fn register_saved_hotkeys(&self, app: &AppHandle) {
        let saved: Vec<(u64, Hotkey)> = lock(&self.store)
            .macros()
            .iter()
            .filter_map(|m| m.hotkey.clone().map(|h| (m.id, h)))
            .collect();
        for (id, hotkey) in saved {
            let registered = hotkey.to_shortcut().and_then(|shortcut| {
                self.ensure_shortcut_free(&shortcut, id)?;
                app.global_shortcut()
                    .register(shortcut)
                    .map_err(|e| e.to_string())?;
                Ok(shortcut)
            });
            match registered {
                Ok(shortcut) => {
                    lock(&self.hotkeys).insert(id, shortcut);
                }
                Err(e) => eprintln!("No se pudo registrar el atajo de la macro {id}: {e}"),
            }
        }
    }

    pub fn macro_for_shortcut(&self, shortcut: &Shortcut) -> Option<u64> {
        lock(&self.hotkeys)
            .iter()
            .find(|(_, s)| s.id() == shortcut.id())
            .map(|(id, _)| *id)
    }

    fn ensure_shortcut_free(&self, shortcut: &Shortcut, owner: u64) -> Result<(), String> {
        if shortcut.id() == stop_shortcut().id() {
            return Err(format!(
                "{STOP_SHORTCUT_LABEL} está reservado para detener macros"
            ));
        }
        if shortcut.id() == pen::passthrough_shortcut().id() {
            return Err("Ctrl+Alt+D está reservado para Epic Pen".into());
        }
        let taken = lock(&self.hotkeys)
            .iter()
            .any(|(id, s)| *id != owner && s.id() == shortcut.id());
        if taken {
            Err("Otra macro ya usa ese atajo".into())
        } else {
            Ok(())
        }
    }

    /// Cambia el atajo de una macro; si el nuevo falla, intenta restaurar el anterior.
    fn rebind(
        &self,
        app: &AppHandle,
        id: u64,
        from: Option<Shortcut>,
        to: Option<Shortcut>,
    ) -> Result<(), String> {
        if from.map(|s| s.id()) == to.map(|s| s.id()) {
            return Ok(());
        }
        let shortcuts = app.global_shortcut();
        if let Some(old) = from {
            let _ = shortcuts.unregister(old);
            lock(&self.hotkeys).remove(&id);
        }
        let Some(new) = to else {
            return Ok(());
        };
        if let Err(e) = shortcuts.register(new) {
            if let Some(old) = from
                && shortcuts.register(old).is_ok()
            {
                lock(&self.hotkeys).insert(id, old);
            }
            return Err(format!(
                "No se pudo registrar el atajo (¿lo usa otra aplicación?): {e}"
            ));
        }
        lock(&self.hotkeys).insert(id, new);
        Ok(())
    }

    /*
    |---------------------------------------------------------------------------
    | Edición
    |---------------------------------------------------------------------------
    */

    /**
     * Guardar macro
     *
     * Valida la macro, actualiza su atajo global y la persiste. Si la escritura
     * falla, deja el atajo como estaba.
     *
     * [Entrada]: Macro existente con los cambios de la vista.
     * [Salida]: Macro normalizada; error si es inválida, el atajo está ocupado o falla el disco.
     */
    pub fn save(&self, app: &AppHandle, item: Macro) -> Result<Macro, String> {
        let item = item.normalized()?;
        if lock(&self.store).get(item.id).is_none() {
            return Err(format!("La macro {} no existe", item.id));
        }
        let new_shortcut = item.hotkey.as_ref().map(Hotkey::to_shortcut).transpose()?;
        if let Some(shortcut) = &new_shortcut {
            self.ensure_shortcut_free(shortcut, item.id)?;
        }
        let id = item.id;
        let old_shortcut = lock(&self.hotkeys).get(&id).copied();
        self.rebind(app, id, old_shortcut, new_shortcut)?;
        let persisted = lock(&self.store).update(item);
        if persisted.is_err() {
            let _ = self.rebind(app, id, new_shortcut, old_shortcut);
        }
        persisted
    }

    pub fn find_by_uuid(&self, uuid: uuid::Uuid) -> Option<Macro> {
        lock(&self.store).find_by_uuid(uuid).cloned()
    }

    /// Importa sin tocar atajos: una macro nueva llega sin atajo y una existente conserva el suyo.
    pub fn import(&self, shared: SharedMacro) -> Result<Macro, String> {
        if let Some(existing) = self.find_by_uuid(shared.uuid)
            && self.status_is_playing(existing.id)
        {
            return Err("Detén la macro antes de actualizarla".into());
        }
        lock(&self.store).import(shared)
    }

    /// Macro vacía para programarla paso a paso sin grabar.
    pub fn create_empty(&self) -> Result<Macro, String> {
        let mut store = lock(&self.store);
        let id = store.create(Vec::new())?;
        store
            .get(id)
            .cloned()
            .ok_or_else(|| format!("La macro {id} no existe"))
    }

    pub fn delete(&self, app: &AppHandle, id: u64) -> Result<(), String> {
        if self.status_is_playing(id) {
            self.stop(app);
        }
        lock(&self.store).delete(id)?;
        let removed = lock(&self.hotkeys).remove(&id);
        if let Some(shortcut) = removed {
            let _ = app.global_shortcut().unregister(shortcut);
        }
        Ok(())
    }

    /*
    |---------------------------------------------------------------------------
    | Grabación y reproducción
    |---------------------------------------------------------------------------
    */

    pub fn start_recording(&self, app: &AppHandle, record_mouse_moves: bool) -> Result<(), String> {
        {
            let mut activity = lock(&self.activity);
            if !matches!(*activity, Activity::Idle) {
                return Err(BUSY_MESSAGE.into());
            }
            *activity = Activity::Recording(recorder::start(record_mouse_moves)?);
        }
        hide_window(app);
        self.emit_status(app);
        Ok(())
    }

    /**
     * Detener actividad
     *
     * Si se está grabando, cierra la grabación y la guarda como macro nueva.
     * Si se está reproduciendo, solicita la cancelación; el hilo del reproductor
     * suelta las teclas pulsadas y devuelve el motor a reposo.
     *
     * [Entrada]: Handle de la aplicación.
     */
    pub fn stop(&self, app: &AppHandle) {
        let recorder = {
            let mut activity = lock(&self.activity);
            match mem::replace(&mut *activity, Activity::Idle) {
                Activity::Recording(recorder) => recorder,
                other => {
                    if let Activity::Playing { cancel, .. } = &other {
                        cancel.store(true, Ordering::Relaxed);
                    }
                    *activity = other;
                    return;
                }
            }
        };
        let steps = recorder.finish();
        self.emit_status(app);
        self.save_recording(app, steps);
        show_window(app);
    }

    fn save_recording(&self, app: &AppHandle, steps: Vec<MacroStep>) {
        if steps.is_empty() {
            emit_error(app, "La grabación no contiene acciones");
            return;
        }
        let created = lock(&self.store).create(steps);
        match created {
            Ok(id) => {
                let _ = app.emit(RECORDED_EVENT, id);
            }
            Err(e) => emit_error(app, &e),
        }
    }

    /**
     * Reproducir macro
     *
     * Lanza la reproducción en un hilo propio. Desde la ventana, la oculta para que
     * no intercepte los clics y la vuelve a mostrar al terminar.
     *
     * [Entrada]: Identificador de la macro y origen del disparo.
     * [Salida]: Error si no existe, está vacía o ya hay otra actividad en curso.
     */
    pub fn play(&self, app: &AppHandle, id: u64, origin: PlayOrigin) -> Result<(), String> {
        let item = lock(&self.store)
            .get(id)
            .cloned()
            .ok_or_else(|| format!("La macro {id} no existe"))?;
        if item.steps.is_empty() {
            return Err("La macro no tiene pasos".into());
        }
        let (start_delay, restore_window) = match origin {
            PlayOrigin::Window => (WINDOW_HIDE_DELAY, true),
            PlayOrigin::Hotkey => (Duration::ZERO, false),
            PlayOrigin::App { start_delay } => (start_delay, false),
        };
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut activity = lock(&self.activity);
            if !matches!(*activity, Activity::Idle) {
                return Err(BUSY_MESSAGE.into());
            }
            *activity = Activity::Playing {
                macro_id: id,
                cancel: Arc::clone(&cancel),
                restore_window,
            };
        }
        if restore_window {
            hide_window(app);
        }
        self.emit_status(app);
        let app = app.clone();
        thread::spawn(move || {
            let result = player::run(&item, start_delay, &cancel);
            app.state::<MacroEngine>()
                .finish_playback(&app, &cancel, result);
        });
        Ok(())
    }

    // Solo la reproducción dueña de `cancel` puede devolver el motor a reposo.
    fn finish_playback(
        &self,
        app: &AppHandle,
        cancel: &Arc<AtomicBool>,
        result: Result<(), String>,
    ) {
        let restore_window = {
            let mut activity = lock(&self.activity);
            match &*activity {
                Activity::Playing {
                    cancel: current,
                    restore_window,
                    ..
                } if Arc::ptr_eq(current, cancel) => {
                    let restore = *restore_window;
                    *activity = Activity::Idle;
                    restore
                }
                _ => return,
            }
        };
        if let Err(e) = result {
            emit_error(app, &e);
        }
        self.emit_status(app);
        if restore_window {
            show_window(app);
        }
    }

    /*
    |---------------------------------------------------------------------------
    | Disparadores
    |---------------------------------------------------------------------------
    */

    /// Atajo de una macro: la inicia, o la detiene si es la que se está reproduciendo.
    pub fn toggle_from_hotkey(&self, app: &AppHandle, id: u64) {
        let current = match &*lock(&self.activity) {
            Activity::Idle => None,
            Activity::Recording(_) => return,
            Activity::Playing { macro_id, .. } => Some(*macro_id),
        };
        match current {
            Some(playing) if playing == id => self.stop(app),
            Some(_) => {}
            None => {
                if let Err(e) = self.play(app, id, PlayOrigin::Hotkey) {
                    emit_error(app, &e);
                }
            }
        }
    }

    /// Inicia la primera macro asociada a alguno de los ejecutables recién abiertos.
    pub fn on_apps_launched(&self, app: &AppHandle, launched: &HashSet<&String>) {
        if !matches!(*lock(&self.activity), Activity::Idle) {
            return;
        }
        let candidate = lock(&self.store).macros().iter().find_map(|m| {
            let trigger = m.app_trigger.as_ref()?;
            launched.contains(&trigger.exe_name).then(|| {
                (
                    m.id,
                    Duration::from_millis(u64::from(trigger.start_delay_ms)),
                )
            })
        });
        if let Some((id, start_delay)) = candidate
            && let Err(e) = self.play(app, id, PlayOrigin::App { start_delay })
        {
            emit_error(app, &e);
        }
    }

    fn status_is_playing(&self, id: u64) -> bool {
        matches!(*lock(&self.activity), Activity::Playing { macro_id, .. } if macro_id == id)
    }

    fn emit_status(&self, app: &AppHandle) {
        let _ = app.emit(STATUS_EVENT, self.status());
    }
}

fn hide_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MACROS_WINDOW_LABEL) {
        let _ = window.hide();
    }
}

fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MACROS_WINDOW_LABEL) {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn emit_error(app: &AppHandle, message: &str) {
    let _ = app.emit(ERROR_EVENT, message);
}
