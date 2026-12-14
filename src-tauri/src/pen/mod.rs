// Público: generate_handler! necesita la ruta real de los comandos, no un re-export.
pub mod commands;
mod passthrough;

pub use passthrough::{PenState, on_shortcut};
// Las macros no pueden reutilizarlo como atajo.
pub(crate) use passthrough::passthrough_shortcut;

// Debe coincidir con PEN_WINDOW_LABEL en src/pen/api/penBridge.ts
const PEN_WINDOW_LABEL: &str = "pen";
