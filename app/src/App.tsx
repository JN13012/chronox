import { useCallback, useEffect, useMemo, useState } from "react";
import {
  DayView,
  LiveStatus,
  PauseChoice,
  PrivacySettings,
  Segment,
  getAutostart,
  getDay,
  getPrivacy,
  getStatus,
  pauseCapture,
  resumeCapture,
  setAutostart,
  setExcludedApps,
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
import "./App.css";

const REFRESH_MS = 5000;

const STATE_LABEL: Record<LiveStatus["state"], string> = {
  starting: "Démarrage…",
  present: "Capture en cours",
  locked: "Session verrouillée : mesure arrêtée",
  displayOff: "Écran éteint : mesure arrêtée",
  suspended: "Veille : mesure arrêtée",
  unknown: "État de session illisible : mesure arrêtée",
};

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

export default function App() {
  const [day, setDay] = useState(localDay());
  const [view, setView] = useState<DayView | null>(null);
  const [status, setStatus] = useState<LiveStatus | null>(null);
  const [privacy, setPrivacy] = useState<PrivacySettings | null>(null);
  const [error, setError] = useState<string | null>(null);
  const isToday = day === localDay();

  const refresh = useCallback(async () => {
    try {
      const [v, s, p] = await Promise.all([getDay(day), getStatus(), getPrivacy()]);
      setView(v);
      setStatus(s);
      setPrivacy(p);
      setError(null);
    } catch (e) {
      setError(String(e));
    }
  }, [day]);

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
      setStatus(await getStatus());
    } catch (e) {
      setError(String(e));
    }
  };
  const pausedUntil = status?.pausedUntilUtcMs ?? null;

  return (
    <main className="app">
      <header className="top">
        <h1>Chronox</h1>
        {status && (
          <span className={`pill pill-${status.state}`} title={status.dbPath}>
            {status.state === "present" && pausedUntil !== null
              ? `Mode privé jusqu'à ${formatHourMinute(pausedUntil)}`
              : STATE_LABEL[status.state]}
            {status.state === "present" && pausedUntil === null && status.private && " (application exclue)"}
            {status.state === "present" && status.call && " (appel en cours)"}
            {status.state === "present" && !status.call && status.active === false && " (inactif)"}
          </span>
        )}
        <AutostartToggle onError={setError} />
      </header>

      {status?.storageError && (
        <p className="alert">Écriture impossible dans la base : {status.storageError}</p>
      )}
      {error && <p className="alert">{error}</p>}

      <PrivacyPanel
        privacy={privacy}
        pausedUntil={pausedUntil}
        onPause={(c) => changePrivacy(() => pauseCapture(c))}
        onResume={() => changePrivacy(resumeCapture)}
        onExclusions={(apps) => changePrivacy(() => setExcludedApps(apps))}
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
                      <span className="title">{seg.title ?? ""}</span>
                      {seg.call ? <span className="tag">appel</span> : !seg.active && <span className="tag">inactif</span>}
                    </li>
                  ))}
                </ol>
              </section>
            </div>
          )}
        </>
      )}
    </main>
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
}) {
  const { privacy, pausedUntil, onPause, onResume, onExclusions } = props;
  const [draft, setDraft] = useState("");
  if (!privacy) return null;
  const add = () => {
    if (!draft.trim()) return;
    onExclusions([...privacy.excludedApps, draft]);
    setDraft("");
  };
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
      <div className="privacy-row">
        <span className="label">Applications exclues</span>
        {privacy.excludedApps.length === 0 && <span className="hint">Aucune</span>}
        {privacy.excludedApps.map((app) => (
          <span key={app} className="chip">
            {app}
            <button
              aria-label={`Retirer ${app}`}
              onClick={() => onExclusions(privacy.excludedApps.filter((a) => a !== app))}
            >
              ×
            </button>
          </span>
        ))}
        <input
          value={draft}
          placeholder="ex. keepass.exe"
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && add()}
        />
        <button onClick={add} disabled={!draft.trim()}>
          Ajouter
        </button>
      </div>
    </section>
  );
}

function AutostartToggle({ onError }: { onError: (e: string) => void }) {
  const [enabled, setEnabled] = useState<boolean | null>(null);
  useEffect(() => {
    getAutostart().then(setEnabled, (e) => onError(`Démarrage automatique illisible : ${e}`));
  }, [onError]);
  const toggle = async (want: boolean) => {
    try {
      setEnabled(await setAutostart(want));
    } catch (e) {
      onError(`Démarrage automatique impossible à modifier : ${e}`);
    }
  };
  return (
    <label className="autostart" title="Chronox démarre dans la zone de notification, sans ouvrir de fenêtre.">
      <input
        type="checkbox"
        checked={enabled ?? false}
        disabled={enabled === null}
        onChange={(e) => toggle(e.target.checked)}
      />
      Lancer au démarrage de Windows
    </label>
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
