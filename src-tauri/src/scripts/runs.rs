use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::model::ScriptRunRecord;
use crate::storage::{backup_corrupt, write_json_atomic};

const RUNS_DIR_NAME: &str = "script-runs";
const RUNS_SCHEMA_VERSION: u32 = 1;
/// Ejecuciones conservadas por script; las más antiguas se descartan.
const MAX_RUNS: usize = 100;

#[derive(Serialize, Deserialize)]
struct RunsFile {
    version: u32,
    /// De la más reciente a la más antigua.
    runs: Vec<ScriptRunRecord>,
}

/// Bitácora de ejecuciones: un fichero por script (por UUID), aparte del listado principal.
pub struct ScriptRunLog {
    dir: PathBuf,
}

impl ScriptRunLog {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            dir: data_dir.join(RUNS_DIR_NAME),
        }
    }

    pub fn list(&self, uuid: Uuid) -> Result<Vec<ScriptRunRecord>, String> {
        let path = self.path(uuid);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("No se pudo leer la bitácora: {e}")),
        };
        match serde_json::from_slice::<RunsFile>(&bytes) {
            Ok(file) if file.version == RUNS_SCHEMA_VERSION => Ok(file.runs),
            _ => {
                let backup = backup_corrupt(&path)?;
                eprintln!("Bitácora ilegible; copia en {}", backup.display());
                Ok(Vec::new())
            }
        }
    }

    pub fn push(&self, uuid: Uuid, record: ScriptRunRecord) -> Result<(), String> {
        let mut runs = self.list(uuid)?;
        runs.insert(0, record);
        runs.truncate(MAX_RUNS);
        write_json_atomic(
            &self.path(uuid),
            &RunsFile {
                version: RUNS_SCHEMA_VERSION,
                runs,
            },
        )
    }

    pub fn remove(&self, uuid: Uuid) {
        if let Err(e) = fs::remove_file(self.path(uuid))
            && e.kind() != ErrorKind::NotFound
        {
            eprintln!("No se pudo borrar la bitácora de {uuid}: {e}");
        }
    }

    fn path(&self, uuid: Uuid) -> PathBuf {
        self.dir.join(format!("{uuid}.json"))
    }
}
