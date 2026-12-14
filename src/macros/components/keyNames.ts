import type { KeyStroke } from "../types/macro";

// Códigos de tecla virtual de Windows (VK_*) con nombre legible en teclados en español.
const NAMED_KEYS: Record<number, string> = {
  0x08: "Retroceso",
  0x09: "Tab",
  0x0d: "Intro",
  0x10: "Shift",
  0x11: "Ctrl",
  0x12: "Alt",
  0x13: "Pausa",
  0x14: "Bloq Mayús",
  0x1b: "Esc",
  0x20: "Espacio",
  0x21: "Re Pág",
  0x22: "Av Pág",
  0x23: "Fin",
  0x24: "Inicio",
  0x25: "←",
  0x26: "↑",
  0x27: "→",
  0x28: "↓",
  0x2c: "Impr Pant",
  0x2d: "Insert",
  0x2e: "Supr",
  0x5b: "Win izq.",
  0x5c: "Win der.",
  0x5d: "Menú",
  0x6a: "Num *",
  0x6b: "Num +",
  0x6d: "Num -",
  0x6e: "Num .",
  0x6f: "Num /",
  0x90: "Bloq Num",
  0x91: "Bloq Despl",
  0xa0: "Shift izq.",
  0xa1: "Shift der.",
  0xa2: "Ctrl izq.",
  0xa3: "Ctrl der.",
  0xa4: "Alt izq.",
  0xa5: "Alt der.",
  0xad: "Silenciar",
  0xae: "Bajar volumen",
  0xaf: "Subir volumen",
  0xb0: "Pista siguiente",
  0xb1: "Pista anterior",
  0xb3: "Reproducir/Pausa",
};

const VK_DIGIT_0 = 0x30;
const VK_DIGIT_9 = 0x39;
const VK_A = 0x41;
const VK_Z = 0x5a;
const VK_NUMPAD_0 = 0x60;
const VK_NUMPAD_9 = 0x69;
const VK_F1 = 0x70;
const VK_F24 = 0x87;

/*
|-------------------------------------------------------------------------------
| Catálogo de teclas para pasos programados
|-------------------------------------------------------------------------------
*/

export enum KeyGroup {
  Modifiers = "Modificadores",
  Letters = "Letras",
  Digits = "Números",
  Function = "Función",
  Editing = "Edición y navegación",
  Numpad = "Teclado numérico",
  Symbols = "Símbolos",
}

export interface KeyDefinition {
  /** KeyboardEvent.code: posición física, independiente de la distribución. */
  code: string;
  label: string;
  group: KeyGroup;
  stroke: KeyStroke;
}

function key(code: string, label: string, group: KeyGroup, scan: number, vk: number, extended = false): KeyDefinition {
  return { code, label, group, stroke: { vk, scan, extended } };
}

const LETTER_ROWS: [string, number][] = [
  ["QWERTYUIOP", 0x10],
  ["ASDFGHJKL", 0x1e],
  ["ZXCVBNM", 0x2c],
];
const DIGIT_SCANS = [0x0b, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a];
const NUMPAD_SCANS = [0x52, 0x4f, 0x50, 0x51, 0x4b, 0x4c, 0x4d, 0x47, 0x48, 0x49];
const F1_TO_F10_SCAN = 0x3b;
const F13_TO_F23_SCAN = 0x64;
const F24_SCAN = 0x76;

// Códigos de escaneo del conjunto 1; se reproducen por escaneo para respetar la posición física.
export const KEY_CATALOG: readonly KeyDefinition[] = [
  key("ControlLeft", "Ctrl", KeyGroup.Modifiers, 0x1d, 0xa2),
  key("ControlRight", "Ctrl der.", KeyGroup.Modifiers, 0x1d, 0xa3, true),
  key("ShiftLeft", "Shift", KeyGroup.Modifiers, 0x2a, 0xa0),
  key("ShiftRight", "Shift der.", KeyGroup.Modifiers, 0x36, 0xa1),
  key("AltLeft", "Alt", KeyGroup.Modifiers, 0x38, 0xa4),
  key("AltRight", "AltGr", KeyGroup.Modifiers, 0x38, 0xa5, true),
  key("MetaLeft", "Win", KeyGroup.Modifiers, 0x5b, 0x5b, true),
  key("MetaRight", "Win der.", KeyGroup.Modifiers, 0x5c, 0x5c, true),
  ...LETTER_ROWS.flatMap(([letters, start]) =>
    [...letters].map((l, i) => key(`Key${l}`, l, KeyGroup.Letters, start + i, l.charCodeAt(0))),
  ),
  ...DIGIT_SCANS.map((scan, n) => key(`Digit${n}`, `${n}`, KeyGroup.Digits, scan, VK_DIGIT_0 + n)),
  ...Array.from({ length: 24 }, (_, i) => {
    const scan = i < 10 ? F1_TO_F10_SCAN + i : i === 10 ? 0x57 : i === 11 ? 0x58 : i < 23 ? F13_TO_F23_SCAN + i - 12 : F24_SCAN;
    return key(`F${i + 1}`, `F${i + 1}`, KeyGroup.Function, scan, VK_F1 + i);
  }),
  key("Escape", "Esc", KeyGroup.Editing, 0x01, 0x1b),
  key("Tab", "Tab", KeyGroup.Editing, 0x0f, 0x09),
  key("CapsLock", "Bloq Mayús", KeyGroup.Editing, 0x3a, 0x14),
  key("Space", "Espacio", KeyGroup.Editing, 0x39, 0x20),
  key("Enter", "Intro", KeyGroup.Editing, 0x1c, 0x0d),
  key("Backspace", "Retroceso", KeyGroup.Editing, 0x0e, 0x08),
  key("Insert", "Insert", KeyGroup.Editing, 0x52, 0x2d, true),
  key("Delete", "Supr", KeyGroup.Editing, 0x53, 0x2e, true),
  key("Home", "Inicio", KeyGroup.Editing, 0x47, 0x24, true),
  key("End", "Fin", KeyGroup.Editing, 0x4f, 0x23, true),
  key("PageUp", "Re Pág", KeyGroup.Editing, 0x49, 0x21, true),
  key("PageDown", "Av Pág", KeyGroup.Editing, 0x51, 0x22, true),
  key("ArrowUp", "↑", KeyGroup.Editing, 0x48, 0x26, true),
  key("ArrowDown", "↓", KeyGroup.Editing, 0x50, 0x28, true),
  key("ArrowLeft", "←", KeyGroup.Editing, 0x4b, 0x25, true),
  key("ArrowRight", "→", KeyGroup.Editing, 0x4d, 0x27, true),
  key("PrintScreen", "Impr Pant", KeyGroup.Editing, 0x37, 0x2c, true),
  key("ScrollLock", "Bloq Despl", KeyGroup.Editing, 0x46, 0x91),
  key("ContextMenu", "Menú", KeyGroup.Editing, 0x5d, 0x5d, true),
  ...NUMPAD_SCANS.map((scan, n) => key(`Numpad${n}`, `Num ${n}`, KeyGroup.Numpad, scan, VK_NUMPAD_0 + n)),
  key("NumLock", "Bloq Num", KeyGroup.Numpad, 0x45, 0x90),
  key("NumpadAdd", "Num +", KeyGroup.Numpad, 0x4e, 0x6b),
  key("NumpadSubtract", "Num -", KeyGroup.Numpad, 0x4a, 0x6d),
  key("NumpadMultiply", "Num *", KeyGroup.Numpad, 0x37, 0x6a),
  key("NumpadDivide", "Num /", KeyGroup.Numpad, 0x35, 0x6f, true),
  key("NumpadDecimal", "Num .", KeyGroup.Numpad, 0x53, 0x6e),
  key("NumpadEnter", "Num Intro", KeyGroup.Numpad, 0x1c, 0x0d, true),
  // Etiquetas según la posición en un teclado EE. UU.: en otras distribuciones el carácter varía.
  key("Backquote", "`", KeyGroup.Symbols, 0x29, 0xc0),
  key("Minus", "-", KeyGroup.Symbols, 0x0c, 0xbd),
  key("Equal", "=", KeyGroup.Symbols, 0x0d, 0xbb),
  key("BracketLeft", "[", KeyGroup.Symbols, 0x1a, 0xdb),
  key("BracketRight", "]", KeyGroup.Symbols, 0x1b, 0xdd),
  key("Backslash", "\\", KeyGroup.Symbols, 0x2b, 0xdc),
  key("Semicolon", ";", KeyGroup.Symbols, 0x27, 0xba),
  key("Quote", "'", KeyGroup.Symbols, 0x28, 0xde),
  key("Comma", ",", KeyGroup.Symbols, 0x33, 0xbc),
  key("Period", ".", KeyGroup.Symbols, 0x34, 0xbe),
  key("Slash", "/", KeyGroup.Symbols, 0x35, 0xbf),
  key("IntlBackslash", "< >", KeyGroup.Symbols, 0x56, 0xe2),
];

const BY_CODE = new Map(KEY_CATALOG.map((k) => [k.code, k]));

export function keyByCode(code: string): KeyDefinition | undefined {
  return BY_CODE.get(code);
}

/** Nombre de una tecla grabada o programada: por posición física si se conoce, si no por VK. */
export function strokeLabel(stroke: KeyStroke): string {
  const match =
    stroke.scan !== 0 && KEY_CATALOG.find((k) => k.stroke.scan === stroke.scan && k.stroke.extended === stroke.extended);
  return match && match.group !== KeyGroup.Letters && match.group !== KeyGroup.Digits ? match.label : keyName(stroke.vk);
}

export function keyName(vk: number): string {
  if ((vk >= VK_DIGIT_0 && vk <= VK_DIGIT_9) || (vk >= VK_A && vk <= VK_Z)) {
    return String.fromCharCode(vk);
  }
  if (vk >= VK_NUMPAD_0 && vk <= VK_NUMPAD_9) {
    return `Num ${vk - VK_NUMPAD_0}`;
  }
  if (vk >= VK_F1 && vk <= VK_F24) {
    return `F${vk - VK_F1 + 1}`;
  }
  return NAMED_KEYS[vk] ?? `VK 0x${vk.toString(16).toUpperCase().padStart(2, "0")}`;
}
