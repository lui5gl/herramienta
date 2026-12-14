use serde::{Deserialize, Serialize};
use tauri_plugin_global_shortcut::Shortcut;
use uuid::Uuid;

use crate::share::{ImportStatus, LocalCopy};

// Deben coincidir con src/macros/constants.ts
pub const MACRO_NAME_MAX_CHARS: usize = 80;
pub const MAX_STEPS: usize = 200_000;
pub const MAX_WAIT_MS: u32 = 3_600_000;
pub const SPEED_MIN: f64 = 0.1;
pub const SPEED_MAX: f64 = 10.0;
pub const REPEAT_MAX: u32 = 100_000;
pub const START_DELAY_MAX_MS: u32 = 600_000;
pub const TEXT_MAX_CHARS: usize = 10_000;
pub const KEY_COMBO_MAX_KEYS: usize = 5;
pub const CLICK_COUNT_MAX: u8 = 3;
const EXE_NAME_MAX_CHARS: usize = 260;
const EXE_SUFFIX: &str = ".exe";
const FUNCTION_KEYS: std::ops::RangeInclusive<u8> = 1..=24;

/// Tecla física tal como la reporta el hook: el código de escaneo permite reproducirla en juegos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyStroke {
    pub vk: u16,
    pub scan: u16,
    pub extended: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    X1,
    X2,
}

/// Coordenadas en píxeles físicos del escritorio virtual (todos los monitores).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum MacroStep {
    Wait {
        ms: u32,
    },
    KeyDown {
        key: KeyStroke,
    },
    KeyUp {
        key: KeyStroke,
    },
    MouseMove {
        x: i32,
        y: i32,
    },
    MouseDown {
        button: MouseButton,
        x: i32,
        y: i32,
    },
    MouseUp {
        button: MouseButton,
        x: i32,
        y: i32,
    },
    Wheel {
        delta: i16,
        horizontal: bool,
        x: i32,
        y: i32,
    },
    // Pasos de alto nivel para macros programadas a mano.
    /// Escribe el texto como caracteres Unicode, independiente de la distribución de teclado.
    Text {
        text: String,
    },
    /// Pulsa las teclas en orden y las suelta en orden inverso (p. ej. Ctrl+Shift+S).
    KeyCombo {
        keys: Vec<KeyStroke>,
    },
    Click {
        button: MouseButton,
        x: i32,
        y: i32,
        count: u8,
    },
}

impl MacroStep {
    fn validate(&self) -> Result<(), String> {
        match self {
            Self::Wait { ms } if *ms > MAX_WAIT_MS => {
                Err(format!("Una espera supera el máximo de {MAX_WAIT_MS} ms"))
            }
            Self::Text { text } if text.is_empty() || text.chars().count() > TEXT_MAX_CHARS => Err(
                format!("Cada texto debe tener entre 1 y {TEXT_MAX_CHARS} caracteres"),
            ),
            Self::KeyCombo { keys } if keys.is_empty() || keys.len() > KEY_COMBO_MAX_KEYS => Err(
                format!("Cada combinación debe tener entre 1 y {KEY_COMBO_MAX_KEYS} teclas"),
            ),
            Self::KeyCombo { keys } if keys.iter().any(|k| k.vk == 0 && k.scan == 0) => {
                Err("Una combinación contiene una tecla sin código".into())
            }
            Self::Click { count, .. } if !(1..=CLICK_COUNT_MAX).contains(count) => Err(format!(
                "El número de clics debe estar entre 1 y {CLICK_COUNT_MAX}"
            )),
            _ => Ok(()),
        }
    }
}

/// `code` sigue KeyboardEvent.code (KeyA, Digit1, F5…), el mismo formato que acepta global-hotkey.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
    pub code: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppTrigger {
    /// Nombre del ejecutable en minúsculas, sin ruta (p. ej. "notepad.exe").
    pub exe_name: String,
    pub start_delay_ms: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackOptions {
    pub speed: f64,
    /// 0 repite hasta que se detenga manualmente.
    pub repeat_count: u32,
}

impl Default for PlaybackOptions {
    fn default() -> Self {
        Self {
            speed: 1.0,
            repeat_count: 1,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Macro {
    pub id: u64,
    /// Identidad estable entre equipos: permite reconocer actualizaciones al importar.
    pub uuid: Uuid,
    /// Aumenta con cada cambio guardado.
    pub revision: u32,
    pub name: String,
    pub steps: Vec<MacroStep>,
    pub playback: PlaybackOptions,
    pub hotkey: Option<Hotkey>,
    pub app_trigger: Option<AppTrigger>,
}

impl Macro {
    /**
     * Normalizar macro
     *
     * Recorta el nombre, pasa el ejecutable a minúsculas y valida todos los límites del contrato.
     *
     * [Entrada]: Macro recibida de la vista o leída del disco.
     * [Salida]: Macro normalizada; error descriptivo con el primer campo inválido.
     */
    pub fn normalized(mut self) -> Result<Self, String> {
        self.name = self.name.trim().to_string();
        let name_len = self.name.chars().count();
        if name_len == 0 || name_len > MACRO_NAME_MAX_CHARS {
            return Err(format!(
                "El nombre debe tener entre 1 y {MACRO_NAME_MAX_CHARS} caracteres"
            ));
        }
        if self.steps.len() > MAX_STEPS {
            return Err(format!("La macro supera el máximo de {MAX_STEPS} pasos"));
        }
        for (index, step) in self.steps.iter().enumerate() {
            step.validate()
                .map_err(|e| format!("Paso {}: {e}", index + 1))?;
        }
        let speed = self.playback.speed;
        if !speed.is_finite() || !(SPEED_MIN..=SPEED_MAX).contains(&speed) {
            return Err(format!(
                "La velocidad debe estar entre {SPEED_MIN} y {SPEED_MAX}"
            ));
        }
        if self.playback.repeat_count > REPEAT_MAX {
            return Err(format!("Las repeticiones no pueden superar {REPEAT_MAX}"));
        }
        if let Some(hotkey) = &self.hotkey {
            hotkey.to_shortcut()?;
        }
        if let Some(trigger) = &mut self.app_trigger {
            trigger.exe_name = trigger.exe_name.trim().to_lowercase();
            validate_exe_name(&trigger.exe_name)?;
            if trigger.start_delay_ms > START_DELAY_MAX_MS {
                return Err(format!(
                    "El retardo inicial no puede superar {START_DELAY_MAX_MS} ms"
                ));
            }
        }
        Ok(self)
    }
}

/// Contenido de un código compartido: sin id local ni disparadores, que son personales.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedMacro {
    pub uuid: Uuid,
    pub revision: u32,
    pub name: String,
    pub steps: Vec<MacroStep>,
    pub playback: PlaybackOptions,
}

impl SharedMacro {
    pub fn from_macro(item: &Macro) -> Self {
        Self {
            uuid: item.uuid,
            revision: item.revision,
            name: item.name.clone(),
            steps: item.steps.clone(),
            playback: item.playback.clone(),
        }
    }

    /// Aplica las mismas validaciones que a una macro local.
    pub fn normalized(self) -> Result<Self, String> {
        let item = Macro {
            id: 0,
            uuid: self.uuid,
            revision: self.revision,
            name: self.name,
            steps: self.steps,
            playback: self.playback,
            hotkey: None,
            app_trigger: None,
        }
        .normalized()?;
        Ok(Self {
            uuid: item.uuid,
            revision: item.revision,
            name: item.name,
            steps: item.steps,
            playback: item.playback,
        })
    }

    // Los pasos no implementan PartialEq: se comparan por su forma serializada.
    pub fn matches(&self, item: &Macro) -> bool {
        self.name == item.name
            && serde_json::to_value((&self.steps, &self.playback)).ok()
                == serde_json::to_value((&item.steps, &item.playback)).ok()
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MacroImportPreview {
    pub name: String,
    pub step_count: usize,
    pub revision: u32,
    pub status: ImportStatus,
    pub local: Option<LocalCopy>,
}

impl Hotkey {
    /**
     * Convertir a atajo global
     *
     * Exige al menos un modificador salvo para F1–F24, para no secuestrar teclas de uso normal.
     *
     * [Salida]: Atajo registrable; error si la tecla no está admitida por global-hotkey.
     */
    pub fn to_shortcut(&self) -> Result<Shortcut, String> {
        let has_modifier = self.ctrl || self.alt || self.shift || self.meta;
        if !has_modifier && !is_function_key(&self.code) {
            return Err("El atajo necesita Ctrl, Alt, Shift o Win (salvo F1–F24)".into());
        }
        let modifiers = [
            (self.ctrl, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Shift"),
            (self.meta, "Super"),
        ];
        let mut tokens: Vec<&str> = modifiers
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, t)| *t)
            .collect();
        tokens.push(&self.code);
        tokens
            .join("+")
            .parse::<Shortcut>()
            .map_err(|e| format!("Tecla no admitida para atajos ({}): {e}", self.code))
    }
}

fn is_function_key(code: &str) -> bool {
    code.strip_prefix('F')
        .and_then(|n| n.parse::<u8>().ok())
        .is_some_and(|n| FUNCTION_KEYS.contains(&n))
}

fn validate_exe_name(name: &str) -> Result<(), String> {
    let valid = name.len() > EXE_SUFFIX.len()
        && name.chars().count() <= EXE_NAME_MAX_CHARS
        && name.ends_with(EXE_SUFFIX)
        && !name.contains(['\\', '/', ':']);
    if valid {
        Ok(())
    } else {
        Err(format!(
            "\"{name}\" no es un nombre de ejecutable válido (p. ej. notepad.exe)"
        ))
    }
}
