import { onBeforeUnmount, type Ref } from "vue";
import { LASER_GLOW_ALPHA, LASER_GLOW_WIDTH_FACTOR } from "../constants";
import { canvasContext, clearCanvas, widthFor } from "../canvas/strokeRenderer";
import { dropExpiredLaserPoints, laserBounds, laserOutline, pushLaserPoint, type CanvasRect } from "../canvas/laserTrail";
import { PenTool, type LaserPoint } from "../types/pen";

export interface LaserPointerOptions {
  canvas: Readonly<Ref<HTMLCanvasElement | null>>;
  color: Readonly<Ref<string>>;
  width: Readonly<Ref<number>>;
  /** Mientras el puntero siga pulsado la animación no se detiene aunque la estela se apague. */
  isDrawing: Readonly<Ref<boolean>>;
}

export interface LaserPointer {
  begin(event: PointerEvent): void;
  extend(event: PointerEvent): void;
  stop(): void;
}

export function useLaserPointer({ canvas, color, width, isDrawing }: LaserPointerOptions): LaserPointer {
  let trail: LaserPoint[] = [];
  let frame: number | null = null;
  /** Zona pintada en el frame anterior: solo esa se limpia, no el canvas 4K completo. */
  let dirty: CanvasRect | null = null;

  /**
   * Animar láser
   *
   * Pinta halo y núcleo de la estela con un `fill()` cada uno y limpia solo la
   * zona del frame anterior. Se reprograma mientras quede estela o el puntero
   * siga pulsado.
   *
   * [Entrada]: Marca de tiempo del frame (mismo reloj que `event.timeStamp`).
   */
  function render(now: number): void {
    // Se libera antes de pintar: si algo fallara, el siguiente pointerdown podría reiniciar el bucle.
    frame = null;
    dropExpiredLaserPoints(trail, now);

    const ctx = canvasContext(canvas.value);
    if (ctx) {
      if (dirty) ctx.clearRect(dirty.x, dirty.y, dirty.w, dirty.h);
      dirty = null;

      if (trail.length > 0) {
        const coreWidth = widthFor(PenTool.Laser, width.value);
        const glowWidth = coreWidth * LASER_GLOW_WIDTH_FACTOR;
        ctx.save();
        ctx.fillStyle = color.value;
        ctx.globalAlpha = LASER_GLOW_ALPHA;
        ctx.fill(laserOutline(trail, now, glowWidth / 2));
        ctx.globalAlpha = 1;
        ctx.fill(laserOutline(trail, now, coreWidth / 2));
        ctx.restore();
        dirty = laserBounds(trail, glowWidth / 2 + 2);
      }
    }

    frame = trail.length > 0 || isDrawing.value ? requestAnimationFrame(render) : null;
  }

  function begin(event: PointerEvent): void {
    pushLaserPoint(trail, { x: event.offsetX, y: event.offsetY, time: event.timeStamp, start: true });
    if (frame === null) frame = requestAnimationFrame(render);
  }

  function extend(event: PointerEvent): void {
    for (const s of event.getCoalescedEvents()) {
      pushLaserPoint(trail, { x: s.offsetX, y: s.offsetY, time: s.timeStamp, start: false });
    }
  }

  function stop(): void {
    if (frame !== null) cancelAnimationFrame(frame);
    frame = null;
    trail = [];
    dirty = null;
    const ctx = canvasContext(canvas.value);
    if (ctx) clearCanvas(ctx);
  }

  onBeforeUnmount(stop);

  return { begin, extend, stop };
}
