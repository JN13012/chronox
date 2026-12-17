import { useCallback, useEffect, useMemo, useState } from "react";
import {
  DayView,
  LiveStatus,
  PauseChoice,
  PrivacySettings,
  Segment,
  getDay,
  getSourceStats,
  SourceReport,
  getPrivacy,
  getStatus,
  pauseCapture,
  resumeCapture,
  setExcludedApps,
  setExcludedTitles,
} from "./api";
import {
  PRIVATE_LABEL,
  appHue,
  appLabel,
  formatClock,
  formatDuration,
  formatHourMinute,
  localDay,
} from "./format";

const REFRESH_MS = 5000;

/** Measured duration of a segment that falls within the day. */
function clippedUs(seg: Segment, from: number, to: number): number {
  const span = seg.endUtcMs - seg.startUtcMs;
  if (span <= 0) return seg.startUtcMs >= from && seg.startUtcMs < to ? seg.durationUs : 0;
  const overlap = Math.min(seg.endUtcMs, to) - Math.max(seg.startUtcMs, from);
  if (overlap <= 0) return 0;
  return overlap >= span ? seg.durationUs : (seg.durationUs * overlap) / span;
}

/** Label and colour of a segment: private time shows no application. */
function segLabel(seg: Segment): string {
  return seg.private ? PRIVATE_LABEL : appLabel(seg.exe);
}

function segColor(seg: Segment): string {
  return seg.private ? "var(--private)" : `hsl(${appHue(seg.exe)} 55% 55%)`;
}

function shiftDay(day: string, delta: number): string {
  const [y, m, d] = day.split("-").map(Number);
  return localDay(new Date(y, m - 1, d + delta));
}

/** Raw measurement screen: checks the capture against reality. */
export default function Inspector(props: {
  status: LiveStatus | null;
  onStatus: (s: LiveStatus) => void;
  onError: (e: string | null) => void;
}) {
  const { status, onStatus, onError } = props;
  const [day, setDay] = useState(localDay());
  const [view, setView] = useState<DayView | null>(null);
  const [privacy, setPrivacy] = useState<PrivacySettings | null>(null);
  const isToday = day === localDay();

  const refresh = useCallback(async () => {
    try {
      const [v, p] = await Promise.all([getDay(day), getPrivacy()]);
      setView(v);
      setPrivacy(p);
      onError(null);
    } catch (e) {
      onError(String(e));
    }
  }, [day, onError]);

  useEffect(() => {
    refresh();
    if (!isToday) return;
    const id = window.setInterval(refresh, REFRESH_MS);
    return () => window.clearInterval(id);
  }, [refresh, isToday]);

  const byApp = useMemo(() => {
    if (!view) return [];
    // Private time is one row, never split by application.
    const totals = new Map<string, { seg: Segment; total: number; active: number }>();
    for (const seg of view.segments) {
      const us = clippedUs(seg, view.dayStartUtcMs, view.dayEndUtcMs);
      const key = seg.private ? "\u0000private" : seg.exe;
      const t = totals.get(key) ?? { seg, total: 0, active: 0 };
      t.total += us;
      if (seg.active) t.active += us;
      totals.set(key, t);
    }
    return [...totals.entries()].sort((a, b) => b[1].total - a[1].total);
  }, [view]);

  const changePrivacy = async (action: () => Promise<PrivacySettings>) => {
    try {
      setPrivacy(await action());
      onStatus(await getStatus());
    } catch (e) {
      onError(String(e));
    }
  };
  const pausedUntil = status?.pausedUntilUtcMs ?? null;

  return (
    <>
      <PrivacyPanel
        privacy={privacy}
        pausedUntil={pausedUntil}
        onPause={(c) => changePrivacy(() => pauseCapture(c))}
        onResume={() => changePrivacy(resumeCapture)}
        onExclusions={(apps) => changePrivacy(() => setExcludedApps(apps))}
        onTitles={(words) => changePrivacy(() => setExcludedTitles(words))}
      />

      <nav className="day-nav">
        <button onClick={() => setDay(shiftDay(day, -1))} aria-label="Jour précédent">
          ‹
        </button>
        <input type="date" value={day} onChange={(e) => e.target.value && setDay(e.target.value)} />
        <button onClick={() => setDay(shiftDay(day, 1))} disabled={isToday} aria-label="Jour suivant">
          ›
        </button>
        {!isToday && <button onClick={() => setDay(localDay())}>Aujourd'hui</button>}
      </nav>

      {view && (
        <>
          <section className="totals">
            <div>
              <span className="label">Temps de session</span>
              <strong>{formatDuration(view.sessionUs)}</strong>
              {view.unmeasuredUs > 0 && (
                <span className="label">dont {formatDuration(view.unmeasuredUs)} sans mesure d'activité (v0)</span>
              )}
            </div>
            <div>
              <span className="label">Temps actif</span>
              <strong>{formatDuration(view.activeUs)}</strong>
            </div>
            <div>
              <span className="label">Segments</span>
              <strong>{view.segments.length}</strong>
            </div>
          </section>

          <DayBar view={view} />

          {view.segments.length === 0 ? (
            <p className="empty">Aucune mesure enregistrée pour ce jour.</p>
          ) : (
            <div className="columns">
              <section>
                <h2>Par application</h2>
                <table>
                  <thead>
                    <tr>
                      <th>Application</th>
                      <th className="num">Session</th>
                      <th className="num">Actif</th>
                      <th />
                    </tr>
                  </thead>
                  <tbody>
                    {byApp.map(([key, t]) => (
                      <tr key={key}>
                        <td>
                          <span className="swatch" style={{ background: segColor(t.seg) }} />
                          {segLabel(t.seg)}
                        </td>
                        <td className="num">{formatDuration(t.total)}</td>
                        <td className="num">{formatDuration(t.active)}</td>
                        <td className="num">
                          {!t.seg.private && t.seg.exe && privacy && (
                            <button
                              className="link"
                              title="Ne plus enregistrer cette application (le temps reste compté comme privé)"
                              onClick={() => changePrivacy(() => setExcludedApps([...privacy.excludedApps, t.seg.exe]))}
                            >
                              Exclure
                            </button>
                          )}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </section>

              <section>
                <h2>Timeline brute</h2>
                <ol className="segments">
                  {[...view.segments].reverse().map((seg) => (
                    <li key={seg.id} className={seg.active ? "" : "inactive"}>
                      <span className="time">
                        {formatClock(seg.startUtcMs)} – {formatClock(seg.endUtcMs)}
                      </span>
                      <span className="dur">{formatDuration(seg.durationUs)}</span>
                      <span className="app-name">{segLabel(seg)}</span>
                      <span className="title">
                        {seg.domain && <span className="tag">{seg.domain}</span>} {seg.title ?? ""}
                      </span>
                      {seg.call ? <span className="tag">appel</span> : !seg.active && <span className="tag">inactif</span>}
                    </li>
                  ))}
                </ol>
              </section>
            </div>
          )}
        </>
      )}
      <SourceStats onError={onError} />
    </>
  );
}

const PAUSES: [PauseChoice, string][] = [
  ["15m", "15 min"],
  ["1h", "1 h"],
  ["tomorrow", "Jusqu'à demain"],
];

function PrivacyPanel(props: {
  privacy: PrivacySettings | null;
  pausedUntil: number | null;
  onPause: (c: PauseChoice) => void;
  onResume: () => void;
  onExclusions: (apps: string[]) => void;
  onTitles: (words: string[]) => void;
}) {
  const { privacy, pausedUntil, onPause, onResume, onExclusions, onTitles } = props;
  if (!privacy) return null;
  return (
    <section className="privacy">
      <div className="privacy-row">
        <span className="label">Mode privé</span>
        {pausedUntil !== null ? (
          <>
            <span>Actif jusqu'à {formatHourMinute(pausedUntil)}</span>
            <button onClick={onResume}>Reprendre</button>
          </>
        ) : (
          PAUSES.map(([c, label]) => (
            <button key={c} onClick={() => onPause(c)}>
              {label}
            </button>
          ))
        )}
        <span className="hint">Le temps reste compté, sans application ni titre.</span>
      </div>
      <ChipList
        label="Applications exclues"
        items={privacy.excludedApps}
        placeholder="ex. keepass.exe"
        onChange={onExclusions}
      />
      <ChipList
        label="Mots exclus des titres"
        items={privacy.excludedTitles}
        placeholder="ex. banque (3 lettres min.)"
        onChange={onTitles}
      />
    </section>
  );
}

function ChipList(props: { label: string; items: string[]; placeholder: string; onChange: (items: string[]) => void }) {
  const { label, items, placeholder, onChange } = props;
  const [draft, setDraft] = useState("");
  const add = () => {
    if (!draft.trim()) return;
    onChange([...items, draft]);
    setDraft("");
  };
  return (
    <div className="privacy-row">
      <span className="label">{label}</span>
      {items.length === 0 && <span className="hint">Aucun</span>}
      {items.map((item) => (
        <span key={item} className="chip">
          {item}
          <button aria-label={`Retirer ${item}`} onClick={() => onChange(items.filter((i) => i !== item))}>
            ×
          </button>
        </span>
      ))}
      <input
        value={draft}
        placeholder={placeholder}
        aria-label={label}
        onChange={(e) => setDraft(e.target.value)}
        onKeyDown={(e) => e.key === "Enter" && add()}
      />
      <button onClick={add} disabled={!draft.trim()}>
        Ajouter
      </button>
    </div>
  );
}

function DayBar({ view }: { view: DayView }) {
  const span = view.dayEndUtcMs - view.dayStartUtcMs;
  const pct = (t: number) => ((Math.min(Math.max(t, view.dayStartUtcMs), view.dayEndUtcMs) - view.dayStartUtcMs) / span) * 100;
  return (
    <section className="daybar" aria-label="Répartition de la journée">
      <div className="track">
        {view.segments.map((seg) => {
          const left = pct(seg.startUtcMs);
          const width = Math.max(pct(seg.endUtcMs) - left, 0.05);
          return (
            <span
              key={seg.id}
              className={seg.active ? "block" : "block inactive"}
              style={{ left: `${left}%`, width: `${width}%`, background: segColor(seg) }}
              title={`${segLabel(seg)} · ${formatClock(seg.startUtcMs)}–${formatClock(seg.endUtcMs)}`}
            />
          );
        })}
      </div>
      <div className="hours">
        {[0, 3, 6, 9, 12, 15, 18, 21, 24].map((h) => (
          <span key={h} style={{ left: `${(h / 24) * 100}%` }}>
            {h} h
          </span>
        ))}
      </div>
    </section>
  );
}

/** What project keywords leave unrecognized, per application (decision 003). */
function SourceStats({ onError }: { onError: (e: string | null) => void }) {
  const [report, setReport] = useState<SourceReport | null>(null);
  useEffect(() => {
    getSourceStats().then(setReport, (e) => onError(String(e)));
  }, [onError]);
  if (!report) return null;
  return (
    <section className="sources">
      <h2>Temps non reconnu par application</h2>
      {report.days.length === 0 ? (
        <p className="hint">Valide des journées dans l'écran « Journée » pour mesurer ce que les mots-clés ne reconnaissent pas.</p>
      ) : (
        <>
          <p className="hint">
            Sur {report.days.length} journée{report.days.length > 1 ? "s" : ""} validée{report.days.length > 1 ? "s" : ""}{" "}
            (la plus récente : {report.days[0]}). La source en tête est la première à enrichir.
          </p>
          <table>
            <thead>
              <tr>
                <th>Application</th>
                <th className="num">Actif</th>
                <th className="num">Non reconnu</th>
                <th>Part reconnue</th>
              </tr>
            </thead>
            <tbody>
              {report.sources.slice(0, 12).map((s) => {
                const pct = s.activeUs > 0 ? Math.round((s.recognizedUs / s.activeUs) * 100) : 0;
                return (
                  <tr key={s.exe}>
                    <td>{appLabel(s.exe)}</td>
                    <td className="num">{formatDuration(s.activeUs)}</td>
                    <td className="num">{formatDuration(s.activeUs - s.recognizedUs)}</td>
                    <td>
                      <span className="bar">
                        <span style={{ width: `${pct}%` }} />
                      </span>
                      {pct} %
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </>
      )}
    </section>
  );
}
