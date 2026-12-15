use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::share::{ImportStatus, LocalCopy};

// Deben coincidir con src/scripts/constants.ts
pub const SCRIPT_NAME_MAX_CHARS: usize = 80;
pub const SCRIPT_CONTENT_MAX_CHARS: usize = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScriptLanguage {
    Powershell,
    Python,
}

impl ScriptLanguage {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Powershell => "ps1",
            Self::Python => "py",
        }
    }
}

/// Fechas en milisegundos desde la época Unix.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Script {
    pub id: u64,
    /// Identidad estable entre equipos: permite reconocer actualizaciones al importar.
    pub uuid: Uuid,
    pub name: String,
    pub language: ScriptLanguage,
    /// Código tal como lo escribió el usuario.
    pub content: String,
    /// Aumenta con cada cambio guardado.
    pub revision: u32,
    pub created_at: u64,
    pub updated_at: u64,
    pub last_run_at: Option<u64>,
}

impl Script {
    /// Valida los límites y recorta espacios del nombre; rechaza datos fuera de contrato.
    pub fn normalized(mut self) -> Result<Self, String> {
        self.name = normalize_name(&self.name)?;
        check_content(&self.content)?;
        Ok(self)
    }

    pub fn version(&self) -> ScriptVersion {
        ScriptVersion {
            revision: self.revision,
            name: self.name.clone(),
            content: self.content.clone(),
            saved_at: self.updated_at,
        }
    }
}

pub fn normalize_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("El nombre del script no puede estar vacío".into());
    }
    if name.chars().count() > SCRIPT_NAME_MAX_CHARS {
        return Err(format!(
            "El nombre del script supera {SCRIPT_NAME_MAX_CHARS} caracteres"
        ));
    }
    Ok(name.to_owned())
}

/// Estado guardado de un script antes de un cambio.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptVersion {
    pub revision: u32,
    pub name: String,
    pub content: String,
    pub saved_at: u64,
}

/// Una ejecución terminada; `started_at` en milisegundos desde la época Unix.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptRunRecord {
    pub started_at: u64,
    pub duration_ms: u64,
    /// `None` si Windows no informó código de salida.
    pub exit_code: Option<i32>,
    /// Terminada por el usuario.
    pub killed: bool,
    /// Revisión del script que se ejecutó.
    pub revision: u32,
}

/// Contenido de un código compartido: sin id local ni fechas del autor.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedScript {
    pub uuid: Uuid,
    pub revision: u32,
    pub name: String,
    pub language: ScriptLanguage,
    pub content: String,
}

impl SharedScript {
    pub fn normalized(mut self) -> Result<Self, String> {
        self.name = normalize_name(&self.name)?;
        check_content(&self.content)?;
        Ok(self)
    }

    pub fn matches(&self, script: &Script) -> bool {
        self.name == script.name && self.language == script.language && self.content == script.content
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptImportPreview {
    pub name: String,
    pub language: ScriptLanguage,
    pub revision: u32,
    pub line_count: usize,
    pub status: ImportStatus,
    pub local: Option<LocalCopy>,
}

/// Script en ejecución; `started_at` en milisegundos desde la época Unix.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningInfo {
    pub script_id: u64,
    pub started_at: u64,
}

pub fn check_content(content: &str) -> Result<(), String> {
    if content.chars().count() > SCRIPT_CONTENT_MAX_CHARS {
        return Err(format!(
            "El script supera {SCRIPT_CONTENT_MAX_CHARS} caracteres"
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum OutputStream {
    Stdout,
    Stderr,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputLine {
    pub stream: OutputStream,
    pub text: String,
}

/// Lote de líneas emitido mientras el script se ejecuta.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptOutput {
    pub script_id: u64,
    pub lines: Vec<OutputLine>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptFinished {
    pub script_id: u64,
    /// `None` si Windows no informó código de salida.
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    /// Terminado por el usuario.
    pub killed: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LintSeverity {
    Error,
    Warning,
    Information,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LintDiagnostic {
    pub line: u32,
    pub column: u32,
    pub severity: LintSeverity,
    pub rule: String,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LintReport {
    /// PSScriptAnalyzer está instalado; si no, solo se comprobó la sintaxis.
    pub analyzer_available: bool,
    pub diagnostics: Vec<LintDiagnostic>,
}
