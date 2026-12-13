import { LASER_FADE_MS, LASER_MIN_DISTANCE } from "../constants";
import type { LaserPoint } from "../types/pen";

export interface CanvasRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

// Con el puntero quieto solo se refresca el tiempo del último punto para que la punta no se apague.
export function pushLaserPoint(trail: LaserPoint[], point: LaserPoint): void {
  const last = trail[trail.length - 1];
  if (!point.start && last && Math.hypot(point.x - last.x, point.y - last.y) < LASER_MIN_DISTANCE) {
    last.time = point.time;
    return;
  }
  trail.push(point);
}

export function dropExpiredLaserPoints(trail: LaserPoint[], now: number): void {
  let expired = 0;
  while (expired < trail.length && now - trail[expired].time >= LASER_FADE_MS) expired++;
  if (expired > 0) trail.splice(0, expired);
}

export function laserBounds(trail: readonly LaserPoint[], pad: number): CanvasRect {
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -Infinity;
  let y1 = -Infinity;
  for (const p of trail) {
    x0 = Math.min(x0, p.x);
    y0 = Math.min(y0, p.y);
    x1 = Math.max(x1, p.x);
    y1 = Math.max(y1, p.y);
  }
  return { x: x0 - pad, y: y0 - pad, w: x1 - x0 + pad * 2, h: y1 - y0 + pad * 2 };
}

/**
 * Contorno de la estela
 *
 * Construye un polígono por cada trazo cuyo semiancho decrece con la edad del
 * punto: la estela se afila de forma continua hacia la cola y se pinta con un
 * único `fill()`, sin escalones ni solapes entre segmentos.
 *
 * [Entrada]: Estela, instante del frame y semiancho de la punta.
 * [Salida]: Path con todos los trazos de la estela.
 */
export function laserOutline(trail: readonly LaserPoint[], now: number, halfWidth: number): Path2D {
  const path = new Path2D();
  // El tiempo del frame puede ser anterior al del evento recién llegado: la edad nunca es negativa.
  const halfAt = (p: LaserPoint): number => halfWidth * (1 - Math.min(1, Math.max(0, now - p.time) / LASER_FADE_MS));
  let runStart = 0;
  for (let end = 1; end <= trail.length; end++) {
    if (end < trail.length && !trail[end].start) continue;
    const left: [number, number][] = [];
    const right: [number, number][] = [];
    for (let k = runStart; k < end; k++) {
      const p = trail[k];
      const a = trail[Math.max(runStart, k - 1)];
      const b = trail[Math.min(end - 1, k + 1)];
      const len = Math.hypot(b.x - a.x, b.y - a.y) || 1;
      const nx = -(b.y - a.y) / len;
      const ny = (b.x - a.x) / len;
      const h = halfAt(p);
      left.push([p.x + nx * h, p.y + ny * h]);
      right.push([p.x - nx * h, p.y - ny * h]);
    }
    const head = trail[end - 1];
    const single = end - runStart === 1;
    runStart = end;
    if (single) {
      path.moveTo(head.x + halfAt(head), head.y);
      path.arc(head.x, head.y, halfAt(head), 0, Math.PI * 2);
      continue;
    }
    // Punta redondeada: semicírculo del borde izquierdo al derecho por delante del puntero.
    const tipAngle = Math.atan2(left[left.length - 1][1] - head.y, left[left.length - 1][0] - head.x);
    path.moveTo(left[0][0], left[0][1]);
    for (const [x, y] of left) path.lineTo(x, y);
    path.arc(head.x, head.y, halfAt(head), tipAngle, tipAngle + Math.PI, true);
    for (let k = right.length - 1; k >= 0; k--) path.lineTo(right[k][0], right[k][1]);
    path.closePath();
  }
  return path;
}
