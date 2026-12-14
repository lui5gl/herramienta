import type { Component } from "vue";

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

export interface BoardOption {
  board: Board;
  label: string;
  hotkey?: string;
}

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

export enum DockEdge {
  Top = "top",
  Bottom = "bottom",
  Left = "left",
  Right = "right",
}

export interface ToolbarLayout {
  edge: DockEdge;
  /** Posición a lo largo del borde: 0 inicio, 1 final. */
  offset: number;
  collapsed: boolean;
}

/** Aviso efímero que confirma un cambio hecho con el teclado. */
export interface HudMessage {
  /** Cambia en cada aviso para reiniciar la animación aunque el texto se repita. */
  id: number;
  label: string;
  detail?: string;
  icon?: Component;
  swatch?: string;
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
