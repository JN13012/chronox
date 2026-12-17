import { useMemo, useState } from "react";
import { DayRhythm, Project } from "./api";
import {
  HOUR_US,
  LineChart,
  ProjectLegend,
  StackedBars,
  V0_COLOR,
  addDays,
  between,
  byDay,
  hm,
  mondayOf,
  partsOf,
  sumWorked,
} from "./charts";
import { localDay } from "./format";

type Period = "week" | "month";
const WEEKDAYS = ["Lun", "Mar", "Mer", "Jeu", "Ven", "Sam", "Dim"];

/** ISO week number, for labels such as "S51". */
function isoWeek(date: Date): number {
  const d = new Date(Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()));
  const day = d.getUTCDay() || 7;
  d.setUTCDate(d.getUTCDate() + 4 - day);
  const yearStart = new Date(Date.UTC(d.getUTCFullYear(), 0, 1));
  return Math.ceil(((d.getTime() - yearStart.getTime()) / 86_400_000 + 1) / 7);
}

export default function History({ rhythm, projects }: { rhythm: DayRhythm[] | null; projects: Project[] }) {
  const [period, setPeriod] = useState<Period>("week");
  const map = useMemo(() => byDay(rhythm ?? []), [rhythm]);
  const today = new Date();
  const monday = mondayOf(today);
  const monthStart = new Date(today.getFullYear(), today.getMonth(), 1);
  const monthEnd = new Date(today.getFullYear(), today.getMonth() + 1, 0);
  const week = between(map, monday, addDays(monday, 6));
  const month = between(map, monthStart, monthEnd);
  const monthName = today.toLocaleDateString("fr-FR", { month: "long" });
  const hasV0 = (rhythm ?? []).some((d) => d.v0Us > 0);

  const head = (
    <header className="page-head">
      <div>
        <p className="eyebrow">
          Temps travaillé : {hm(sumWorked(week))} cette semaine · {hm(sumWorked(month))} en {monthName}
        </p>
        <h1>Historique</h1>
      </div>
      <div className="glass segmented" role="group" aria-label="Période">
        <button aria-pressed={period === "week"} onClick={() => setPeriod("week")}>
          Semaine
        </button>
        <button aria-pressed={period === "month"} onClick={() => setPeriod("month")}>
          Mois
        </button>
      </div>
    </header>
  );

  if (rhythm === null) {
    return (
      <>
        {head}
        <p className="hint">Chargement de l'historique…</p>
      </>
    );
  }

  const stacks =
    period === "week"
      ? WEEKDAYS.map((label, i) => ({ label, parts: partsOf(between(map, addDays(monday, i), addDays(monday, i)), projects) }))
      : (() => {
          const out = [];
          for (let w = mondayOf(monthStart); w <= monthEnd; w = addDays(w, 7)) {
            const from = w < monthStart ? monthStart : w;
            const to = addDays(w, 6) > monthEnd ? monthEnd : addDays(w, 6);
            out.push({ label: `S${isoWeek(w)}`, parts: partsOf(between(map, from, to), projects) });
          }
          return out;
        })();

  // Last 30 days, one point per day (missing days count as zero).
  const days30: Date[] = Array.from({ length: 30 }, (_, i) => addDays(today, i - 29));
  const worked = days30.map((d) => (map.get(localDay(d))?.workedUs ?? 0) / HOUR_US);
  const v0 = days30.map((d) => (map.get(localDay(d))?.v0Us ?? 0) / HOUR_US);
  const avg = days30.map((d) => {
    const span = Array.from({ length: 7 }, (_, k) => addDays(d, -k));
    return span.reduce((a, x) => a + (map.get(localDay(x))?.workedUs ?? 0), 0) / 7 / HOUR_US;
  });
  const v0Idx = v0.map((h, i) => (h > 0 ? i : -1)).filter((i) => i >= 0);
  const max = Math.max(8, Math.ceil(Math.max(...worked, ...v0)));
  const short = (d: Date) => d.toLocaleDateString("fr-FR", { day: "numeric", month: "short" });

  const rows = projects
    .map((p) => {
      const w = week.reduce((a, d) => a + (d.projects.find((x) => x.projectId === p.id)?.us ?? 0), 0);
      const m = month.reduce((a, d) => a + (d.projects.find((x) => x.projectId === p.id)?.us ?? 0), 0);
      return { p, w, m };
    })
    .filter((r) => r.w > 0 || r.m > 0)
    .sort((a, b) => b.w - a.w || b.m - a.m);
  const monthTotal = sumWorked(month);
  const weekUnassigned = week.reduce((a, d) => a + d.unassignedUs, 0);
  const monthUnassigned = month.reduce((a, d) => a + d.unassignedUs, 0);

  return (
    <>
      {head}
      <div className="row">
        <section className="glass card wide">
          <h2>
            {period === "week"
              ? `Heures par projet — semaine du ${monday.toLocaleDateString("fr-FR", { day: "numeric", month: "long" })}`
              : `Heures par projet — ${monthName}, par semaine`}
          </h2>
          <StackedBars stacks={stacks} />
          <ProjectLegend projects={projects} v0={hasV0} />
        </section>
        <section className="glass card narrow">
          <h2>Activité — 30 derniers jours</h2>
          <LineChart
            ariaLabel="Heures travaillées par jour sur 30 jours et moyenne glissante sur 7 jours"
            series={[
              { points: worked, color: "#a78bfa", area: true, glow: true },
              { points: avg, color: "#67e8f9", glow: true },
              ...(v0Idx.length ? [{ points: v0.map((h) => (h > 0 ? h : null)), color: V0_COLOR, dashed: true }] : []),
            ]}
            labels={[
              { at: 0, text: short(days30[0]) },
              { at: 15, text: short(days30[15]) },
              { at: 29, text: short(days30[29]) },
            ]}
            max={max}
            unit={(v) => `${Math.round(v)} h`}
            shade={v0Idx.length ? { from: v0Idx[0], to: v0Idx[v0Idx.length - 1], text: "historique v0" } : undefined}
          />
          <div className="series-legend">
            <span style={{ color: "#a78bfa" }}>
              <i className="line" />
              <span style={{ color: "#d6d0f2" }}>Heures travaillées</span>
            </span>
            <span style={{ color: "#67e8f9" }}>
              <i className="line" />
              <span style={{ color: "#d6d0f2" }}>Moyenne sur 7 jours</span>
            </span>
            {v0Idx.length > 0 && (
              <span style={{ color: V0_COLOR }}>
                <i className="line dashed" />
                <span style={{ color: "#d6d0f2" }}>Activité v0, sans projet</span>
              </span>
            )}
          </div>
        </section>
      </div>

      <section className="glass card" style={{ overflowX: "auto" }}>
        <h2>Par projet</h2>
        {rows.length === 0 ? (
          <p className="hint">Rien d'attribué ce mois-ci pour l'instant : classe une journée pour remplir ce tableau.</p>
        ) : (
          <table style={{ minWidth: 480 }}>
            <thead>
              <tr>
                <th>Projet</th>
                <th className="num">Cette semaine</th>
                <th className="num">{monthName}</th>
                <th className="num">Part du mois</th>
              </tr>
            </thead>
            <tbody>
              {rows.map(({ p, w, m }) => (
                <tr key={p.id}>
                  <td>
                    <span className="dot" style={{ background: p.color }} />
                    {p.name}
                  </td>
                  <td className="num">{hm(w)}</td>
                  <td className="num">{hm(m)}</td>
                  <td className="num">{monthTotal ? `${Math.round((m / monthTotal) * 100)} %` : "—"}</td>
                </tr>
              ))}
              {(weekUnassigned > 0 || monthUnassigned > 0) && (
                <tr style={{ color: "var(--muted)" }}>
                  <td>Non attribué</td>
                  <td className="num">{hm(weekUnassigned)}</td>
                  <td className="num">{hm(monthUnassigned)}</td>
                  <td className="num">hors total</td>
                </tr>
              )}
            </tbody>
            <tfoot>
              <tr>
                <th>Total travaillé</th>
                <td className="num">{hm(sumWorked(week))}</td>
                <td className="num">{hm(monthTotal)}</td>
                <td className="num">100 %</td>
              </tr>
            </tfoot>
          </table>
        )}
      </section>
    </>
  );
}
