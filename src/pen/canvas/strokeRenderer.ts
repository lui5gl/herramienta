import {
  ARROW_HEAD_ANGLE,
  ARROW_HEAD_FACTOR,
  ARROW_HEAD_MIN,
  ERASER_WIDTH_FACTOR,
  HIGHLIGHTER_ALPHA,
  HIGHLIGHTER_WIDTH_FACTOR,
  LASER_WIDTH_FACTOR,
  SHAPE_SNAP_ANGLE,
  SHAPE_TOOLS,
  STROKE_SMOOTHING,
} from "../constants";
import { PenTool, type Stroke, type StrokePoint } from "../types/pen";

export function canvasContext(
  canvas: HTMLCanvasElement | null,
): CanvasRenderingContext2D | null {
  return canvas?.getContext("2d") ?? null;
}

export function clearCanvas(ctx: CanvasRenderingContext2D): void {
  ctx.clearRect(0, 0, ctx.canvas.width, ctx.canvas.height);
}

// Escala el backing store al devicePixelRatio para que el trazo sea nítido en pantallas 4K.
export function fitCanvasToWindow(canvas: HTMLCanvasElement): void {
  const dpr = window.devicePixelRatio;
  canvas.width = Math.round(window.innerWidth * dpr);
  canvas.height = Math.round(window.innerHeight * dpr);
  const ctx = canvas.getContext("2d");
  ctx?.setTransform(dpr, 0, 0, dpr, 0, 0);
  if (ctx) ctx.imageSmoothingQuality = "high";
}

/**
 * Estabilizar punto
 *
 * Media móvil exponencial: filtra el temblor del pulso y del ratón sin
 * deformar la forma del trazo.
 *
 * [Entrada]: Punto crudo y último punto ya estabilizado.
 * [Salida]: Punto desplazado hacia el crudo según STROKE_SMOOTHING.
 */
export function stabilize(raw: StrokePoint, prev: StrokePoint): StrokePoint {
  return {
    x: prev.x + (raw.x - prev.x) * STROKE_SMOOTHING,
    y: prev.y + (raw.y - prev.y) * STROKE_SMOOTHING,
    pressure: raw.pressure,
  };
}

export function widthFor(strokeTool: PenTool, baseWidth: number): number {
  switch (strokeTool) {
    case PenTool.Highlighter:
      return baseWidth * HIGHLIGHTER_WIDTH_FACTOR;
    case PenTool.Eraser:
      return baseWidth * ERASER_WIDTH_FACTOR;
    case PenTool.Laser:
      return baseWidth * LASER_WIDTH_FACTOR;
    case PenTool.Pen:
    case PenTool.Line:
    case PenTool.Arrow:
    case PenTool.Rectangle:
    case PenTool.Ellipse:
      return baseWidth;
  }
}

function midpoint(a: StrokePoint, b: StrokePoint): StrokePoint {
  return {
    x: (a.x + b.x) / 2,
    y: (a.y + b.y) / 2,
    pressure: (a.pressure + b.pressure) / 2,
  };
}

/**
 * Dibujar trazo
 *
 * Suaviza con curvas cuadráticas entre puntos medios. El lápiz se pinta por
 * segmentos para respetar la presión; resaltador y borrador usan un único path
 * para que la transparencia no se acumule en los cruces.
 *
 * [Entrada]: Contexto destino y trazo completo.
 */
export function drawStroke(
  ctx: CanvasRenderingContext2D,
  stroke: Stroke,
): void {
  if (SHAPE_TOOLS.has(stroke.tool)) {
    drawShape(ctx, stroke);
    return;
  }
  const { points } = stroke;
  const [first] = points;
  if (!first) return;

  const lineWidth = widthFor(stroke.tool, stroke.width);
  // Segmentos solapados recomponen el borde antialiased en cada unión: solo se usan si la presión varía.
  const perSegment =
    stroke.tool === PenTool.Pen &&
    points.some((p) => p.pressure !== first.pressure);
  ctx.save();
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  ctx.strokeStyle = stroke.color;
  ctx.fillStyle = stroke.color;
  ctx.globalAlpha = stroke.tool === PenTool.Highlighter ? HIGHLIGHTER_ALPHA : 1;
  ctx.globalCompositeOperation =
    stroke.tool === PenTool.Eraser ? "destination-out" : "source-over";

  if (points.length === 1) {
    ctx.beginPath();
    ctx.arc(first.x, first.y, (lineWidth * first.pressure) / 2, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
    return;
  }

  ctx.lineWidth = lineWidth * (perSegment ? 1 : first.pressure);
  ctx.beginPath();
  ctx.moveTo(first.x, first.y);
  let start = first;
  for (let i = 1; i < points.length; i++) {
    const control = points[i];
    const end =
      i < points.length - 1 ? midpoint(control, points[i + 1]) : control;
    if (perSegment) {
      ctx.lineWidth = lineWidth * control.pressure;
      ctx.beginPath();
      ctx.moveTo(start.x, start.y);
    }
    ctx.quadraticCurveTo(control.x, control.y, end.x, end.y);
    if (perSegment) ctx.stroke();
    start = end;
  }
  if (!perSegment) ctx.stroke();
  ctx.restore();
}

/**
 * Dibujar forma
 *
 * Las formas guardan solo [inicio, fin]; la geometría se deriva de la herramienta.
 *
 * [Entrada]: Contexto destino y trazo de forma.
 */
function drawShape(ctx: CanvasRenderingContext2D, stroke: Stroke): void {
  const [a, b] = [stroke.points[0], stroke.points[stroke.points.length - 1]];
  if (!a || !b) return;

  ctx.save();
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  ctx.strokeStyle = stroke.color;
  ctx.lineWidth = stroke.width;
  ctx.beginPath();
  switch (stroke.tool) {
    case PenTool.Arrow: {
      const angle = Math.atan2(b.y - a.y, b.x - a.x);
      const head = Math.max(ARROW_HEAD_MIN, stroke.width * ARROW_HEAD_FACTOR);
      for (const side of [-1, 1]) {
        ctx.moveTo(b.x, b.y);
        ctx.lineTo(
          b.x - head * Math.cos(angle + side * ARROW_HEAD_ANGLE),
          b.y - head * Math.sin(angle + side * ARROW_HEAD_ANGLE),
        );
      }
      ctx.moveTo(a.x, a.y);
      ctx.lineTo(b.x, b.y);
      break;
    }
    case PenTool.Line:
      ctx.moveTo(a.x, a.y);
      ctx.lineTo(b.x, b.y);
      break;
    case PenTool.Rectangle:
      ctx.rect(a.x, a.y, b.x - a.x, b.y - a.y);
      break;
    case PenTool.Ellipse:
      ctx.ellipse(
        (a.x + b.x) / 2,
        (a.y + b.y) / 2,
        Math.abs(b.x - a.x) / 2,
        Math.abs(b.y - a.y) / 2,
        0,
        0,
        Math.PI * 2,
      );
      break;
  }
  ctx.stroke();
  ctx.restore();
}

// Líneas y flechas se ajustan a múltiplos de 45°; rectángulos y elipses a proporción 1:1.
export function constrainShapeEnd(
  shape: PenTool,
  a: StrokePoint,
  b: StrokePoint,
): StrokePoint {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  if (shape === PenTool.Line || shape === PenTool.Arrow) {
    const angle =
      Math.round(Math.atan2(dy, dx) / SHAPE_SNAP_ANGLE) * SHAPE_SNAP_ANGLE;
    const length = Math.hypot(dx, dy);
    return {
      ...b,
      x: a.x + length * Math.cos(angle),
      y: a.y + length * Math.sin(angle),
    };
  }
  const side = Math.max(Math.abs(dx), Math.abs(dy));
  return {
    ...b,
    x: a.x + Math.sign(dx || 1) * side,
    y: a.y + Math.sign(dy || 1) * side,
  };
}
