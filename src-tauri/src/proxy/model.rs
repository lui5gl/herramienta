use serde::{Deserialize, Serialize};

// Espejo de src/proxy/constants.ts
pub const NAME_MAX_CHARS: usize = 80;
pub const HOST_MAX_CHARS: usize = 253;
pub const BYPASS_MAX_ENTRIES: usize = 64;
pub const BYPASS_ENTRY_MAX_CHARS: usize = 253;
/// Token de WinINet que exime las direcciones sin punto (intranet).
pub const BYPASS_LOCAL: &str = "<local>";

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyProfile {
    pub id: u64,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub bypass: Vec<String>,
}

impl ProxyProfile {
    /// Formato `host:puerto` que guarda Windows en `ProxyServer`.
    pub fn server(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

/// Campos editables desde la vista; la identidad la asigna el almacén.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyDraft {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub bypass: Vec<String>,
}

impl ProxyDraft {
    /**
     * Validar borrador
     *
     * Normaliza espacios y rechaza valores que no sean un host o una excepción
     * válidos: el host y las excepciones acaban en el registro y en variables de
     * entorno, donde `;`, `,` o `=` cambiarían su significado.
     *
     * [Entrada]: Borrador recibido de la vista.
     * [Salida]: Borrador normalizado; error descriptivo si incumple el contrato.
     */
    pub fn validated(self) -> Result<Self, String> {
        let name = self.name.trim().to_owned();
        if name.is_empty() || name.chars().count() > NAME_MAX_CHARS {
            return Err(format!("El nombre debe tener entre 1 y {NAME_MAX_CHARS} caracteres"));
        }

        let host = self.host.trim().to_owned();
        if host.is_empty()
            || host.chars().count() > HOST_MAX_CHARS
            || !host.chars().all(is_host_char)
        {
            return Err("El servidor solo admite letras, números, «.» y «-»".into());
        }

        if self.port == 0 {
            return Err("El puerto debe estar entre 1 y 65535".into());
        }

        let mut bypass = Vec::new();
        for entry in self.bypass {
            let entry = entry.trim();
            if entry.is_empty() {
                continue;
            }
            if entry.chars().count() > BYPASS_ENTRY_MAX_CHARS
                || !(entry == BYPASS_LOCAL || entry.chars().all(is_bypass_char))
            {
                return Err(format!("La excepción «{entry}» no es válida"));
            }
            bypass.push(entry.to_owned());
        }
        if bypass.len() > BYPASS_MAX_ENTRIES {
            return Err(format!("Máximo {BYPASS_MAX_ENTRIES} excepciones"));
        }

        Ok(Self {
            name,
            host,
            port: self.port,
            bypass,
        })
    }
}

fn is_host_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '.' || c == '-'
}

fn is_bypass_char(c: char) -> bool {
    is_host_char(c) || c == '*' || c == '_' || c == ':'
}

/// Estado real del sistema: se lee de Windows, no se guarda.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyStatus {
    pub enabled: bool,
    /// Servidor configurado en Windows cuando el proxy está activo.
    pub server: Option<String>,
    /// Perfil cuyo servidor coincide; `None` si el proxy activo es ajeno a la app.
    pub active_id: Option<u64>,
}
