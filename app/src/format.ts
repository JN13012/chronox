/** Local calendar day as YYYY-MM-DD. */
export function localDay(date = new Date()): string {
  const y = date.getFullYear();
  const m = String(date.getMonth() + 1).padStart(2, "0");
  const d = String(date.getDate()).padStart(2, "0");
  return `${y}-${m}-${d}`;
}

/** Duration in microseconds as "2 h 05", "12 min" or "40 s". */
export function formatDuration(us: number): string {
  const totalSec = Math.floor(us / 1_000_000);
  const h = Math.floor(totalSec / 3600);
  const min = Math.floor((totalSec % 3600) / 60);
  if (h > 0) return `${h} h ${String(min).padStart(2, "0")}`;
  if (min > 0) return `${min} min`;
  return `${totalSec} s`;
}

export function formatClock(utcMs: number): string {
  return new Date(utcMs).toLocaleTimeString("fr-FR", {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
}

/** Stable hue per application, so one app keeps one colour. */
export function appHue(exe: string): number {
  let h = 0;
  for (const c of exe) h = (h * 31 + c.charCodeAt(0)) % 360;
  return h;
}

export function appLabel(exe: string): string {
  if (!exe) return "Aucune fenêtre";
  return exe.replace(/\.exe$/i, "");
}

export const PRIVATE_LABEL = "Temps privé";

export function formatHourMinute(utcMs: number): string {
  return new Date(utcMs).toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit" });
}
