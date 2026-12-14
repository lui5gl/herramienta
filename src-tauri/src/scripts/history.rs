use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::model::ScriptVersion;
use crate::storage::{backup_corrupt, write_json_atomic};

const HISTORY_DIR_NAME: &str = "script-history";
const HISTORY_SCHEMA_VERSION: u32 = 1;
/// Versiones conservadas por script; las más antiguas se descartan.
const MAX_VERSIONS: usize = 50;

#[derive(Serialize, Deserialize)]
struct HistoryFile {
    version: u32,
    /// De la más reciente a la más antigua.
    versions: Vec<ScriptVersion>,
}

/// Un fichero por script (por UUID): el listado principal no carga el historial.
pub struct ScriptHistory {
    dir: PathBuf,
}

impl ScriptHistory {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            dir: data_dir.join(HISTORY_DIR_NAME),
        }
    }

    pub fn list(&self, uuid: Uuid) -> Result<Vec<ScriptVersion>, String> {
        let path = self.path(uuid);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("No se pudo leer el historial: {e}")),
        };
        match serde_json::from_slice::<HistoryFile>(&bytes) {
            Ok(file) if file.version == HISTORY_SCHEMA_VERSION => Ok(file.versions),
            _ => {
                let backup = backup_corrupt(&path)?;
                eprintln!("Historial ilegible; copia en {}", backup.display());
                Ok(Vec::new())
            }
        }
    }

    pub fn push(&self, uuid: Uuid, version: ScriptVersion) -> Result<(), String> {
        let mut versions = self.list(uuid)?;
        versions.insert(0, version);
        versions.truncate(MAX_VERSIONS);
        write_json_atomic(
            &self.path(uuid),
            &HistoryFile {
                version: HISTORY_SCHEMA_VERSION,
                versions,
            },
        )
    }

    pub fn remove(&self, uuid: Uuid) {
        if let Err(e) = fs::remove_file(self.path(uuid))
            && e.kind() != ErrorKind::NotFound
        {
            eprintln!("No se pudo borrar el historial de {uuid}: {e}");
        }
    }

    fn path(&self, uuid: Uuid) -> PathBuf {
        self.dir.join(format!("{uuid}.json"))
    }
}
