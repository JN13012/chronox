import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  DayRhythm,
  Project,
  Review,
  ReviewItem,
  Target,
  acceptSuggestions,
  addManualEntry,
  assignItem,
  createProject,
  deleteManualEntry,
  getDailyReport,
  getReview,
  saveDailyReport,
  reopenDay,
  validateDay,
} from "./api";
import { HeatLegend, YearHeatmap, addDays, between, byDay, hm, mondayOf, parseDay, sumWorked } from "./charts";
import { formatDuration, formatHourMinute, localDay } from "./format";

const REFRESH_MS = 30_000;
const PAUSE_COLOR = "#8B87AE";

function shiftDay(day: string, delta: number): string {
  const [y, m, d] = day.split("-").map(Number);
  return localDay(new Date(y, m - 1, d + delta));
}

function dayTitle(day: string): string {
  const [y, m, d] = day.split("-").map(Number);
  const text = new Date(y, m - 1, d).toLocaleDateString("fr-FR", { weekday: "long", day: "numeric", month: "long" });
  return text.charAt(0).toUpperCase() + text.slice(1);
}

const hours = (us: number) => (us / 3_600_000_000).toFixed(2).replace(".", ",");
const sameTarget = (a: Target | null, b: Target | null) =>
  !!a && !!b && a.type === b.type && (a.type === "pause" || (b.type === "project" && a.id === b.id));
const itemKey = (i: ReviewItem) => `${i.kind}:${i.startUtcMs}`;
const plural = (n: number, word: string) => `${n} ${word}${n > 1 ? "s" : ""}`;

interface Props {
  onError: (e: string | null) => void;
  onManageProjects: () => void;
  onShowRhythm: () => void;
  onRemaining: (n: number) => void;
  onChanged: () => void;
  rhythm: DayRhythm[] | null;
}

export default function EveningReview(props: Props) {
  const { onError, onManageProjects, onShowRhythm, onRemaining, onChanged, rhythm } = props;
  const [day, setDay] = useState(localDay());
  const [review, setReview] = useState<Review | null>(null);
  const [busy, setBusy] = useState(false);
  const [editing, setEditing] = useState<string | null>(null);
  const [creating, setCreating] = useState<string | null>(null);
  const [triage, setTriage] = useState(false);
  const queue = useRef<Promise<void>>(Promise.resolve());
  const isToday = day === localDay();

  const run = useCallback(
    async (action: () => Promise<Review>, changes = true) => {
      setBusy(true);
      try {
        setReview(await action());
        onError(null);
        if (changes) onChanged();
      } catch (e) {
        onError(String(e));
      } finally {
        setBusy(false);
      }
    },
    [onError, onChanged],
  );

  useEffect(() => {
    setEditing(null);
    setCreating(null);
    setTriage(false);
    run(() => getReview(day), false);
  }, [day, run]);

  // Today keeps growing; refresh unless the user is typing or classifying.
  useEffect(() => {
    if (!isToday || creating || triage) return;
    const id = window.setInterval(() => getReview(day).then(setReview, (e) => onError(String(e))), REFRESH_MS);
    return () => window.clearInterval(id);
  }, [day, isToday, creating, triage, onError]);

  useEffect(() => {
    if (review && review.day === localDay()) onRemaining(review.validatedUtcMs === null ? review.remaining : 0);
  }, [review, onRemaining]);

  const projects = useMemo(() => review?.totals.map((t) => t.project) ?? [], [review]);

  const assign = (item: ReviewItem, target: Target) => {
    setEditing(null);
    setCreating(null);
    run(() => assignItem(day, item, target));
  };

  const createAndAssign = async (item: ReviewItem, name: string) => {
    setBusy(true);
    try {
      const p = await createProject(name);
      setCreating(null);
      setEditing(null);
      setReview(await assignItem(day, item, { type: "project", id: p.id }));
      onError(null);
      onChanged();
    } catch (e) {
      onError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const head = (
    <header className="page-head">
      <div>
        <nav className="day-nav eyebrow" aria-label="Changer de jour">
          <button className="ghost" onClick={() => setDay(shiftDay(day, -1))} aria-label="Jour précédent">
            ‹
          </button>
          <span>{dayTitle(day)}</span>
          <button className="ghost" onClick={() => setDay(shiftDay(day, 1))} disabled={isToday} aria-label="Jour suivant">
            ›
          </button>
          {!isToday && (
            <button className="ghost" onClick={() => setDay(localDay())}>
              Aujourd'hui
            </button>
          )}
        </nav>
        <h1>{isToday ? "Ta journée" : dayTitle(day)}</h1>
      </div>
    </header>
  );

  if (!review) return head;

  const r = review;
  const active = r.items.filter((i) => i.kind === "active");
  const absences = r.items.filter((i) => i.kind === "absence");
  const pending = r.items.filter((i) => !i.assigned && i.suggestion).length;
  const attributedPct = r.activeUs > 0 ? Math.round(((r.activeUs - r.unassignedUs) / r.activeUs) * 100) : 0;
  const empty = r.bands.length === 0;
  const validated = r.validatedUtcMs !== null;
  const worked = r.totals.reduce((a, t) => a + t.totalUs, 0);

  return (
    <>
      {head}
      <WorkedCards day={day} workedUs={worked} unassignedUs={r.unassignedUs} rhythm={rhythm} />
      <p className="note">
        Temps travaillé = temps attribué à un projet + temps ajouté à la main, sans les pauses ni le temps privé.
      </p>

      {empty ? (
        <section className="glass card">
          <p className="empty">Aucune mesure enregistrée pour ce jour.</p>
        </section>
      ) : (
        <div className="day-grid">
          <div className="day-main">
            <section className="glass tonight" aria-label="Revue du soir">
              <div className="tonight-head">
                <div className="tonight-title">
                  <Ring pct={attributedPct} />
                  <div>
                    <span className="kicker">{isToday ? "Ce soir" : "Revue du jour"}</span>
                    <strong>
                      {validated
                        ? `Journée validée à ${formatHourMinute(r.validatedUtcMs!)}`
                        : r.remaining > 0
                          ? `${plural(r.remaining, "plage")} à classer`
                          : "Tout est classé"}
                    </strong>
                    <p>
                      {validated
                        ? "Feuille de temps et daily report prêts plus bas."
                        : "Le reste a été reconnu par tes mots-clés, dossiers et sites."}
                    </p>
                  </div>
                </div>
                {validated ? (
                  <div className="actions">
                    <button disabled={busy} onClick={() => run(() => reopenDay(day))}>
                      Rouvrir la journée
                    </button>
                  </div>
                ) : (
                  <div className="actions">
                    {pending > 0 && (
                      <button disabled={busy} onClick={() => run(() => acceptSuggestions(day))}>
                        Accepter {pending > 1 ? `les ${pending} suggestions` : "la suggestion"}
                      </button>
                    )}
                    {r.remaining > 0 && (
                      <button className="primary" disabled={busy} onClick={() => setTriage(true)}>
                        Classer {r.remaining > 1 ? `les ${r.remaining} plages` : "la plage"}
                      </button>
                    )}
                    <button
                      className={r.remaining === 0 ? "primary" : undefined}
                      disabled={busy}
                      onClick={() => run(() => validateDay(day))}
                    >
                      Valider la journée
                    </button>
                  </div>
                )}
              </div>
              <Frieze review={r} projects={projects} />
            </section>

            {validated ? (
              <>
                <TimeSheet review={r} />
                <DailyReportCard day={day} onError={onError} />
              </>
            ) : (
              <>
                {projects.length === 0 && (
                  <p className="hint-box">
                    Aucun projet déclaré. Crée-le pendant le classement avec « + Nouveau projet » : son nom sert de
                    premier mot-clé, et les fenêtres dont le titre le contient seront attribuées d'office.
                  </p>
                )}
                <section className="glass card">
                  <ManualTime
                    review={r}
                    projects={projects}
                    busy={busy}
                    onAdd={(start, end, projectId) => run(() => addManualEntry(day, start, end, projectId))}
                    onDelete={(id) => run(() => deleteManualEntry(day, id))}
                  />
                </section>
                <details className="glass card details">
                  <summary>
                    Détail des plages
                    <span className="hint">
                      {active.length + absences.length} plages · changer une attribution déjà faite
                    </span>
                  </summary>
                  <ItemGroup
                    title="Temps actif"
                    sub="regroupé par plage"
                    items={active}
                    projects={projects}
                    busy={busy}
                    editing={editing}
                    creating={creating}
                    onEdit={setEditing}
                    onCreating={setCreating}
                    onAssign={assign}
                    onCreate={createAndAssign}
                  />
                  <ItemGroup
                    title="Absences de 10 min ou plus"
                    sub="réunion, appel ou pause ?"
                    items={absences}
                    projects={projects}
                    busy={busy}
                    editing={editing}
                    creating={creating}
                    onEdit={setEditing}
                    onCreating={setCreating}
                    onAssign={assign}
                    onCreate={createAndAssign}
                  />
                </details>
              </>
            )}
          </div>
          <div className="day-side">
            <Totals review={r} onManageProjects={onManageProjects} />
          </div>
        </div>
      )}

      <YearCard rhythm={rhythm} onShowRhythm={onShowRhythm} />

      {triage && !validated && (
        <TriageDialog
          review={r}
          projects={projects}
          busy={busy}
          onAssign={(item, target) => {
            // Quick picks are saved one after the other, in the order made.
            queue.current = queue.current.then(() => run(() => assignItem(day, item, target)));
          }}
          onCreate={createAndAssign}
          onValidate={() => {
            setTriage(false);
            queue.current = queue.current.then(() => run(() => validateDay(day)));
          }}
          onClose={() => setTriage(false)}
        />
      )}
    </>
  );
}

function Ring({ pct }: { pct: number }) {
  const c = 2 * Math.PI * 36;
  return (
    <svg width="88" height="88" viewBox="0 0 92 92" role="img" aria-label={`${pct} % du temps actif attribué à un projet`}>
      <defs>
        <linearGradient id="ringG" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#a78bfa" />
          <stop offset="1" stopColor="#67e8f9" />
        </linearGradient>
      </defs>
      <circle cx="46" cy="46" r="36" fill="none" stroke="rgba(255,255,255,0.1)" strokeWidth="8" />
      <circle
        cx="46"
        cy="46"
        r="36"
        fill="none"
        stroke="url(#ringG)"
        strokeWidth="8"
        strokeLinecap="round"
        strokeDasharray={`${((c * pct) / 100).toFixed(1)} 999`}
        transform="rotate(-90 46 46)"
        style={{ filter: "drop-shadow(0 0 5px rgba(103,232,249,0.6))" }}
      />
      <text x="46" y="52" textAnchor="middle" fill="#f1eeff" fontSize="18" fontWeight="600" fontFamily="Bahnschrift, sans-serif">
        {pct} %
      </text>
    </svg>
  );
}

/** Worked time of the shown day, its week, month and year. The shown day uses the live review. */
function WorkedCards(props: { day: string; workedUs: number; unassignedUs: number; rhythm: DayRhythm[] | null }) {
  const { day, workedUs, unassignedUs, rhythm } = props;
  const date = parseDay(day);
  const map = useMemo(() => byDay(rhythm ?? []), [rhythm]);
  const others = (days: DayRhythm[]) => sumWorked(days.filter((d) => d.day !== day)) + workedUs;
  const week = between(map, mondayOf(date), addDays(mondayOf(date), 6));
  const month = between(map, new Date(date.getFullYear(), date.getMonth(), 1), new Date(date.getFullYear(), date.getMonth() + 1, 0));
  const year = between(map, new Date(date.getFullYear(), 0, 1), new Date(date.getFullYear(), 11, 31));
  const weekUs = others(week);
  const monthUs = others(month);
  const yearUs = others(year);
  const workedDays = (days: DayRhythm[]) => days.filter((d) => d.workedUs > 0 || d.day === day).length || 1;
  const validatedIn = week.filter((d) => d.validated).length;
  const v0Year = year.reduce((a, d) => a + d.v0Us, 0);
  const monthName = date.toLocaleDateString("fr-FR", { month: "long" });
  const isToday = day === localDay();
  const loading = rhythm === null;
  return (
    <section className="kpis" aria-label="Temps travaillé">
      <div className="glass kpi glow-violet">
        <div className="planet" aria-hidden="true" />
        <span className="kpi-label">{isToday ? "Aujourd'hui" : "Ce jour-là"}</span>
        <strong>{hm(workedUs) === "—" ? "0 h 00" : hm(workedUs)}</strong>
        <span className="kpi-sub">{unassignedUs > 0 ? `+ ${hm(unassignedUs)} encore à classer` : "tout est attribué"}</span>
      </div>
      <div className="glass kpi glow-cyan">
        <span className="kpi-label">Cette semaine</span>
        <strong>{loading ? "…" : hm(weekUs)}</strong>
        <span className="kpi-sub">
          {validatedIn} jour{validatedIn > 1 ? "s" : ""} validé{validatedIn > 1 ? "s" : ""} sur {week.length || 1}
        </span>
      </div>
      <div className="glass kpi">
        <span className="kpi-label">{monthName.charAt(0).toUpperCase() + monthName.slice(1)}</span>
        <strong>{loading ? "…" : hm(monthUs)}</strong>
        <span className="kpi-sub">moyenne {hm(monthUs / workedDays(month))} par jour travaillé</span>
      </div>
      <div className="glass kpi">
        <span className="kpi-label">{date.getFullYear()}</span>
        <strong>{loading ? "…" : hm(yearUs)}</strong>
        <span className="kpi-sub">{v0Year > 0 ? `+ ${hm(v0Year)} d'historique v0 sans projet` : "depuis le 1er janvier"}</span>
      </div>
    </section>
  );
}

function YearCard({ rhythm, onShowRhythm }: { rhythm: DayRhythm[] | null; onShowRhythm: () => void }) {
  const map = useMemo(() => byDay(rhythm ?? []), [rhythm]);
  const year = new Date().getFullYear();
  return (
    <section className="glass card" aria-label={`Rythme ${year}`}>
      <div className="page-head" style={{ alignItems: "center", paddingTop: 0 }}>
        <h2>Rythme {year}</h2>
        <button className="ghost" onClick={onShowRhythm}>
          Voir le rythme de l'année ›
        </button>
      </div>
      {rhythm === null ? <p className="hint">Chargement de l'historique…</p> : <YearHeatmap year={year} days={map} cell={12} />}
      <HeatLegend />
    </section>
  );
}

/** One range at a time, the suggestion first; digits pick, Escape closes. */
function TriageDialog(props: {
  review: Review;
  projects: Project[];
  busy: boolean;
  onAssign: (item: ReviewItem, target: Target) => void;
  onCreate: (item: ReviewItem, name: string) => void;
  onValidate: () => void;
  onClose: () => void;
}) {
  const { review, projects, busy, onAssign, onCreate, onValidate, onClose } = props;
  // The queue is fixed when the dialog opens, so choices do not reorder it.
  const [queue] = useState(() => review.items.filter((i) => !i.assigned).map(itemKey));
  const [index, setIndex] = useState(0);
  const [naming, setNaming] = useState(false);
  const [name, setName] = useState("");
  const dialogRef = useRef<HTMLElement>(null);

  const done = index >= queue.length;
  const item = done ? undefined : review.items.find((i) => itemKey(i) === queue[index]);
  const suggested = item?.suggestion?.target ?? null;

  const choices: { target: Target; label: string; color: string }[] = item
    ? projects.map((p) => ({ target: { type: "project", id: p.id } as Target, label: p.name, color: p.color }))
    : [];
  if (item?.kind === "absence") choices.push({ target: { type: "pause" }, label: "Pause", color: PAUSE_COLOR });
  choices.sort((a, b) => Number(sameTarget(b.target, suggested)) - Number(sameTarget(a.target, suggested)));

  const next = () => {
    setNaming(false);
    setName("");
    setIndex((i) => i + 1);
  };
  // Choices are saved in order by the core; the next range shows at once.
  const pick = (target: Target) => {
    if (!item) return;
    onAssign(item, target);
    next();
  };

  useEffect(() => {
    dialogRef.current?.querySelector<HTMLElement>(".choice, .primary")?.focus();
  }, [index]);

  // Keys work wherever the focus is while the dialog is open.
  const keys = useRef<(e: KeyboardEvent) => void>(() => {});
  keys.current = (e: KeyboardEvent) => {
    if (e.key === "Escape") {
      e.preventDefault();
      onClose();
      return;
    }
    if (naming || !item || e.ctrlKey || e.altKey || e.metaKey) return;
    const n = Number(e.key);
    if (Number.isInteger(n) && n >= 1 && n <= Math.min(9, choices.length)) {
      e.preventDefault();
      pick(choices[n - 1].target);
    }
  };
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => keys.current(e);
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const range = item ? `${formatHourMinute(item.startUtcMs)} – ${formatHourMinute(item.endUtcMs)}` : "";
  const left = review.items.filter((i) => !i.assigned).length;

  return (
    <div className="overlay" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <section
        ref={dialogRef}
        className="glass dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="triage-title"
      >
        <div className="dialog-head">
          <div>
            <span className="kicker">Classer ta journée</span>
            <strong id="triage-title">
              {done ? (left > 0 ? `${plural(left, "plage")} laissée${left > 1 ? "s" : ""} pour plus tard` : "Tout est classé") : `Plage ${index + 1} sur ${queue.length}`}
            </strong>
          </div>
          <button className="icon-button" onClick={onClose} aria-label="Fermer">
            <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M6 6l12 12M18 6L6 18" stroke="currentColor" strokeWidth="2" strokeLinecap="round" />
            </svg>
          </button>
        </div>
        <div className="progress" aria-hidden="true">
          {queue.map((k, i) => (
            <span key={k} className={i === index ? "current" : i < index ? "done" : ""} />
          ))}
        </div>
        <Frieze review={review} projects={projects} current={item} compact />

        {!done && !item && (
          <>
            <p className="hint">Cette plage a changé depuis l'ouverture (la mesure continue). Passe à la suivante.</p>
            <div className="dialog-foot">
              <span />
              <button onClick={next}>Suivante ›</button>
            </div>
          </>
        )}

        {item && (
          <>
            <div className="triage-range">
              <strong>
                {range} <span>· {formatDuration(item.durationUs)}</span>
              </strong>
              <p>{item.hint}</p>
              {item.suggestion && (
                <p className="reason">
                  Suggestion : {item.suggestion.reason}
                </p>
              )}
            </div>
            {choices.length === 0 && !naming && (
              <p className="hint">Aucun projet pour l'instant : crée le premier ci-dessous.</p>
            )}
            <div className="choices">
              {choices.map((c, i) => {
                const sug = sameTarget(c.target, suggested);
                const sel = sameTarget(c.target, item.assigned);
                return (
                  <button
                    key={c.target.type === "project" ? c.target.id : "pause"}
                    className={`choice${sug ? " suggested" : ""}${sel ? " selected" : ""}`}
                    aria-pressed={sel}
                    onClick={() => pick(c.target)}
                  >
                    <span className="dot" style={{ background: c.color, boxShadow: `0 0 8px ${c.color}` }} />
                    <span className="choice-label">
                      <span>{c.label}</span>
                      {sug && <small>Suggéré</small>}
                    </span>
                    {i < 9 && <kbd>{i + 1}</kbd>}
                  </button>
                );
              })}
              {!naming && (
                <button className="choice new" disabled={busy} onClick={() => setNaming(true)}>
                  + Nouveau projet
                </button>
              )}
            </div>
            {naming && (
              <div className="create">
                <label htmlFor="triage-new">Nom du projet</label>
                <input
                  id="triage-new"
                  autoFocus
                  value={name}
                  maxLength={60}
                  placeholder="ex. Client Beta"
                  onChange={(e) => setName(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" && name.trim()) {
                      onCreate(item, name.trim());
                      next();
                    }
                  }}
                />
                <button
                  className="primary"
                  disabled={busy || !name.trim()}
                  onClick={() => {
                    onCreate(item, name.trim());
                    next();
                  }}
                >
                  Créer et attribuer
                </button>
                <button className="link" onClick={() => setNaming(false)}>
                  Annuler
                </button>
              </div>
            )}
            <div className="dialog-foot">
              <button className="ghost" disabled={index === 0} onClick={() => setIndex((i) => Math.max(0, i - 1))}>
                ‹ Précédente
              </button>
              <span>Choisir un projet passe à la suivante · touches 1 à {Math.min(9, Math.max(1, choices.length))} · Échap pour fermer</span>
              <button className="ghost" onClick={next}>
                Plus tard ›
              </button>
            </div>
          </>
        )}

        {done && (
          <>
            <p>
              {left > 0
                ? "Tu peux valider quand même : le temps non classé restera « non attribué »."
                : "Voici ta journée par projet. Une fois validée, la feuille de temps et le daily report sont prêts."}
            </p>
            <div className="card" style={{ padding: 0 }}>
              {review.totals
                .filter((t) => t.totalUs > 0)
                .map((t) => (
                  <div key={t.project.id} className="total-row">
                    <div>
                      <span>
                        <i className="dot" style={{ background: t.project.color }} />
                        {t.project.name}
                      </span>
                      <strong>{formatDuration(t.totalUs)}</strong>
                    </div>
                  </div>
                ))}
            </div>
            <div className="actions" style={{ justifyContent: "flex-end" }}>
              <button onClick={() => setIndex(0)}>Revoir les plages</button>
              <button className="primary" disabled={busy} onClick={onValidate}>
                Valider la journée
              </button>
            </div>
          </>
        )}
      </section>
    </div>
  );
}

function Frieze(props: { review: Review; projects: Project[]; current?: ReviewItem; compact?: boolean }) {
  const { review, projects, current, compact } = props;
  if (review.bands.length === 0) return null;
  const first = review.bands[0].startUtcMs;
  const last = review.bands.reduce((m, b) => Math.max(m, b.endUtcMs), first);
  const startHour = new Date(first);
  startHour.setMinutes(0, 0, 0);
  const endHour = new Date(last);
  if (endHour.getMinutes() || endHour.getSeconds()) endHour.setHours(endHour.getHours() + 1, 0, 0, 0);
  const from = startHour.getTime();
  const to = Math.max(endHour.getTime(), from + 3_600_000);
  const pct = (t: number) => ((t - from) / (to - from)) * 100;
  const color = (id: number | null) => projects.find((p) => p.id === id)?.color ?? "#888";
  const ticks: number[] = [];
  for (let t = from; t <= to; t += 3_600_000) ticks.push(t);
  const step = ticks.length > 13 ? 2 : 1;
  const isCurrent = (s: number, e: number) => !!current && s < current.endUtcMs && e > current.startUtcMs;
  return (
    <section className="frieze" aria-label="Frise de la journée">
      <div className="track">
        {review.bands.map((b, i) => (
          <span
            key={i}
            className={`band band-${b.kind}${isCurrent(b.startUtcMs, b.endUtcMs) ? " current" : ""}`}
            style={{
              left: `${pct(b.startUtcMs)}%`,
              width: `${Math.max(pct(b.endUtcMs) - pct(b.startUtcMs), 0.15)}%`,
              ...(b.kind === "project" ? { background: color(b.projectId) } : {}),
              ...(b.kind === "manual"
                ? { background: `repeating-linear-gradient(45deg, ${color(b.projectId)} 0 4px, transparent 4px 7px)` }
                : {}),
              ...(current && !isCurrent(b.startUtcMs, b.endUtcMs) ? { opacity: 0.5 } : {}),
            }}
            title={`${formatHourMinute(b.startUtcMs)} – ${formatHourMinute(b.endUtcMs)}`}
          />
        ))}
      </div>
      <div className="hours">
        {ticks.map((t, i) =>
          i % step === 0 ? (
            <span key={t} style={{ left: `${pct(t)}%` }}>
              {new Date(t).getHours()} h
            </span>
          ) : null,
        )}
      </div>
      {!compact && (
        <div className="legend">
          <span>
            <i className="band-todo" /> Actif, à classer
          </span>
          <span>
            <i className="band-absence" /> Absence
          </span>
          <span>
            <i className="band-pause" /> Pause
          </span>
          <span>
            <i className="band-private" /> Temps privé
          </span>
          <span>
            <i className="band-manual-legend" /> Ajouté à la main
          </span>
        </div>
      )}
    </section>
  );
}

interface GroupProps {
  title: string;
  sub: string;
  items: ReviewItem[];
  projects: Project[];
  busy: boolean;
  editing: string | null;
  creating: string | null;
  onEdit: (key: string | null) => void;
  onCreating: (key: string | null) => void;
  onAssign: (item: ReviewItem, target: Target) => void;
  onCreate: (item: ReviewItem, name: string) => void;
}

function ItemGroup(props: GroupProps) {
  const { title, sub, items } = props;
  if (items.length === 0) return null;
  const left = items.filter((i) => !i.assigned).length;
  return (
    <section className="item-group">
      <h3>
        {title}
        <span>
          {left} à classer sur {items.length} · {sub}
        </span>
      </h3>
      {items.map((item) => (
        <ItemCard key={itemKey(item)} item={item} {...props} />
      ))}
    </section>
  );
}

function ItemCard(props: GroupProps & { item: ReviewItem }) {
  const { item, projects, busy, editing, creating, onEdit, onCreating, onAssign, onCreate } = props;
  const key = itemKey(item);
  const [name, setName] = useState("");
  const open = !item.assigned || editing === key;
  const chosen =
    item.assigned?.type === "pause"
      ? { name: "Pause", color: PAUSE_COLOR }
      : projects.find((p) => item.assigned?.type === "project" && p.id === item.assigned.id);
  const suggested = item.assigned ? null : (item.suggestion?.target ?? null);

  const options: { target: Target; label: string; color: string }[] = projects.map((p) => ({
    target: { type: "project", id: p.id },
    label: p.name,
    color: p.color,
  }));
  if (item.kind === "absence") options.push({ target: { type: "pause" }, label: "Pause", color: PAUSE_COLOR });
  options.sort((a, b) => Number(sameTarget(b.target, suggested)) - Number(sameTarget(a.target, suggested)));

  const submit = () => name.trim() && onCreate(item, name.trim());

  return (
    <div className={open ? "item open" : "item done"}>
      <div className="item-head">
        <span className="range">
          {formatHourMinute(item.startUtcMs)} – {formatHourMinute(item.endUtcMs)}
        </span>
        <span className="dur">{formatDuration(item.durationUs)}</span>
        <span className="hint">{item.hint}</span>
        {!open && chosen && (
          <span className="chosen">
            <i style={{ background: chosen.color }} />
            {chosen.name}
            <button className="link" onClick={() => onEdit(key)}>
              Changer
            </button>
          </span>
        )}
      </div>
      {open && (
        <div className="item-body">
          {suggested && item.suggestion && <div className="reason">Suggestion : {item.suggestion.reason}</div>}
          <div className="options">
            {options.map((o) => {
              const sel = sameTarget(o.target, item.assigned);
              const sug = sameTarget(o.target, suggested);
              return (
                <button
                  key={o.target.type === "project" ? o.target.id : "pause"}
                  className={`option${sel ? " selected" : ""}${sug ? " suggested" : ""}`}
                  disabled={busy}
                  aria-pressed={sel}
                  onClick={() => onAssign(item, o.target)}
                >
                  <i style={{ background: o.color }} />
                  {o.label}
                  {sug && " · suggéré"}
                </button>
              );
            })}
            <button
              className="option new"
              disabled={busy}
              onClick={() => {
                setName("");
                onCreating(creating === key ? null : key);
              }}
            >
              + Nouveau projet
            </button>
            {item.assigned && (
              <button className="link" onClick={() => onEdit(null)}>
                Annuler
              </button>
            )}
          </div>
          {creating === key && (
            <div className="create">
              <label htmlFor={`np-${key}`}>Nom du projet</label>
              <input
                id={`np-${key}`}
                autoFocus
                value={name}
                maxLength={60}
                placeholder="ex. Client Beta"
                onChange={(e) => setName(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") submit();
                  if (e.key === "Escape") onCreating(null);
                }}
              />
              <button className="primary" disabled={busy || !name.trim()} onClick={submit}>
                Créer et attribuer
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}

function Totals({ review, onManageProjects }: { review: Review; onManageProjects: () => void }) {
  const shown = review.totals.filter((t) => t.totalUs > 0);
  const max = Math.max(1, ...shown.map((t) => t.totalUs));
  return (
    <aside className="glass card">
      <h2>Par projet</h2>
      {shown.length === 0 && <p className="hint">Rien d'attribué pour l'instant.</p>}
      {shown.map((t) => (
        <div key={t.project.id} className="total-row">
          <div>
            <span>
              <i className="dot" style={{ background: t.project.color, boxShadow: `0 0 8px ${t.project.color}` }} />
              {t.project.name}
            </span>
            <strong>{formatDuration(t.totalUs)}</strong>
          </div>
          <div className="bar">
            <span
              style={{
                width: `${(t.totalUs / max) * 100}%`,
                background: t.project.color,
                boxShadow: `0 0 10px ${t.project.color}`,
              }}
            />
          </div>
        </div>
      ))}
      <dl>
        <dt>Non attribué</dt>
        <dd>{formatDuration(review.unassignedUs)}</dd>
        <dt>Ajouté à la main</dt>
        <dd>{formatDuration(review.manualUs)}</dd>
        <dt>Pauses</dt>
        <dd>{formatDuration(review.pauseUs)}</dd>
        <dt>Temps privé (non détaillé)</dt>
        <dd>{formatDuration(review.privateUs)}</dd>
      </dl>
      <p className="hint">
        Le temps reconnu par les mots-clés d'un projet est attribué d'office. Seul ce qui reste ambigu est à classer.
      </p>
      <button className="link" style={{ alignSelf: "flex-start" }} onClick={onManageProjects}>
        Gérer les projets : mots-clés, dossiers, sites
      </button>
    </aside>
  );
}

function TimeSheet({ review }: { review: Review }) {
  const rows = review.totals.filter((t) => t.totalUs > 0);
  return (
    <section className="glass card sheet">
      <h2>Feuille de temps</h2>
      <table>
        <thead>
          <tr>
            <th>Projet</th>
            <th className="num">Durée</th>
            <th className="num">Heures</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((t) => (
            <tr key={t.project.id}>
              <td>
                <i style={{ background: t.project.color }} />
                {t.project.name}
              </td>
              <td className="num">{formatDuration(t.totalUs)}</td>
              <td className="num">{hours(t.totalUs)}</td>
            </tr>
          ))}
          {review.unassignedUs > 0 && (
            <tr className="muted">
              <td>Non attribué</td>
              <td className="num">{formatDuration(review.unassignedUs)}</td>
              <td className="num">{hours(review.unassignedUs)}</td>
            </tr>
          )}
        </tbody>
      </table>
      <p className="hint">
        Les totaux suivent la mesure : si Chronox capte encore du temps ce jour-là, rouvre la journée pour le classer.
      </p>
    </section>
  );
}

/** Local time "HH:MM" on `day` as UTC milliseconds. */
function atTime(day: string, hhmm: string): number | null {
  const [y, m, d] = day.split("-").map(Number);
  const [h, mi] = hhmm.split(":").map(Number);
  if ([h, mi].some((n) => Number.isNaN(n))) return null;
  return new Date(y, m - 1, d, h, mi).getTime();
}

function ManualTime(props: {
  review: Review;
  projects: Project[];
  busy: boolean;
  onAdd: (start: number, end: number, projectId: number) => void;
  onDelete: (id: number) => void;
}) {
  const { review, projects, busy, onAdd, onDelete } = props;
  const [open, setOpen] = useState(false);
  const [projectId, setProjectId] = useState<number | "">("");
  const [start, setStart] = useState("");
  const [end, setEnd] = useState("");
  const name = (id: number) => projects.find((p) => p.id === id);
  const s = start ? atTime(review.day, start) : null;
  const e = end ? atTime(review.day, end) : null;
  const ready = projectId !== "" && s !== null && e !== null && e > s;

  return (
    <section className="item-group">
      <h3>
        Temps hors ordinateur
        <span>réunion en salle, téléphone, déplacement</span>
      </h3>
      {review.manual.map((m) => {
        const p = name(m.projectId);
        return (
          <div key={m.id} className="item done">
            <div className="item-head">
              <span className="range">
                {formatHourMinute(m.startUtcMs)} – {formatHourMinute(m.endUtcMs)}
              </span>
              <span className="dur">{formatDuration((m.endUtcMs - m.startUtcMs) * 1000)}</span>
              <span className="hint">Ajouté à la main</span>
              <span className="chosen">
                <i style={{ background: p?.color ?? "#888" }} />
                {p?.name ?? "?"}
                <button className="link" disabled={busy} onClick={() => onDelete(m.id)}>
                  Supprimer
                </button>
              </span>
            </div>
          </div>
        );
      })}
      {projects.length === 0 ? (
        <p className="hint">Crée d'abord un projet, pendant le classement ou dans Projets.</p>
      ) : !open ? (
        <div>
          <button className="option new" onClick={() => setOpen(true)}>
            + Ajouter du temps
          </button>
        </div>
      ) : (
        <div className="item open manual-form">
          <label>
            Projet
            <select value={projectId} onChange={(ev) => setProjectId(ev.target.value ? Number(ev.target.value) : "")}>
              <option value="">Choisir…</option>
              {projects.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
          </label>
          <label>
            De
            <input type="time" value={start} onChange={(ev) => setStart(ev.target.value)} />
          </label>
          <label>
            à
            <input type="time" value={end} onChange={(ev) => setEnd(ev.target.value)} />
          </label>
          <button
            className="primary"
            disabled={busy || !ready}
            onClick={() => {
              if (s === null || e === null || typeof projectId !== "number") return;
              onAdd(s, e, projectId);
              setOpen(false);
              setStart("");
              setEnd("");
            }}
          >
            Ajouter
          </button>
          <button className="link" onClick={() => setOpen(false)}>
            Annuler
          </button>
        </div>
      )}
    </section>
  );
}

function DailyReportCard({ day, onError }: { day: string; onError: (e: string | null) => void }) {
  const [draft, setDraft] = useState<string | null>(null);
  const [text, setText] = useState("");
  const [saved, setSaved] = useState<string | null>(null);
  const [notes, setNotes] = useState<string[]>([]);
  const [status, setStatus] = useState("");

  useEffect(() => {
    setDraft(null);
    getDailyReport(day).then(
      (r) => {
        setDraft(r.draft);
        setSaved(r.saved);
        setText(r.saved ?? r.draft);
        setNotes(r.notes);
        setStatus("");
      },
      (e) => onError(String(e)),
    );
  }, [day, onError]);

  if (draft === null) return <p className="hint">Préparation du daily report…</p>;

  const save = async () => {
    try {
      await saveDailyReport(day, text);
      setSaved(text);
      setStatus("Enregistré");
    } catch (e) {
      onError(String(e));
    }
  };
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setStatus("Copié : colle-le dans Slack, Teams ou un e-mail");
    } catch (e) {
      onError(`Copie impossible : ${e}`);
    }
  };
  const dirty = text !== (saved ?? draft);

  return (
    <section className="glass card report">
      <h2>Daily report</h2>
      <p className="hint">
        Brouillon tiré de la feuille de temps, de tes commits dans les dossiers déclarés et des appels. Modifie-le
        librement : rien n'est envoyé, tu le copies où tu veux.
      </p>
      <label htmlFor={`report-${day}`} className="sr-only">
        Texte du daily report
      </label>
      <textarea
        id={`report-${day}`}
        value={text}
        rows={Math.min(24, Math.max(8, text.split("\n").length + 1))}
        onChange={(e) => {
          setText(e.target.value);
          setStatus("");
        }}
      />
      {notes.length > 0 && (
        <ul className="notes">
          {notes.map((n) => (
            <li key={n}>{n}</li>
          ))}
        </ul>
      )}
      <div className="actions">
        <button className="primary" onClick={copy}>
          Copier
        </button>
        <button disabled={!dirty} onClick={save}>
          Enregistrer
        </button>
        <button
          disabled={text === draft}
          onClick={() => {
            setText(draft);
            setStatus("Brouillon régénéré, pas encore enregistré");
          }}
        >
          Repartir du brouillon
        </button>
        {status && <span className="hint">{status}</span>}
        {!status && saved !== null && !dirty && <span className="hint">Version enregistrée</span>}
      </div>
    </section>
  );
}
