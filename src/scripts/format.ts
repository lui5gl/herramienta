import { RunOutcome } from "./types/script";

/** Fragmento de una línea con el color ANSI vigente (código SGR de primer plano 30–37/90–97). */
export interface AnsiSegment {
  text: string;
  fg: number | null;
  bg: number | null;
}

/** Paleta Campbell de la consola de Windows, indexada por código SGR de primer plano. */
/** Una ejecución es correcta solo con código 0; sin código de salida se trata como fallo. */
export function runOutcome(run: { exitCode: number | null; killed: boolean }): RunOutcome {
  if (run.killed) {
    return RunOutcome.Stopped;
  }
  return run.exitCode === 0 ? RunOutcome.Success : RunOutcome.Failed;
}

export const ANSI_COLORS: Record<number, string> = {
  30: "#0c0c0c",
  31: "#c50f1f",
  32: "#13a10e",
  33: "#c19c00",
  34: "#0037da",
  35: "#881798",
  36: "#3a96dd",
  37: "#cccccc",
  90: "#767676",
  91: "#e74856",
  92: "#16c60c",
  93: "#f9f1a5",
  94: "#3b78ff",
  95: "#b4009e",
  96: "#61d6d6",
  97: "#f2f2f2",
};

const BG_OFFSET = 10;
// Cualquier secuencia CSI: las que no son de color (cursor, borrado) se descartan.
const CSI_PATTERN = /\x1b\[([0-9;?]*)([A-Za-z])/g;

function isFg(code: number): boolean {
  return code in ANSI_COLORS;
}

function isBg(code: number): boolean {
  return (code - BG_OFFSET) in ANSI_COLORS;
}

/**
 * Interpretar colores ANSI
 *
 * Divide una línea en fragmentos según las secuencias SGR de color y descarta
 * el resto de secuencias de control.
 *
 * [Entrada]: Línea de salida de la consola.
 * [Salida]: Fragmentos con el color de primer plano y fondo (código SGR de primer plano) o `null`.
 */
export function parseAnsi(line: string): AnsiSegment[] {
  const segments: AnsiSegment[] = [];
  let fg: number | null = null;
  let bg: number | null = null;
  let last = 0;
  for (const match of line.matchAll(CSI_PATTERN)) {
    if (match.index > last) {
      segments.push({ text: line.slice(last, match.index), fg, bg });
    }
    last = match.index + match[0].length;
    if (match[2] !== "m") {
      continue;
    }
    for (const code of (match[1] || "0").split(";").map(Number)) {
      if (code === 0) {
        fg = null;
        bg = null;
      } else if (code === 39) {
        fg = null;
      } else if (code === 49) {
        bg = null;
      } else if (isFg(code)) {
        fg = code;
      } else if (isBg(code)) {
        bg = code - BG_OFFSET;
      }
    }
  }
  if (last < line.length) {
    segments.push({ text: line.slice(last), fg, bg });
  }
  return segments;
}
