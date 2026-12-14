use tauri::{AppHandle, Manager, State};

use super::model::{ProxyDraft, ProxyProfile, ProxyStatus};
use super::{ProxyState, activate, lock, notify_changed, status, status_of};

#[tauri::command]
pub fn list_proxies(state: State<'_, ProxyState>) -> Vec<ProxyProfile> {
    lock(&state.store).profiles().to_vec()
}

#[tauri::command]
pub fn get_proxy_status(app: AppHandle) -> Result<ProxyStatus, String> {
    status(&app)
}

#[tauri::command]
pub fn create_proxy(app: AppHandle, draft: ProxyDraft) -> Result<ProxyProfile, String> {
    let profile = lock(&app.state::<ProxyState>().store).create(draft)?;
    notify_changed(&app);
    Ok(profile)
}

/// Si el perfil editado es el activo, se vuelve a aplicar para que el sistema use los datos nuevos.
#[tauri::command]
pub fn save_proxy(app: AppHandle, id: u64, draft: ProxyDraft) -> Result<ProxyProfile, String> {
    let state = app.state::<ProxyState>();
    let (profile, was_active) = {
        let mut store = lock(&state.store);
        let was_active = status_of(&store)?.active_id == Some(id);
        (store.update(id, draft)?, was_active)
    };
    if was_active {
        activate(&app, Some(id))?;
    } else {
        notify_changed(&app);
    }
    Ok(profile)
}

#[tauri::command]
pub fn delete_proxy(app: AppHandle, id: u64) -> Result<(), String> {
    let state = app.state::<ProxyState>();
    {
        let mut store = lock(&state.store);
        if status_of(&store)?.active_id == Some(id) {
            return Err("Desactiva el proxy antes de eliminarlo".into());
        }
        store.delete(id)?;
    }
    notify_changed(&app);
    Ok(())
}

/// `None` desactiva el proxy y vuelve a la conexión directa.
#[tauri::command]
pub fn set_active_proxy(app: AppHandle, id: Option<u64>) -> Result<ProxyStatus, String> {
    activate(&app, id)
}
