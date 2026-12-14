const dateTime = new Intl.DateTimeFormat("es", { dateStyle: "medium", timeStyle: "short" });
const time = new Intl.DateTimeFormat("es", { timeStyle: "medium" });
const MS_PER_SECOND = 1000;
const SECONDS_PER_MINUTE = 60;
const MINUTES_PER_HOUR = 60;

/** Fecha y hora legibles a partir de milisegundos Unix. */
export function formatDateTime(ms: number): string {
  return dateTime.format(ms);
}

/** Hora con segundos a partir de milisegundos Unix. */
export function formatTime(ms: number): string {
  return time.format(ms);
}

export function formatElapsed(ms: number): string {
  const seconds = ms / MS_PER_SECOND;
  if (seconds < SECONDS_PER_MINUTE) {
    return `${seconds.toFixed(2)} s`;
  }
  const totalSeconds = Math.floor(seconds);
  const minutes = Math.floor(totalSeconds / SECONDS_PER_MINUTE);
  if (minutes < MINUTES_PER_HOUR) {
    return `${minutes} min ${totalSeconds % SECONDS_PER_MINUTE} s`;
  }
  return `${Math.floor(minutes / MINUTES_PER_HOUR)} h ${minutes % MINUTES_PER_HOUR} min`;
}
