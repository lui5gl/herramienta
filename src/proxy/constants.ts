// Límites espejo de src-tauri/src/proxy/model.rs
export const PROXY_NAME_MAX_CHARS = 80;
export const PROXY_HOST_MAX_CHARS = 253;
export const PROXY_PORT_MIN = 1;
export const PROXY_PORT_MAX = 65_535;
export const BYPASS_MAX_ENTRIES = 64;
export const BYPASS_ENTRY_MAX_CHARS = 253;

/** Token de Windows que exime las direcciones de intranet (sin punto). */
export const BYPASS_LOCAL = "<local>";

/** Caracteres válidos de un servidor; el backend aplica la misma regla. */
export const HOST_PATTERN = /^[A-Za-z0-9.-]+$/;
export const BYPASS_ENTRY_PATTERN = /^[A-Za-z0-9.*_:-]+$/;
/** Separadores admitidos al escribir excepciones: salto de línea, espacio, coma o punto y coma. */
export const BYPASS_SEPARATOR = /[\s,;]+/;

export const DEFAULT_PORT = 8080;
export const DEFAULT_BYPASS = [BYPASS_LOCAL];

export const ICON_SIZE = 16;
export const ICON_STROKE = 2;
