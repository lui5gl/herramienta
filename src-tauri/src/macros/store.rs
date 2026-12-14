use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use super::model::{Macro, MacroStep, PlaybackOptions, SharedMacro};
use crate::share::imported_revision;
use crate::storage::{backup_corrupt, write_json_atomic};

const STORE_FILE_NAME: &str = "macros.json";
const STORE_SCHEMA_VERSION: u64 = 2;
const FIRST_ID: u64 = 1;
const FIRST_REVISION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoreFile {
    version: u64,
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
     * Lee el fichero de macros y migra el formato anterior guardándolo de
     * inmediato (los UUID generados deben ser estables). Si está corrupto o es de
     * una versión desconocida, lo respalda y empieza vacío.
     *
     * [Entrada]: Directorio de datos de la aplicación.
     * [Salida]: Almacén cargado; error si no se puede leer, respaldar o guardar la migración.
     */
    pub fn load(dir: PathBuf) -> Result<Self, String> {
        let mut store = Self {
            path: dir.join(STORE_FILE_NAME),
            next_id: FIRST_ID,
            macros: Vec::new(),
        };
        let bytes = match fs::read(&store.path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(store),
            Err(e) => return Err(format!("No se pudo leer {}: {e}", store.path.display())),
        };
        match parse(&bytes) {
            Ok((next_id, macros, migrated)) => {
                if migrated {
                    store.commit(macros, next_id)?;
                } else {
                    store.macros = macros;
                    store.next_id = next_id;
                }
            }
            Err(reason) => {
                let backup = backup_corrupt(&store.path)?;
                eprintln!(
                    "Macros descartadas ({reason}); copia en {}",
                    backup.display()
                );
            }
        }
        Ok(store)
    }

    pub fn macros(&self) -> &[Macro] {
        &self.macros
    }

    pub fn get(&self, id: u64) -> Option<&Macro> {
        self.macros.iter().find(|m| m.id == id)
    }

    pub fn find_by_uuid(&self, uuid: Uuid) -> Option<&Macro> {
        self.macros.iter().find(|m| m.uuid == uuid)
    }

    /// Crea una macro con nombre y opciones por defecto a partir de una grabación.
    pub fn create(&mut self, steps: Vec<MacroStep>) -> Result<u64, String> {
        let id = self.next_id;
        self.insert(Macro {
            id,
            uuid: Uuid::new_v4(),
            revision: FIRST_REVISION,
            name: format!("Macro {id}"),
            steps,
            playback: PlaybackOptions::default(),
            hotkey: None,
            app_trigger: None,
        })?;
        Ok(id)
    }

    /// Guarda los cambios de la vista conservando la identidad y subiendo la revisión.
    pub fn update(&mut self, item: Macro) -> Result<Macro, String> {
        let current = self
            .get(item.id)
            .ok_or_else(|| format!("La macro {} no existe", item.id))?;
        let updated = Macro {
            uuid: current.uuid,
            revision: current.revision.saturating_add(1),
            ..item
        };
        self.replace(updated)
    }

    /**
     * Importar macro compartida
     *
     * Crea la macro o, si ya existe una con el mismo UUID, sustituye su contenido
     * conservando el atajo y el disparador locales.
     *
     * [Entrada]: Macro compartida ya normalizada.
     * [Salida]: Macro resultante; sin cambios si la copia local es idéntica.
     */
    pub fn import(&mut self, shared: SharedMacro) -> Result<Macro, String> {
        let Some(current) = self.find_by_uuid(shared.uuid).cloned() else {
            let id = self.next_id;
            return self.insert(Macro {
                id,
                uuid: shared.uuid,
                revision: shared.revision,
                name: shared.name,
                steps: shared.steps,
                playback: shared.playback,
                hotkey: None,
                app_trigger: None,
            });
        };
        if shared.matches(&current) {
            return Ok(current);
        }
        self.replace(Macro {
            revision: imported_revision(current.revision, shared.revision),
            name: shared.name,
            steps: shared.steps,
            playback: shared.playback,
            ..current
        })
    }

    fn insert(&mut self, item: Macro) -> Result<Macro, String> {
        let mut macros = self.macros.clone();
        macros.push(item.clone());
        self.commit(macros, item.id + 1)?;
        Ok(item)
    }

    fn replace(&mut self, item: Macro) -> Result<Macro, String> {
        let macros = self
            .macros
            .iter()
            .map(|m| if m.id == item.id { item.clone() } else { m.clone() })
            .collect();
        self.commit(macros, self.next_id)?;
        Ok(item)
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
        write_json_atomic(&self.path, &file)?;
        self.macros = file.macros;
        self.next_id = next_id;
        Ok(())
    }
}

/// Devuelve el siguiente id, las macros y si hubo que migrar el formato.
fn parse(bytes: &[u8]) -> Result<(u64, Vec<Macro>, bool), String> {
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
    let macros = file
        .macros
        .into_iter()
        .map(Macro::normalized)
        .collect::<Result<Vec<_>, _>>()?;
    let max_id = macros.iter().map(|m| m.id).max().unwrap_or(0);
    Ok((file.next_id.max(max_id + 1), macros, migrated))
}

// v1 no guardaba identidad ni revisión.
fn migrate_v1(value: &mut Value) -> Result<(), String> {
    let macros = value
        .get_mut("macros")
        .and_then(Value::as_array_mut)
        .ok_or("falta la lista de macros")?;
    for item in macros {
        let fields = item.as_object_mut().ok_or("macro con formato inválido")?;
        fields.insert("uuid".into(), json!(Uuid::new_v4()));
        fields.insert("revision".into(), json!(FIRST_REVISION));
    }
    value["version"] = json!(STORE_SCHEMA_VERSION);
    Ok(())
}
