// Público: generate_handler! necesita la ruta real de los comandos, no un re-export.
pub mod commands;
mod model;
mod store;
mod system;

use std::sync::{Mutex, MutexGuard, PoisonError};

use tauri::{AppHandle, Emitter, Manager};

use model::{ProxyProfile, ProxyStatus};
use store::ProxyStore;

// Debe coincidir con src/proxy/api/proxyBridge.ts
const CHANGED_EVENT: &str = "proxy:changed";

// Orden de bloqueo: el almacén también serializa las escrituras en el sistema.
pub struct ProxyState {
    store: Mutex<ProxyStore>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn setup(app: &AppHandle) -> Result<(), String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se encontró el directorio de datos: {e}"))?;
    app.manage(ProxyState {
        store: Mutex::new(ProxyStore::load(dir)?),
    });
    Ok(())
}

fn status_of(store: &ProxyStore) -> Result<ProxyStatus, String> {
    let server = system::enabled_server()?;
    let active_id = server.as_deref().and_then(|s| {
        store
            .profiles()
            .iter()
            .find(|p| p.server().eq_ignore_ascii_case(s))
            .map(|p| p.id)
    });
    Ok(ProxyStatus {
        enabled: server.is_some(),
        server,
        active_id,
    })
}

pub fn status(app: &AppHandle) -> Result<ProxyStatus, String> {
    status_of(&lock(&app.state::<ProxyState>().store))
}

pub fn profiles(app: &AppHandle) -> Vec<ProxyProfile> {
    lock(&app.state::<ProxyState>().store).profiles().to_vec()
}

/// Avisa a la ventana y a la bandeja de que perfiles o estado cambiaron.
fn notify_changed(app: &AppHandle) {
    let _ = app.emit(CHANGED_EVENT, ());
    crate::tray::refresh(app);
}

/**
 * Activar proxy
 *
 * Aplica un perfil, o conexión directa si no se indica, y avisa a las vistas.
 *
 * [Entrada]: Id del perfil a activar o `None` para desactivar el proxy.
 * [Salida]: Estado resultante; error si el perfil no existe o falla la escritura.
 */
pub fn activate(app: &AppHandle, id: Option<u64>) -> Result<ProxyStatus, String> {
    let state = app.state::<ProxyState>();
    let result = {
        let store = lock(&state.store);
        let profile = match id {
            Some(id) => Some(
                store
                    .get(id)
                    .ok_or_else(|| format!("El proxy {id} no existe"))?,
            ),
            None => None,
        };
        system::apply(profile).and_then(|()| status_of(&store))
    };
    notify_changed(app);
    result
}
