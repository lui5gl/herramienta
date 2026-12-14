use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

// Escribe en un temporal y renombra: un corte a mitad no deja el fichero truncado.
pub fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let json = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("No se pudo crear {}: {e}", dir.display()))?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("No se pudo guardar {}: {e}", path.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("No se pudo guardar {}: {e}", path.display()))
}

/// Milisegundos desde la época Unix, el formato de fecha de los almacenes y la vista.
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

/// Renombra un fichero ilegible para conservarlo y poder empezar con un almacén vacío.
pub fn backup_corrupt(path: &Path) -> Result<PathBuf, String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let backup = path.with_extension(format!("corrupt-{stamp}.json"));
    fs::rename(path, &backup)
        .map_err(|e| format!("No se pudo respaldar {}: {e}", path.display()))?;
    Ok(backup)
}
