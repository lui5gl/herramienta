use std::io::{Read, Write};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use flate2::Compression;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Versión del formato en el propio código: permite cambiarlo sin romper los ya compartidos.
const CODE_PREFIX: &str = "HERR1-";
/// Tope al descomprimir: un código manipulado no puede agotar la memoria.
const MAX_DECODED_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShareKind {
    Script,
    Macro,
}

impl ShareKind {
    fn label(self) -> &'static str {
        match self {
            Self::Script => "un script",
            Self::Macro => "una macro",
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Envelope<T> {
    kind: ShareKind,
    payload: T,
}

/// Qué pasará al importar un código respecto a la copia local con el mismo UUID.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ImportStatus {
    /// No hay copia local.
    New,
    /// El código trae una revisión posterior.
    Update,
    /// La copia local es idéntica.
    Same,
    /// La copia local es más reciente o tiene cambios propios.
    Diverged,
}

impl ImportStatus {
    /// `identical` indica si el contenido de la copia local coincide con el del código.
    pub fn compare(local: Option<LocalCopy>, identical: bool, remote_revision: u32) -> Self {
        match local {
            None => Self::New,
            Some(_) if identical => Self::Same,
            Some(copy) if remote_revision > copy.revision => Self::Update,
            Some(_) => Self::Diverged,
        }
    }
}

/// Revisión tras importar sobre una copia local: nunca retrocede.
pub fn imported_revision(local_revision: u32, remote_revision: u32) -> u32 {
    remote_revision.max(local_revision.saturating_add(1))
}

/// Copia local que coincide con el UUID del código.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalCopy {
    pub id: u64,
    pub revision: u32,
}

/**
 * Generar código para compartir
 *
 * Serializa el elemento, lo comprime y lo codifica en una sola línea sin
 * caracteres conflictivos para chats o correos.
 *
 * [Entrada]: Tipo de elemento y datos a compartir.
 * [Salida]: Código con prefijo de versión; error si no se puede serializar.
 */
pub fn encode<T: Serialize>(kind: ShareKind, payload: &T) -> Result<String, String> {
    let json = serde_json::to_vec(&Envelope { kind, payload }).map_err(|e| e.to_string())?;
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&json).map_err(|e| e.to_string())?;
    let compressed = encoder.finish().map_err(|e| e.to_string())?;
    Ok(format!("{CODE_PREFIX}{}", URL_SAFE_NO_PAD.encode(compressed)))
}

/**
 * Leer código compartido
 *
 * Decodifica y descomprime con límite de tamaño, y comprueba que sea del tipo
 * esperado. No valida el contenido: lo hace el modelo de cada módulo.
 *
 * [Entrada]: Código pegado por el usuario y tipo esperado.
 * [Salida]: Datos deserializados; error legible si el código no es válido.
 */
pub fn decode<T: DeserializeOwned>(code: &str, expected: ShareKind) -> Result<T, String> {
    const INVALID: &str = "El código no es válido o está incompleto";
    let body = code
        .trim()
        .strip_prefix(CODE_PREFIX)
        .ok_or("El código no es de Taller o es de una versión no soportada")?;
    let compressed = URL_SAFE_NO_PAD.decode(body).map_err(|_| INVALID)?;
    let mut json = Vec::new();
    DeflateDecoder::new(compressed.as_slice())
        .take(MAX_DECODED_BYTES + 1)
        .read_to_end(&mut json)
        .map_err(|_| INVALID)?;
    if json.len() as u64 > MAX_DECODED_BYTES {
        return Err("El código es demasiado grande".into());
    }
    let envelope: Envelope<serde_json::Value> =
        serde_json::from_slice(&json).map_err(|_| INVALID)?;
    if envelope.kind != expected {
        return Err(format!(
            "Este código contiene {}; impórtalo desde su ventana",
            envelope.kind.label()
        ));
    }
    serde_json::from_value(envelope.payload).map_err(|e| format!("{INVALID}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Sample {
        name: String,
        revision: u32,
    }

    fn sample() -> Sample {
        Sample {
            name: "Año ñú".into(),
            revision: 3,
        }
    }

    #[test]
    fn round_trip_keeps_payload() {
        let code = encode(ShareKind::Script, &sample()).unwrap();
        assert!(code.starts_with(CODE_PREFIX));
        assert!(!code.contains(char::is_whitespace));
        assert_eq!(decode::<Sample>(&format!("  {code}\n"), ShareKind::Script).unwrap(), sample());
    }

    #[test]
    fn rejects_other_kind() {
        let code = encode(ShareKind::Macro, &sample()).unwrap();
        let error = decode::<Sample>(&code, ShareKind::Script).unwrap_err();
        assert!(error.contains("una macro"));
    }

    #[test]
    fn rejects_garbage() {
        assert!(decode::<Sample>("hola", ShareKind::Script).is_err());
        assert!(decode::<Sample>("HERR1-@@@", ShareKind::Script).is_err());
        assert!(decode::<Sample>("HERR1-AAAA", ShareKind::Script).is_err());
    }

    #[test]
    fn status_and_revision() {
        let local = Some(LocalCopy { id: 1, revision: 4 });
        assert!(matches!(ImportStatus::compare(None, false, 1), ImportStatus::New));
        assert!(matches!(ImportStatus::compare(local, true, 2), ImportStatus::Same));
        assert!(matches!(ImportStatus::compare(local, false, 5), ImportStatus::Update));
        assert!(matches!(ImportStatus::compare(local, false, 4), ImportStatus::Diverged));
        assert_eq!(imported_revision(4, 7), 7);
        assert_eq!(imported_revision(4, 2), 5);
    }
}
