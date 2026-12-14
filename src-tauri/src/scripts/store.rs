use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use super::history::ScriptHistory;
use super::model::{
    Script, ScriptLanguage, ScriptVersion, SharedScript, check_content, normalize_name,
};
use crate::share::imported_revision;
use crate::storage::{backup_corrupt, now_ms, write_json_atomic};

const STORE_FILE_NAME: &str = "scripts.json";
const STORE_SCHEMA_VERSION: u64 = 2;
const FIRST_ID: u64 = 1;
const FIRST_REVISION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoreFile {
    version: u64,
    next_id: u64,
    scripts: Vec<Script>,
}

/// Scripts persistidos en un JSON del directorio de datos. Cada cambio se escribe antes de aplicarse en memoria.
pub struct ScriptStore {
    path: PathBuf,
    history: ScriptHistory,
    next_id: u64,
    scripts: Vec<Script>,
}

impl ScriptStore {
    /**
     * Cargar almacén
     *
     * Lee el fichero de scripts y migra el formato anterior guardándolo de
     * inmediato (los UUID generados deben ser estables). Si está corrupto o es de
     * una versión desconocida, lo respalda y empieza vacío.
     *
     * [Entrada]: Directorio de datos de la aplicación.
     * [Salida]: Almacén cargado; error si no se puede leer, respaldar o guardar la migración.
     */
    pub fn load(dir: PathBuf) -> Result<Self, String> {
        let mut store = Self {
            path: dir.join(STORE_FILE_NAME),
            history: ScriptHistory::new(&dir),
            next_id: FIRST_ID,
            scripts: Vec::new(),
        };
        let bytes = match fs::read(&store.path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(store),
            Err(e) => return Err(format!("No se pudo leer {}: {e}", store.path.display())),
        };
        match parse(&bytes) {
            Ok((next_id, scripts, migrated)) => {
                if migrated {
                    store.commit(scripts, next_id)?;
                } else {
                    store.scripts = scripts;
                    store.next_id = next_id;
                }
            }
            Err(reason) => {
                let backup = backup_corrupt(&store.path)?;
                eprintln!(
                    "Scripts descartados ({reason}); copia en {}",
                    backup.display()
                );
            }
        }
        Ok(store)
    }

    pub fn scripts(&self) -> &[Script] {
        &self.scripts
    }

    pub fn get(&self, id: u64) -> Option<&Script> {
        self.scripts.iter().find(|s| s.id == id)
    }

    pub fn find_by_uuid(&self, uuid: Uuid) -> Option<&Script> {
        self.scripts.iter().find(|s| s.uuid == uuid)
    }

    pub fn create(&mut self, language: ScriptLanguage) -> Result<Script, String> {
        let id = self.next_id;
        let now = now_ms();
        self.insert(Script {
            id,
            uuid: Uuid::new_v4(),
            name: format!("Script {id}"),
            language,
            content: String::new(),
            revision: FIRST_REVISION,
            created_at: now,
            updated_at: now,
            last_run_at: None,
        })
    }

    /**
     * Guardar cambios
     *
     * Si el nombre o el código cambian, archiva la versión anterior en el
     * historial y sube la revisión. Sin cambios no escribe nada.
     *
     * [Entrada]: Id, nombre y código editados.
     * [Salida]: Script guardado; error si no existe, es inválido o falla el disco.
     */
    pub fn update(&mut self, id: u64, name: &str, content: String) -> Result<Script, String> {
        let name = normalize_name(name)?;
        check_content(&content)?;
        let current = self.require(id)?.clone();
        if current.name == name && current.content == content {
            return Ok(current);
        }
        self.history.push(current.uuid, current.version())?;
        self.replace(Script {
            name,
            content,
            revision: current.revision.saturating_add(1),
            updated_at: now_ms(),
            ..current
        })
    }

    pub fn mark_run(&mut self, id: u64, at: u64) -> Result<Script, String> {
        let current = self.require(id)?.clone();
        self.replace(Script {
            last_run_at: Some(at),
            ..current
        })
    }

    pub fn delete(&mut self, id: u64) -> Result<(), String> {
        let uuid = self.require(id)?.uuid;
        let scripts: Vec<Script> = self.scripts.iter().filter(|s| s.id != id).cloned().collect();
        self.commit(scripts, self.next_id)?;
        self.history.remove(uuid);
        Ok(())
    }

    pub fn history(&self, id: u64) -> Result<Vec<ScriptVersion>, String> {
        self.history.list(self.require(id)?.uuid)
    }

    /**
     * Importar script compartido
     *
     * Crea el script o, si ya existe uno con el mismo UUID, lo sobrescribe
     * archivando antes la copia local en el historial.
     *
     * [Entrada]: Script compartido ya normalizado.
     * [Salida]: Script resultante; sin cambios si la copia local es idéntica.
     */
    pub fn import(&mut self, shared: SharedScript) -> Result<Script, String> {
        let now = now_ms();
        let Some(current) = self.find_by_uuid(shared.uuid).cloned() else {
            let id = self.next_id;
            return self.insert(Script {
                id,
                uuid: shared.uuid,
                name: shared.name,
                language: shared.language,
                content: shared.content,
                revision: shared.revision,
                created_at: now,
                updated_at: now,
                last_run_at: None,
            });
        };
        if shared.matches(&current) {
            return Ok(current);
        }
        self.history.push(current.uuid, current.version())?;
        self.replace(Script {
            name: shared.name,
            language: shared.language,
            content: shared.content,
            revision: imported_revision(current.revision, shared.revision),
            updated_at: now,
            ..current
        })
    }

    fn require(&self, id: u64) -> Result<&Script, String> {
        self.get(id).ok_or_else(|| format!("El script {id} no existe"))
    }

    fn insert(&mut self, script: Script) -> Result<Script, String> {
        let mut scripts = self.scripts.clone();
        scripts.push(script.clone());
        self.commit(scripts, script.id + 1)?;
        Ok(script)
    }

    fn replace(&mut self, script: Script) -> Result<Script, String> {
        let scripts = self
            .scripts
            .iter()
            .map(|s| if s.id == script.id { script.clone() } else { s.clone() })
            .collect();
        self.commit(scripts, self.next_id)?;
        Ok(script)
    }

    fn commit(&mut self, scripts: Vec<Script>, next_id: u64) -> Result<(), String> {
        let file = StoreFile {
            version: STORE_SCHEMA_VERSION,
            next_id,
            scripts,
        };
        write_json_atomic(&self.path, &file)?;
        self.scripts = file.scripts;
        self.next_id = next_id;
        Ok(())
    }
}

/// Devuelve el siguiente id, los scripts y si hubo que migrar el formato.
fn parse(bytes: &[u8]) -> Result<(u64, Vec<Script>, bool), String> {
    let mut value: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let migrated = match value.get("version").and_then(Value::as_u64) {
        Some(1) => {
            migrate_v1(&mut value)?;
            true
        }
        Some(STORE_SCHEMA_VERSION) => false,
        other => return Err(format!("versión {other:?} no soportada")),
    };
    let file: StoreFile = serde_json::from_value(value).map_err(|e| e.to_string())?;
    let scripts = file
        .scripts
        .into_iter()
        .map(Script::normalized)
        .collect::<Result<Vec<_>, _>>()?;
    let max_id = scripts.iter().map(|s| s.id).max().unwrap_or(0);
    Ok((file.next_id.max(max_id + 1), scripts, migrated))
}

// v1 solo tenía PowerShell y no guardaba identidad, revisión ni fechas.
fn migrate_v1(value: &mut Value) -> Result<(), String> {
    let now = now_ms();
    let scripts = value
        .get_mut("scripts")
        .and_then(Value::as_array_mut)
        .ok_or("falta la lista de scripts")?;
    for script in scripts {
        let fields = script.as_object_mut().ok_or("script con formato inválido")?;
        fields.insert("uuid".into(), json!(Uuid::new_v4()));
        fields.insert("language".into(), json!(ScriptLanguage::Powershell));
        fields.insert("revision".into(), json!(FIRST_REVISION));
        fields.insert("createdAt".into(), json!(now));
        fields.insert("updatedAt".into(), json!(now));
        fields.insert("lastRunAt".into(), Value::Null);
    }
    value["version"] = json!(STORE_SCHEMA_VERSION);
    Ok(())
}
