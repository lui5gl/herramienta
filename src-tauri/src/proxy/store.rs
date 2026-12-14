use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::model::{ProxyDraft, ProxyProfile};
use crate::storage::{backup_corrupt, write_json_atomic};

const STORE_FILE_NAME: &str = "proxies.json";
const STORE_SCHEMA_VERSION: u64 = 1;
const FIRST_ID: u64 = 1;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoreFile {
    version: u64,
    next_id: u64,
    profiles: Vec<ProxyProfile>,
}

/// Perfiles de proxy persistidos en un JSON del directorio de datos. Cada cambio se escribe antes de aplicarse en memoria.
pub struct ProxyStore {
    path: PathBuf,
    next_id: u64,
    profiles: Vec<ProxyProfile>,
}

impl ProxyStore {
    /**
     * Cargar almacén
     *
     * Lee el fichero de perfiles. Si está corrupto o es de una versión
     * desconocida, lo respalda y empieza vacío.
     *
     * [Entrada]: Directorio de datos de la aplicación.
     * [Salida]: Almacén cargado; error si no se puede leer o respaldar el fichero.
     */
    pub fn load(dir: PathBuf) -> Result<Self, String> {
        let mut store = Self {
            path: dir.join(STORE_FILE_NAME),
            next_id: FIRST_ID,
            profiles: Vec::new(),
        };
        let bytes = match fs::read(&store.path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(store),
            Err(e) => return Err(format!("No se pudo leer {}: {e}", store.path.display())),
        };
        match parse(&bytes) {
            Ok(file) => {
                store.profiles = file.profiles;
                store.next_id = file.next_id;
            }
            Err(reason) => {
                let backup = backup_corrupt(&store.path)?;
                eprintln!(
                    "Proxies descartados ({reason}); copia en {}",
                    backup.display()
                );
            }
        }
        Ok(store)
    }

    pub fn profiles(&self) -> &[ProxyProfile] {
        &self.profiles
    }

    pub fn get(&self, id: u64) -> Option<&ProxyProfile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    pub fn create(&mut self, draft: ProxyDraft) -> Result<ProxyProfile, String> {
        let draft = draft.validated()?;
        let profile = ProxyProfile {
            id: self.next_id,
            name: draft.name,
            host: draft.host,
            port: draft.port,
            bypass: draft.bypass,
        };
        let mut profiles = self.profiles.clone();
        profiles.push(profile.clone());
        self.commit(profiles, profile.id + 1)?;
        Ok(profile)
    }

    pub fn update(&mut self, id: u64, draft: ProxyDraft) -> Result<ProxyProfile, String> {
        let draft = draft.validated()?;
        if self.get(id).is_none() {
            return Err(format!("El proxy {id} no existe"));
        }
        let updated = ProxyProfile {
            id,
            name: draft.name,
            host: draft.host,
            port: draft.port,
            bypass: draft.bypass,
        };
        let profiles = self
            .profiles
            .iter()
            .map(|p| if p.id == id { updated.clone() } else { p.clone() })
            .collect();
        self.commit(profiles, self.next_id)?;
        Ok(updated)
    }

    pub fn delete(&mut self, id: u64) -> Result<(), String> {
        let profiles: Vec<ProxyProfile> =
            self.profiles.iter().filter(|p| p.id != id).cloned().collect();
        if profiles.len() == self.profiles.len() {
            return Err(format!("El proxy {id} no existe"));
        }
        self.commit(profiles, self.next_id)
    }

    fn commit(&mut self, profiles: Vec<ProxyProfile>, next_id: u64) -> Result<(), String> {
        let file = StoreFile {
            version: STORE_SCHEMA_VERSION,
            next_id,
            profiles,
        };
        write_json_atomic(&self.path, &file)?;
        self.profiles = file.profiles;
        self.next_id = next_id;
        Ok(())
    }
}

fn parse(bytes: &[u8]) -> Result<StoreFile, String> {
    let file: StoreFile = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if file.version != STORE_SCHEMA_VERSION {
        return Err(format!("versión {} no soportada", file.version));
    }
    Ok(file)
}
