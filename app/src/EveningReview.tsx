import { useCallback, useEffect, useMemo, useState } from "react";
import {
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
  setProjectDetails,
  validateDay,
} from "./api";
import { formatDuration, formatHourMinute, localDay } from "./format";

const REFRESH_MS = 30_000;
const PAUSE_COLOR = "#A3A39B";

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

export default function EveningReview({ onError }: { onError: (e: string | null) => void }) {
  const [day, setDay] = useState(localDay());
  const [review, setReview] = useState<Review | null>(null);
  const [busy, setBusy] = useState(false);
  const [editing, setEditing] = useState<string | null>(null);
  const [creating, setCreating] = useState<string | null>(null);
  const isToday = day === localDay();

  const run = useCallback(
    async (action: () => Promise<Review>) => {
      setBusy(true);
      try {
        setReview(await action());
        onError(null);
      } catch (e) {
        onError(String(e));
      } finally {
        setBusy(false);
      }
    },
    [onError],
  );

  useEffect(() => {
    setEditing(null);
    setCreating(null);
    run(() => getReview(day));
  }, [day, run]);

  // Today keeps growing; refresh unless the user is typing a project name.
  useEffect(() => {
    if (!isToday || creating) return;
    const id = window.setInterval(() => getReview(day).then(setReview, (e) => onError(String(e))), REFRESH_MS);
    return () => window.clearInterval(id);
  }, [day, isToday, creating, onError]);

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
    } catch (e) {
      onError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const updateProject = async (p: ProjectDraft): Promise<boolean> => {
    try {
      await setProjectDetails(p.id, p.keywords, p.folders, p.sites);
      setReview(await getReview(day));
      onError(null);
      return true;
    } catch (e) {
      onError(String(e));
      return false;
    }
  };

  const nav = (
    <nav className="day-nav review-nav">
      <button onClick={() => setDay(shiftDay(day, -1))} aria-label="Jour précédent">
        ‹
      </button>
      <strong>{dayTitle(day)}</strong>
      <button onClick={() => setDay(shiftDay(day, 1))} disabled={isToday} aria-label="Jour suivant">
        ›
      </button>
      {!isToday && <button onClick={() => setDay(localDay())}>Aujourd'hui</button>}
    </nav>
  );

  if (!review) return nav;

  const r = review;
  const active = r.items.filter((i) => i.kind === "active");
  const absences = r.items.filter((i) => i.kind === "absence");
  const pending = r.items.filter((i) => !i.assigned && i.suggestion).length;
  const attributedPct = r.activeUs > 0 ? Math.round(((r.activeUs - r.unassignedUs) / r.activeUs) * 100) : 0;
  const empty = r.bands.length === 0;

  return (
    <div className="review">
      {nav}

      <section className="review-summary">
        <div className="figures">
          <div>
            <span className="label">Temps actif</span>
            <strong className="big">{formatDuration(r.activeUs)}</strong>
          </div>
          <div>
            <span className="label">Attribué</span>
            <strong>{attributedPct} %</strong>
          </div>
          <div>
            <span className="label">Reste à classer</span>
            <strong>{r.remaining === 0 ? "rien" : `${r.remaining} élément${r.remaining > 1 ? "s" : ""}`}</strong>
          </div>
        </div>
        {r.validatedUtcMs === null ? (
          <div className="actions">
            <button disabled={busy || pending === 0} onClick={() => run(() => acceptSuggestions(day))}>
              Accepter les suggestions{pending > 0 ? ` (${pending})` : ""}
            </button>
            <button className="primary" disabled={busy || empty} onClick={() => run(() => validateDay(day))}>
              Valider la journée
            </button>
          </div>
        ) : (
          <div className="actions">
            <span className="validated">Validée à {formatHourMinute(r.validatedUtcMs)}</span>
            <button disabled={busy} onClick={() => run(() => reopenDay(day))}>
              Rouvrir la journée
            </button>
          </div>
        )}
      </section>

      {empty ? (
        <p className="empty">Aucune mesure enregistrée pour ce jour.</p>
      ) : (
        <>
          <Frieze review={r} projects={projects} />

          {r.validatedUtcMs !== null ? (
            <>
              <TimeSheet review={r} />
              <DailyReportCard day={day} onError={onError} />
            </>
          ) : (
            <div className="review-columns">
              <div className="review-list">
                {projects.length === 0 && (
                  <p className="hint-box">
                    Aucun projet déclaré. Crée-le depuis un élément avec « + Nouveau projet » : son nom sert de premier
                    mot-clé, et les fenêtres dont le titre le contient seront attribuées d'office.
                  </p>
                )}
                <ItemGroup
                  title="Temps actif à classer"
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
                <ManualTime
                  review={r}
                  projects={projects}
                  busy={busy}
                  onAdd={(start, end, projectId) => run(() => addManualEntry(day, start, end, projectId))}
                  onDelete={(id) => run(() => deleteManualEntry(day, id))}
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
              </div>
              <Totals review={r} onProject={updateProject} />
            </div>
          )}
        </>
      )}
    </div>
  );
}

function Frieze({ review, projects }: { review: Review; projects: Project[] }) {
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
  return (
    <section className="frieze" aria-label="Frise de la journée">
      <div className="track">
        {review.bands.map((b, i) => (
          <span
            key={i}
            className={`band band-${b.kind}`}
            style={{
              left: `${pct(b.startUtcMs)}%`,
              width: `${Math.max(pct(b.endUtcMs) - pct(b.startUtcMs), 0.15)}%`,
              ...(b.kind === "project" ? { background: color(b.projectId) } : {}),
              ...(b.kind === "manual"
                ? { background: `repeating-linear-gradient(45deg, ${color(b.projectId)} 0 4px, transparent 4px 7px)` }
                : {}),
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
      <h2>
        {title}
        <span>
          {left} sur {items.length} · {sub}
        </span>
      </h2>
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

interface ProjectDraft {
  id: number;
  keywords: string[];
  folders: string[];
  sites: string[];
}

function Totals({ review, onProject }: { review: Review; onProject: (p: ProjectDraft) => Promise<boolean> }) {
  const shown = review.totals.filter((t) => t.totalUs > 0);
  const max = Math.max(1, ...shown.map((t) => t.totalUs));
  return (
    <aside className="totals-card">
      <h2>Par projet</h2>
      {shown.length === 0 && <p className="hint">Rien d'attribué pour l'instant.</p>}
      {shown.map((t) => (
        <div key={t.project.id} className="total-row">
          <div>
            <span>
              <i style={{ background: t.project.color }} />
              {t.project.name}
            </span>
            <strong>{formatDuration(t.totalUs)}</strong>
          </div>
          <div className="bar">
            <span style={{ width: `${(t.totalUs / max) * 100}%`, background: t.project.color }} />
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
        Le temps reconnu par les mots-clés d'un projet est attribué d'office. Seul ce qui reste ambigu apparaît à
        gauche.
      </p>
      {review.totals.length > 0 && <ProjectEditor projects={review.totals.map((t) => t.project)} onSave={onProject} />}
    </aside>
  );
}

const splitList = (text: string, separators = /[\n,;]/) =>
  text
    .split(separators)
    .map((v) => v.trim())
    .filter(Boolean);

function ProjectEditor({ projects, onSave }: { projects: Project[]; onSave: (p: ProjectDraft) => Promise<boolean> }) {
  const [open, setOpen] = useState<number | null>(null);
  const [keywords, setKeywords] = useState("");
  const [folders, setFolders] = useState("");
  const [sites, setSites] = useState("");
  const sorted = [...projects].sort((a, b) => a.name.localeCompare(b.name, "fr"));
  const edit = (p: Project) => {
    setKeywords(p.keywords.join(", "));
    setFolders(p.folders.join("\n"));
    setSites(p.sites.join("\n"));
    setOpen(p.id);
  };
  const save = async (id: number) => {
    const ok = await onSave({ id, keywords: splitList(keywords), folders: splitList(folders, /\n/), sites: splitList(sites) });
    if (ok) setOpen(null);
  };
  const summary = (p: Project) => {
    const parts = [p.keywords.length ? p.keywords.join(", ") : "aucun mot-clé"];
    if (p.folders.length) parts.push(`${p.folders.length} dossier${p.folders.length > 1 ? "s" : ""}`);
    if (p.sites.length) parts.push(`${p.sites.length} site${p.sites.length > 1 ? "s" : ""}`);
    return parts.join(" · ");
  };
  return (
    <details className="keywords">
      <summary>Projets : mots-clés, dossiers, sites</summary>
      <p className="hint">
        Un titre de fenêtre qui contient un mot-clé (3 lettres ou plus) est attribué au projet. Les dossiers et les
        sites serviront aux prochaines suggestions ; ils ne sont jamais listés dans un historique.
      </p>
      {sorted.map((p) =>
        open === p.id ? (
          <div key={p.id} className="project-edit">
            <strong>
              <i style={{ background: p.color }} />
              {p.name}
            </strong>
            <label>
              Mots-clés
              <input value={keywords} placeholder="séparés par des virgules" onChange={(e) => setKeywords(e.target.value)} />
            </label>
            <label>
              Dossiers
              <textarea
                rows={2}
                value={folders}
                placeholder="un chemin par ligne, ex. C:\Users\moi\projets\site"
                onChange={(e) => setFolders(e.target.value)}
              />
            </label>
            <label>
              Sites
              <textarea
                rows={2}
                value={sites}
                placeholder="un par ligne, ex. github.com/equipe/projet"
                onChange={(e) => setSites(e.target.value)}
              />
            </label>
            <div className="actions">
              <button className="primary" onClick={() => save(p.id)}>
                Enregistrer
              </button>
              <button className="link" onClick={() => setOpen(null)}>
                Annuler
              </button>
            </div>
          </div>
        ) : (
          <div key={p.id} className="kw-row">
            <span>
              <i style={{ background: p.color }} />
              {p.name}
            </span>
            <span className="kw-list">{summary(p)}</span>
            <button className="link" onClick={() => edit(p)}>
              Modifier
            </button>
          </div>
        ),
      )}
    </details>
  );
}

function TimeSheet({ review }: { review: Review }) {
  const rows = review.totals.filter((t) => t.totalUs > 0);
  return (
    <section className="sheet">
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
      <h2>
        Temps hors ordinateur
        <span>réunion en salle, téléphone, déplacement</span>
      </h2>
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
        <p className="hint">Crée d'abord un projet depuis un élément à classer.</p>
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
    <section className="sheet report">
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
