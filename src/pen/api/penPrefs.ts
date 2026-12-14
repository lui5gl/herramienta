import { RECENT_COLORS_MAX } from "../constants";
import { DockEdge, type ToolbarLayout } from "../types/pen";

/*
|-------------------------------------------------------------------------------
| Preferencias de la superposición (localStorage)
|-------------------------------------------------------------------------------
*/

const LAYOUT_KEY = "pen.toolbar-layout.v1";
const RECENT_COLORS_KEY = "pen.recent-colors.v1";
const HEX_COLOR = /^#[0-9a-f]{6}$/;

export const DEFAULT_TOOLBAR_LAYOUT: Readonly<ToolbarLayout> = {
  edge: DockEdge.Top,
  offset: 0.5,
  collapsed: false,
};

function readJson(key: string): unknown {
  try {
    const raw = localStorage.getItem(key);
    return raw === null ? null : JSON.parse(raw);
  } catch {
    return null;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

/**
 * Cargar disposición de la barra
 *
 * [Salida]: Disposición guardada; la predeterminada si falta o no cumple el contrato.
 */
export function loadToolbarLayout(): ToolbarLayout {
  const data = readJson(LAYOUT_KEY);
  if (
    !isRecord(data) ||
    !Object.values(DockEdge).includes(data.edge as DockEdge) ||
    typeof data.offset !== "number" ||
    !(data.offset >= 0 && data.offset <= 1) ||
    typeof data.collapsed !== "boolean"
  ) {
    return { ...DEFAULT_TOOLBAR_LAYOUT };
  }
  return {
    edge: data.edge as DockEdge,
    offset: data.offset,
    collapsed: data.collapsed,
  };
}

export function saveToolbarLayout(layout: ToolbarLayout): void {
  localStorage.setItem(LAYOUT_KEY, JSON.stringify(layout));
}

/** Colores personalizados recientes; descarta entradas que no sean hex `#rrggbb`. */
export function loadRecentColors(): string[] {
  const data = readJson(RECENT_COLORS_KEY);
  if (!Array.isArray(data)) return [];
  return data
    .filter((c): c is string => typeof c === "string" && HEX_COLOR.test(c))
    .slice(0, RECENT_COLORS_MAX);
}

export function saveRecentColors(colors: readonly string[]): void {
  localStorage.setItem(RECENT_COLORS_KEY, JSON.stringify(colors));
}
