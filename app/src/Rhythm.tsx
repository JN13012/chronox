import { useMemo } from "react";
import { DayRhythm, Project } from "./api";
import {
  HOUR_US,
  HeatLegend,
  LineChart,
  MONTHS,
  ProjectLegend,
  StackedBars,
  V0_COLOR,
  YearHeatmap,
  addDays,
  between,
  byDay,
  hm,
  mondayOf,
  partsOf,
  sumWorked,
} from "./charts";

/** Weeks above this many worked hours are flagged, without praise or blame. */
const HEAVY_WEEK_HOURS = 45;

export default function Rhythm({ rhythm, projects }: { rhythm: DayRhythm[] | null; projects: Project[] }) {
  const today = new Date();
  const year = today.getFullYear();
  const map = useMemo(() => byDay(rhythm ?? []), [rhythm]);

  const head = (
    <header className="page-head">
      <div>
        <p className="eyebrow">
          1er janvier – {today.toLocaleDateString("fr-FR", { day: "numeric", month: "long" })} {year}
        </p>
        <h1>Rythme de l'année</h1>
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

  const jan = new Date(year, 0, 1);
  const days = between(map, jan, today);
  const worked = sumWorked(days);
  const v0 = days.reduce((a, d) => a + d.v0Us, 0);
  const validated = days.filter((d) => d.validated).length;
  const withTime = days.filter((d) => d.workedUs > 0 || d.unassignedUs > 0).length;

  // Weeks of the year up to today, Monday first.
  const weeks: { start: Date; worked: number; v0: number }[] = [];
  for (let w = mondayOf(jan); w <= today; w = addDays(w, 7)) {
    const from = w < jan ? jan : w;
    const list = between(map, from, addDays(w, 6));
    weeks.push({ start: w, worked: sumWorked(list), v0: list.reduce((a, d) => a + d.v0Us, 0) });
  }
  const last8 = weeks.slice(-8);
  const avgWeek = last8.reduce((a, w) => a + w.worked, 0) / Math.max(1, last8.length);
  const heavy = weeks.filter((w) => w.worked > HEAVY_WEEK_HOURS * HOUR_US);
  const heavyMonths = [...new Set(heavy.map((w) => MONTHS[addDays(w.start, 3).getMonth()]))];

  let cw = 0;
  let cv = 0;
  const cumWorked = [0];
  const cumV0 = [0];
  for (const w of weeks) {
    cw += w.worked / HOUR_US;
    cv += w.v0 / HOUR_US;
    cumWorked.push(cw);
    cumV0.push(cv);
  }
  const total53 = 53;
  const pad = (a: number[]) => [...a, ...Array<number | null>(Math.max(0, total53 + 1 - a.length)).fill(null)];
  const max = Math.max(10, Math.ceil(Math.max(cw, cv) * 1.1));

  const months = MONTHS.map((label, m) => ({
    label: label.charAt(0).toUpperCase(),
    parts: partsOf(between(map, new Date(year, m, 1), new Date(year, m + 1, 0)), projects),
  }));

  return (
    <>
      {head}
      <section className="kpis" aria-label={`Chiffres ${year}`}>
        <div className="glass kpi glow-violet">
          <div className="planet" aria-hidden="true" />
          <span className="kpi-label">Travaillé en {year}</span>
          <strong>{hm(worked) === "—" ? "0 h 00" : hm(worked)}</strong>
          <span className="kpi-sub">{v0 > 0 ? `+ ${hm(v0)} d'historique v0 sans projet` : "depuis le 1er janvier"}</span>
        </div>
        <div className="glass kpi glow-cyan">
          <span className="kpi-label">Moyenne par semaine</span>
          <strong>{hm(avgWeek) === "—" ? "0 h 00" : hm(avgWeek)}</strong>
          <span className="kpi-sub">sur les {last8.length} dernières semaines</span>
        </div>
        <div className="glass kpi">
          <span className="kpi-label">Jours validés</span>
          <strong>{validated}</strong>
          <span className="kpi-sub">sur {withTime} jours avec du temps mesuré</span>
        </div>
        <div className="glass kpi">
          <span className="kpi-label">Semaines chargées</span>
          <strong>{heavy.length}</strong>
          <span className="kpi-sub">
            {heavy.length ? `au-dessus de ${HEAVY_WEEK_HOURS} h · ${heavyMonths.join(", ")}` : `aucune au-dessus de ${HEAVY_WEEK_HOURS} h`}
          </span>
        </div>
      </section>

      <section className="glass card">
        <div className="page-head" style={{ alignItems: "center", paddingTop: 0 }}>
          <h2>Régularité — temps travaillé par jour</h2>
          <span className="hint">Survole un jour pour voir ses heures</span>
        </div>
        <YearHeatmap year={year} days={map} cell={13} />
        <HeatLegend />
      </section>

      <div className="row">
        <section className="glass card wide">
          <h2>Évolution cumulée</h2>
          <LineChart
            ariaLabel={`Cumul des heures travaillées en ${year}`}
            series={[
              { points: pad(cumWorked), color: "#a78bfa", area: true, glow: true },
              ...(cv > 0 ? [{ points: pad(cumV0), color: V0_COLOR, dashed: true }] : []),
            ]}
            labels={[
              { at: 2, text: "janv." },
              { at: 15, text: "avr." },
              { at: 28, text: "juil." },
              { at: 41, text: "oct." },
            ]}
            max={max}
            unit={(v) => `${Math.round(v)} h`}
            marker={weeks.length}
          />
          <div className="series-legend">
            <span style={{ color: "#a78bfa" }}>
              <i className="line" />
              <span style={{ color: "#d6d0f2" }}>Travaillé</span>
            </span>
            {cv > 0 && (
              <span style={{ color: V0_COLOR }}>
                <i className="line dashed" />
                <span style={{ color: "#d6d0f2" }}>Activité v0, sans projet</span>
              </span>
            )}
          </div>
          <p className="hint">
            Pas d'objectif annuel pour l'instant : il viendra avec les règles de facturation (étape 7).
          </p>
        </section>
        <section className="glass card narrow">
          <h2>Heures par mois</h2>
          <StackedBars stacks={months} dense />
          <ProjectLegend projects={projects} v0={v0 > 0} />
        </section>
      </div>

      <section className="glass signal">
        <svg width="22" height="22" viewBox="0 0 24 24" aria-hidden="true">
          <path d="M3 12h4l3-8 4 16 3-8h4" fill="none" stroke="#67e8f9" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
        <p>
          {heavy.length
            ? `Charge : ${heavy.length} semaine${heavy.length > 1 ? "s" : ""} au-dessus de ${HEAVY_WEEK_HOURS} h cette année (${heavyMonths.join(", ")}). C'est un constat, pas un objectif ni un reproche.`
            : `Charge : aucune semaine au-dessus de ${HEAVY_WEEK_HOURS} h cette année.`}
        </p>
        <span className="hint">Pas de records ni de score : l'historique sert à facturer et à se souvenir.</span>
      </section>
    </>
  );
}
