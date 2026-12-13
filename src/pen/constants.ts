import { Board, PenTool, type BoardSurface } from "./types/pen";

/** Herramientas cuyo trazo se define solo por punto inicial y final. */
export const SHAPE_TOOLS: ReadonlySet<PenTool> = new Set([PenTool.Line, PenTool.Arrow, PenTool.Rectangle, PenTool.Ellipse]);

export const BOARD_COLORS: Record<BoardSurface, string> = {
  [Board.White]: "#fafafa",
  [Board.Black]: "#1c1c1f",
};

export const PEN_COLORS = ["#e81123", "#ff8c00", "#ffd800", "#16c60c", "#0078d4", "#886ce4", "#000000", "#ffffff"] as const;
export type PenColor = (typeof PEN_COLORS)[number];
export const PEN_COLOR_LABELS: Record<PenColor, string> = {
  "#e81123": "Rojo",
  "#ff8c00": "Naranja",
  "#ffd800": "Amarillo",
  "#16c60c": "Verde",
  "#0078d4": "Azul",
  "#886ce4": "Morado",
  "#000000": "Negro",
  "#ffffff": "Blanco",
};
/** Tintas que se invierten al activar una pizarra del mismo tono. */
export const INK_BLACK: PenColor = "#000000";
export const INK_WHITE: PenColor = "#ffffff";

export const PEN_WIDTHS = [2, 4, 8, 14] as const;
export type PenWidth = (typeof PEN_WIDTHS)[number];

export const HIGHLIGHTER_ALPHA = 0.35;
export const HIGHLIGHTER_WIDTH_FACTOR = 4;
export const ERASER_WIDTH_FACTOR = 5;
export const LASER_WIDTH_FACTOR = 1.5;
export const LASER_FADE_MS = 700;
/** Distancia mínima (px) entre muestras; con ratones de 1000 Hz evita puntos redundantes. */
export const LASER_MIN_DISTANCE = 2;
export const LASER_GLOW_WIDTH_FACTOR = 3;
export const LASER_GLOW_ALPHA = 0.25;
export const ARROW_HEAD_FACTOR = 4;
export const ARROW_HEAD_MIN = 12;
export const ARROW_HEAD_ANGLE = Math.PI / 7;
/** Paso angular al que se ajustan líneas y flechas con Shift. */
export const SHAPE_SNAP_ANGLE = Math.PI / 4;
/** Rango de presión de lápiz digital mapeado a [MIN, MIN + 1]. */
export const PEN_PRESSURE_MIN = 0.5;

/** Diámetro mínimo del cursor para que siga siendo visible con grosores finos. */
export const CURSOR_MIN_SIZE = 6;
export const ERASER_PREVIEW_COLOR = "#ffffff";

export const ICON_SIZE = 18;
export const ICON_STROKE = 1.75;
