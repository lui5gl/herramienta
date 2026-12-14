use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::model::{Macro, MacroStep, PlaybackOptions};

const STORE_FILE_NAME: &str = "macros.json";
const STORE_SCHEMA_VERSION: u32 = 1;
const FIRST_ID: u64 = 1;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoreFile {
    version: u32,
    next_id: u64,
    macros: Vec<Macro>,
}

/// Macros persistidas en un JSON del directorio de datos de la app. Cada cambio se escribe antes de aplicarse en memoria.
pub struct MacroStore {
    path: PathBuf,
    next_id: u64,
    macros: Vec<Macro>,
}

impl MacroStore {
    /**
     * Cargar almacén
     *
     * Lee el fichero de macros. Si está corrupto o tiene otra versión, lo renombra
     * como copia de seguridad y empieza vacío para no sobrescribir datos del usuario.
     *
     * [Entrada]: Directorio de datos de la aplicación.
     * [Salida]: Almacén cargado; error solo si el fichero existe y no se puede leer ni respaldar.
     */
    pub fn load(dir: PathBuf) -> Result<Self, String> {
        let path = dir.join(STORE_FILE_NAME);
        let empty = |path| Self {
            path,
            next_id: FIRST_ID,
            macros: Vec::new(),
        };
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(empty(path)),
            Err(e) => return Err(format!("No se pudo leer {}: {e}", path.display())),
        };
        match parse(&bytes) {
            Ok((next_id, macros)) => Ok(Self {
                path,
                next_id,
                macros,
            }),
            Err(reason) => {
                let backup = backup_corrupt(&path)?;
                eprintln!(
                    "Macros descartadas ({reason}); copia en {}",
                    backup.display()
                );
                Ok(empty(path))
            }
        }
    }

    pub fn macros(&self) -> &[Macro] {
        &self.macros
    }

    pub fn get(&self, id: u64) -> Option<&Macro> {
        self.macros.iter().find(|m| m.id == id)
    }

    /// Crea una macro con nombre y opciones por defecto a partir de una grabación.
    pub fn create(&mut self, steps: Vec<MacroStep>) -> Result<u64, String> {
        let id = self.next_id;
        let mut macros = self.macros.clone();
        macros.push(Macro {
            id,
            name: format!("Macro {id}"),
            steps,
            playback: PlaybackOptions::default(),
            hotkey: None,
            app_trigger: None,
        });
        self.commit(macros, id + 1)?;
        Ok(id)
    }

    pub fn update(&mut self, item: Macro) -> Result<(), String> {
        let mut macros = self.macros.clone();
        let slot = macros
            .iter_mut()
            .find(|m| m.id == item.id)
            .ok_or_else(|| format!("La macro {} no existe", item.id))?;
        *slot = item;
        self.commit(macros, self.next_id)
    }

    pub fn delete(&mut self, id: u64) -> Result<(), String> {
        let macros: Vec<Macro> = self.macros.iter().filter(|m| m.id != id).cloned().collect();
        if macros.len() == self.macros.len() {
            return Err(format!("La macro {id} no existe"));
        }
        self.commit(macros, self.next_id)
    }

    fn commit(&mut self, macros: Vec<Macro>, next_id: u64) -> Result<(), String> {
        let file = StoreFile {
            version: STORE_SCHEMA_VERSION,
            next_id,
            macros,
        };
        write_atomic(&self.path, &file)?;
        self.macros = file.macros;
        self.next_id = next_id;
        Ok(())
    }
}

fn parse(bytes: &[u8]) -> Result<(u64, Vec<Macro>), String> {
    let file: StoreFile = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if file.version != STORE_SCHEMA_VERSION {
        return Err(format!("versión {} no soportada", file.version));
    }
    let macros = file
        .macros
        .into_iter()
        .map(Macro::normalized)
        .collect::<Result<Vec<_>, _>>()?;
    let max_id = macros.iter().map(|m| m.id).max().unwrap_or(0);
    Ok((file.next_id.max(max_id + 1), macros))
}

// Escribe en un temporal y renombra: un corte a mitad no deja el fichero truncado.
fn write_atomic(path: &Path, file: &StoreFile) -> Result<(), String> {
    let json = serde_json::to_vec_pretty(file).map_err(|e| e.to_string())?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("No se pudo crear {}: {e}", dir.display()))?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("No se pudieron guardar las macros: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("No se pudieron guardar las macros: {e}"))
}

fn backup_corrupt(path: &Path) -> Result<PathBuf, String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let backup = path.with_extension(format!("corrupt-{stamp}.json"));
    fs::rename(path, &backup)
        .map_err(|e| format!("No se pudo respaldar {}: {e}", path.display()))?;
    Ok(backup)
}
