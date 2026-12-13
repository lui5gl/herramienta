export enum PenTool {
  Pen = "pen",
  Highlighter = "highlighter",
  Laser = "laser",
  Eraser = "eraser",
  Line = "line",
  Arrow = "arrow",
  Rectangle = "rectangle",
  Ellipse = "ellipse",
}

export enum Board {
  None = "none",
  White = "white",
  Black = "black",
}

export type BoardSurface = Exclude<Board, Board.None>;

export interface StrokePoint {
  x: number;
  y: number;
  /** Factor multiplicador del grosor; 1 para dispositivos sin presión. */
  pressure: number;
}

export interface Stroke {
  tool: PenTool;
  color: string;
  width: number;
  points: StrokePoint[];
}

export interface LaserPoint {
  x: number;
  y: number;
  time: number;
  /** Inicia un trazo nuevo: no se une con el punto anterior. */
  start: boolean;
}

/** Orden de las secciones en la ayuda de atajos. */
export enum HotkeyCategory {
  Tools = "Herramientas",
  Shapes = "Formas",
  Color = "Color",
  Width = "Grosor",
  Board = "Pizarra",
  Actions = "Acciones",
}
