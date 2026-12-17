import { DayRhythm, Project } from "./api";
import { localDay } from "./format";

export const HOUR_US = 3_600_000_000;
export const MONTHS = ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."];
export const UNASSIGNED_COLOR = "#57527e";
export const V0_COLOR = "#8b87ae";

/** "12 h 05" from microseconds; "—" for nothing. */
export function hm(us: number): string {
  const m = Math.round(us / 60_000_000);
  if (m <= 0) return "—";
  return `${Math.floor(m / 60)} h ${String(m % 60).padStart(2, "0")}`;
}

/** Whole hours, for chart labels. */
export const wholeHours = (us: number) => `${Math.round(us / HOUR_US)} h`;

export function parseDay(day: string): Date {
  const [y, m, d] = day.split("-").map(Number);
  return new Date(y, m - 1, d);
}

export function addDays(date: Date, n: number): Date {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate() + n);
}

/** Monday of the week containing `date`. */
export function mondayOf(date: Date): Date {
  return addDays(date, -((date.getDay() + 6) % 7));
}

export const byDay = (days: DayRhythm[]) => new Map(days.map((d) => [d.day, d]));

export const sumWorked = (days: DayRhythm[]) => days.reduce((a, d) => a + d.workedUs, 0);

/** Days of `map` within `[from, to]`. */
export function between(map: Map<string, DayRhythm>, from: Date, to: Date): DayRhythm[] {
  const out: DayRhythm[] = [];
  for (let d = from; d <= to; d = addDays(d, 1)) {
    const r = map.get(localDay(d));
    if (r) out.push(r);
  }
  return out;
}

function level(us: number): number {
  const h = us / HOUR_US;
  if (h <= 0) return 0;
  if (h < 3) return 1;
  if (h < 5) return 2;
  if (h < 7) return 3;
  return 4;
}

function dayLabel(date: Date): string {
  return date.toLocaleDateString("fr-FR", { weekday: "short", day: "numeric", month: "short" });
}

/** Calendar of one year, a column per week (Monday first), shaded by worked time. */
export function YearHeatmap(props: { year: number; days: Map<string, DayRhythm>; cell?: number }) {
  const { year, days } = props;
  const cell = props.cell ?? 14;
  const today = new Date();
  const todayKey = localDay(today);
  const start = mondayOf(new Date(year, 0, 1));
  const weeks: Date[][] = [];
  const last = new Date(year, 11, 31);
  for (let w = start; w <= last; w = addDays(w, 7)) {
    weeks.push(Array.from({ length: 7 }, (_, i) => addDays(w, i)));
  }
  return (
    <div className="heat-wrap">
      <div className="heat" style={{ ["--cell" as string]: `${cell}px` }}>
        <div className="heat-days" aria-hidden="true">
          <span>Lun</span>
          <span />
          <span>Mer</span>
          <span />
          <span>Ven</span>
          <span />
          <span>Dim</span>
        </div>
        <div>
          <div className="heat-months" aria-hidden="true">
            {weeks.map((col, i) => {
              const first = col.find((d) => d.getDate() === 1 && d.getFullYear() === year);
              return <span key={i}>{first ? MONTHS[first.getMonth()] : ""}</span>;
            })}
          </div>
          <div className="heat-cols" role="img" aria-label={`Temps travaillé par jour en ${year}`}>
            {weeks.map((col, i) => (
              <div className="heat-col" key={i}>
                {col.map((d) => {
                  const key = localDay(d);
                  if (d.getFullYear() !== year) return <span key={key} className="cell out" />;
                  if (d > today) return <span key={key} className="cell future" title={`${dayLabel(d)} · à venir`} />;
                  const r = days.get(key);
                  let cls = "cell l0";
                  let title = `${dayLabel(d)} · rien de mesuré`;
                  if (r && r.workedUs > 0) {
                    cls = `cell l${level(r.workedUs)}`;
                    title = `${dayLabel(d)} · ${hm(r.workedUs)} travaillées`;
                  } else if (r && r.v0Us > 0) {
                    const h = r.v0Us / HOUR_US;
                    cls = `cell v0-${h < 4 ? 1 : h < 7 ? 2 : 3}`;
                    title = `${dayLabel(d)} · ${hm(r.v0Us)} d'activité, historique v0 sans projet`;
                  } else if (r && r.unassignedUs > 0) {
                    title = `${dayLabel(d)} · ${hm(r.unassignedUs)} à classer`;
                  }
                  if (r && !r.validated && (r.workedUs > 0 || r.unassignedUs > 0)) {
                    cls += " draft";
                    title += " · pas encore validé";
                  }
                  if (key === todayKey) cls += " today";
                  return <span key={key} className={cls} title={title} />;
                })}
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}

export function HeatLegend() {
  return (
    <div className="heat-legend">
      <span>
        Moins <i className="cell l1" />
        <i className="cell l2" />
        <i className="cell l3" />
        <i className="cell l4" /> Plus
      </span>
      <span>
        <i className="cell v0-2" /> Historique v0, sans projet
      </span>
      <span>
        <i className="cell l3 draft" /> Pas encore validé
      </span>
      <span>
        <i className="cell today l0" /> Aujourd'hui
      </span>
    </div>
  );
}

export interface Stack {
  label: string;
  parts: { color: string; us: number; name: string }[];
}

/** Stacked bars, one per period, parts by project. */
export function StackedBars(props: { stacks: Stack[]; dense?: boolean; height?: number }) {
  const { stacks, dense } = props;
  const height = props.height ?? (dense ? 150 : 170);
  const top = Math.max(1, ...stacks.map((s) => s.parts.reduce((a, p) => a + p.us, 0)));
  return (
    <div className={dense ? "bars dense" : "bars"}>
      {stacks.map((s, i) => {
        const sum = s.parts.reduce((a, p) => a + p.us, 0);
        return (
          <div className="bar-col" key={i}>
            <span className="bar-total">{dense ? (sum ? wholeHours(sum) : "—") : hm(sum)}</span>
            <div
              className="bar-stack"
              style={{ height: `${Math.round((sum / top) * height)}px`, boxShadow: sum ? undefined : "none" }}
              title={s.parts.map((p) => `${p.name} : ${hm(p.us)}`).join("\n")}
            >
              {s.parts.map((p) =>
                p.us > 0 ? <div key={p.name} style={{ height: `${(p.us / sum) * 100}%`, background: p.color }} /> : null,
              )}
            </div>
            <span className="bar-label">{s.label}</span>
          </div>
        );
      })}
    </div>
  );
}

/** Parts of a set of days, by project, plus unattributed and v0 time. */
export function partsOf(days: DayRhythm[], projects: Project[]): Stack["parts"] {
  const per = new Map<number, number>();
  let unassigned = 0;
  let v0 = 0;
  for (const d of days) {
    for (const p of d.projects) per.set(p.projectId, (per.get(p.projectId) ?? 0) + p.us);
    unassigned += d.unassignedUs;
    v0 += d.v0Us;
  }
  const parts = projects.map((p) => ({ color: p.color, us: per.get(p.id) ?? 0, name: p.name }));
  parts.push({ color: UNASSIGNED_COLOR, us: unassigned, name: "Non attribué" });
  parts.push({ color: V0_COLOR, us: v0, name: "Historique v0" });
  return parts;
}

export function ProjectLegend({ projects, v0 }: { projects: Project[]; v0: boolean }) {
  return (
    <div className="series-legend">
      {projects.map((p) => (
        <span key={p.id}>
          <i style={{ background: p.color }} />
          {p.name}
        </span>
      ))}
      <span>
        <i style={{ background: UNASSIGNED_COLOR }} />
        Non attribué
      </span>
      {v0 && (
        <span>
          <i style={{ background: V0_COLOR }} />
          Historique v0
        </span>
      )}
    </div>
  );
}

export interface Series {
  points: (number | null)[];
  color: string;
  dashed?: boolean;
  area?: boolean;
  glow?: boolean;
}

/** Line chart over evenly spaced points; `null` breaks a line. */
export function LineChart(props: {
  series: Series[];
  labels: { at: number; text: string }[];
  max: number;
  unit: (v: number) => string;
  ariaLabel: string;
  shade?: { from: number; to: number; text: string };
  marker?: number;
}) {
  const { series, labels, max, unit, ariaLabel, shade, marker } = props;
  const W = 400;
  const H = 210;
  const L = 40;
  const R = 392;
  const T = 14;
  const B = 180;
  const n = Math.max(2, ...series.map((s) => s.points.length));
  const x = (i: number) => L + (i / (n - 1)) * (R - L);
  const y = (v: number) => B - (Math.min(v, max) / max) * (B - T);
  const grid = [max / 2, max];
  const id = ariaLabel.replace(/[^a-z]/gi, "").slice(0, 12);
  return (
    <svg className="chart" viewBox={`0 0 ${W} ${H}`} role="img" aria-label={ariaLabel}>
      <defs>
        <linearGradient id={`fill-${id}`} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#7c5cff" stopOpacity="0.55" />
          <stop offset="1" stopColor="#7c5cff" stopOpacity="0" />
        </linearGradient>
        <filter id={`glow-${id}`} x="-10%" y="-30%" width="120%" height="160%">
          <feGaussianBlur stdDeviation="2.5" result="b" />
          <feMerge>
            <feMergeNode in="b" />
            <feMergeNode in="SourceGraphic" />
          </feMerge>
        </filter>
      </defs>
      {shade && shade.to > shade.from && (
        <>
          <rect x={x(shade.from)} y={T} width={x(shade.to) - x(shade.from)} height={B - T} fill="rgba(255,255,255,0.05)" />
          <text x={x(shade.from) + 6} y={T + 13} fill="#b8b0dc" fontSize="11">
            {shade.text}
          </text>
        </>
      )}
      <line x1={L} y1={B} x2={R} y2={B} stroke="rgba(160,140,255,0.3)" />
      {grid.map((g) => (
        <g key={g}>
          <line x1={L} y1={y(g)} x2={R} y2={y(g)} stroke="rgba(160,140,255,0.14)" strokeDasharray="2 4" />
          <text x={L - 6} y={y(g) + 4} fill="#b8b0dc" fontSize="11" textAnchor="end">
            {unit(g)}
          </text>
        </g>
      ))}
      <text x={L - 6} y={B + 4} fill="#b8b0dc" fontSize="11" textAnchor="end">
        0
      </text>
      {labels.map((l) => (
        <text key={l.at} x={x(l.at)} y={B + 20} fill="#b8b0dc" fontSize="11" textAnchor="middle">
          {l.text}
        </text>
      ))}
      {marker !== undefined && (
        <line x1={x(marker)} y1={T} x2={x(marker)} y2={B} stroke="rgba(196,181,253,0.35)" strokeDasharray="3 3" />
      )}
      {series.map((s, si) => {
        const runs: [number, number][][] = [];
        let run: [number, number][] = [];
        s.points.forEach((v, i) => {
          if (v === null) {
            if (run.length) runs.push(run);
            run = [];
          } else run.push([x(i), y(v)]);
        });
        if (run.length) runs.push(run);
        return runs.map((r, ri) => {
          const pts = r.map(([a, b]) => `${a.toFixed(1)},${b.toFixed(1)}`).join(" ");
          return (
            <g key={`${si}-${ri}`}>
              {s.area && r.length > 1 && (
                <polygon
                  points={`${r[0][0].toFixed(1)},${B} ${pts} ${r[r.length - 1][0].toFixed(1)},${B}`}
                  fill={`url(#fill-${id})`}
                />
              )}
              <polyline
                points={pts}
                fill="none"
                stroke={s.color}
                strokeWidth={2.2}
                strokeLinejoin="round"
                strokeDasharray={s.dashed ? "5 4" : undefined}
                filter={s.glow ? `url(#glow-${id})` : undefined}
              />
            </g>
          );
        });
      })}
    </svg>
  );
}
