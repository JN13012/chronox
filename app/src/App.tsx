import { useCallback, useEffect, useRef, useState } from "react";
import { DayRhythm, LiveStatus, Project, getAutostart, getRhythm, getStatus, listProjects, setAutostart } from "./api";
import { addDays } from "./charts";
import { formatHourMinute, localDay } from "./format";
import EveningReview from "./EveningReview";
import History from "./History";
import Inspector from "./Inspector";
import Projects from "./Projects";
import Rhythm from "./Rhythm";
import "./App.css";
import "./EveningReview.css";

const STATUS_REFRESH_MS = 5000;

const STATE_LABEL: Record<LiveStatus["state"], string> = {
  starting: "Démarrage…",
  present: "Capture active",
  locked: "Session verrouillée : mesure arrêtée",
  displayOff: "Écran éteint : mesure arrêtée",
  suspended: "Veille : mesure arrêtée",
  unknown: "État de session illisible : mesure arrêtée",
  uncertain: "Mesure incertaine : portion exclue",
};

type Tab = "review" | "history" | "rhythm" | "projects" | "measure";

const NAV: { id: Tab; label: string; icon: string }[] = [
  { id: "review", label: "Journée", icon: "M12 7v5l3 2 M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18" },
  { id: "history", label: "Historique", icon: "M5 20V10 M12 20V4 M19 20v-7" },
  { id: "rhythm", label: "Rythme", icon: "M4 6h16v14H4z M4 10h16 M9 3v4 M15 3v4 M8 14h2 M14 14h2 M8 17h2" },
  { id: "projects", label: "Projets", icon: "M3 7h6l2 2h10v10H3z" },
  { id: "measure", label: "Mesure brute", icon: "M3 12h4l3-8 4 16 3-8h4" },
];

/** First day loaded for the history: 1 January, or earlier to keep 5 weeks in January. */
function historyStart(today: Date): Date {
  const jan = new Date(today.getFullYear(), 0, 1);
  const fiveWeeks = addDays(today, -40);
  return fiveWeeks < jan ? fiveWeeks : jan;
}

export default function App() {
  const [tab, setTab] = useState<Tab>("review");
  const [status, setStatus] = useState<LiveStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [remaining, setRemaining] = useState(0);
  const [rhythm, setRhythm] = useState<DayRhythm[] | null>(null);
  const [projects, setProjects] = useState<Project[]>([]);
  const onError = useCallback((e: string | null) => setError(e), []);
  const reloadTimer = useRef<number | undefined>(undefined);

  useEffect(() => {
    const poll = () => getStatus().then(setStatus, (e) => setError(String(e)));
    poll();
    const id = window.setInterval(poll, STATUS_REFRESH_MS);
    return () => window.clearInterval(id);
  }, []);

  const loadRhythm = useCallback(() => {
    const today = new Date();
    Promise.all([getRhythm(localDay(historyStart(today)), localDay(today)), listProjects()]).then(
      ([days, list]) => {
        setRhythm(days);
        setProjects(list);
      },
      (e) => setError(`Historique illisible : ${e}`),
    );
  }, []);

  useEffect(loadRhythm, [loadRhythm]);

  // After a change in the review, refresh the history once things settle.
  const onDayChanged = useCallback(() => {
    window.clearTimeout(reloadTimer.current);
    reloadTimer.current = window.setTimeout(loadRhythm, 1500);
  }, [loadRhythm]);

  const go = (t: Tab) => {
    setTab(t);
    if (t === "history" || t === "rhythm") loadRhythm();
  };

  const pausedUntil = status?.pausedUntilUtcMs ?? null;

  return (
    <>
      <Decor />
      <div className="shell">
        <aside className="sidebar glass" aria-label="Navigation">
          <div className="brand">
            <Logo />
            <div>
              <span className="brand-name">CHRONOX</span>
              <span className="brand-sub">TEMPS LOCAL</span>
            </div>
          </div>
          <nav className="nav" aria-label="Écrans">
            {NAV.map((n) => (
              <button key={n.id} aria-current={tab === n.id ? "page" : undefined} onClick={() => go(n.id)}>
                <svg width="20" height="20" viewBox="0 0 24 24" aria-hidden="true">
                  <path
                    d={n.icon}
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.8"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  />
                </svg>
                {n.label}
                {n.id === "review" && remaining > 0 && (
                  <span className="badge" aria-label={`${remaining} à classer`}>
                    {remaining}
                  </span>
                )}
              </button>
            ))}
          </nav>
          <div className="side-foot">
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
          </div>
        </aside>

        <main className="content">
          {status?.storageError && <p className="alert">Écriture impossible dans la base : {status.storageError}</p>}
          {error && (
            <p className="alert" role="alert">
              {error}
            </p>
          )}

          {tab === "review" && (
            <EveningReview
              onError={onError}
              onManageProjects={() => go("projects")}
              onShowRhythm={() => go("rhythm")}
              onRemaining={setRemaining}
              onChanged={onDayChanged}
              rhythm={rhythm}
            />
          )}
          {tab === "history" && <History rhythm={rhythm} projects={projects} />}
          {tab === "rhythm" && <Rhythm rhythm={rhythm} projects={projects} />}
          {tab === "projects" && (
            <>
              <header className="page-head">
                <div>
                  <p className="eyebrow">Mots-clés, dossiers et sites qui les reconnaissent</p>
                  <h1>Projets</h1>
                </div>
              </header>
              <Projects onError={onError} />
            </>
          )}
          {tab === "measure" && (
            <>
              <header className="page-head">
                <div>
                  <p className="eyebrow">Ce que la capture a enregistré, sans interprétation</p>
                  <h1>Mesure brute</h1>
                </div>
              </header>
              <Inspector status={status} onStatus={setStatus} onError={onError} />
            </>
          )}
        </main>
      </div>
    </>
  );
}

function Logo() {
  return (
    <svg width="36" height="36" viewBox="0 0 36 36" aria-hidden="true">
      <defs>
        <linearGradient id="logoG" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#c4b5fd" />
          <stop offset="1" stopColor="#67e8f9" />
        </linearGradient>
      </defs>
      <circle cx="18" cy="18" r="14" fill="none" stroke="url(#logoG)" strokeWidth="2.4" />
      <path d="M18 10v8l5 3" stroke="#f1eeff" strokeWidth="2.4" strokeLinecap="round" fill="none" />
      <circle cx="30" cy="8" r="2.6" fill="#67e8f9" />
    </svg>
  );
}

function Decor() {
  return (
    <div className="decor" aria-hidden="true">
      <div className="stars" />
      <div className="planet" />
      <div className="haze" />
      <svg viewBox="0 0 1440 320" preserveAspectRatio="none">
        <defs>
          <linearGradient id="mtBack" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor="#3a2a8f" stopOpacity="0.75" />
            <stop offset="1" stopColor="#0b0822" />
          </linearGradient>
          <linearGradient id="mtFront" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor="#1a1245" />
            <stop offset="1" stopColor="#070519" />
          </linearGradient>
        </defs>
        <path
          d="M0 320 L0 150 L40 168 L75 128 L110 152 L150 96 L185 140 L215 122 L260 176 L300 132 L330 150 L380 84 L420 128 L450 112 L500 160 L540 118 L575 138 L620 70 L660 120 L700 104 L745 150 L790 112 L830 136 L880 88 L920 130 L960 116 L1010 164 L1050 120 L1090 140 L1140 78 L1180 126 L1220 108 L1270 156 L1310 120 L1350 138 L1400 98 L1440 122 L1440 320 Z"
          fill="url(#mtBack)"
          stroke="rgba(196,181,253,0.45)"
          strokeWidth="1.5"
        />
        <path
          d="M0 320 L0 236 L60 214 L100 232 L160 190 L210 226 L250 208 L320 248 L380 206 L430 228 L490 184 L550 236 L600 214 L660 250 L720 200 L770 224 L830 192 L900 244 L950 220 L1010 254 L1070 204 L1120 230 L1180 196 L1240 240 L1300 214 L1360 236 L1440 206 L1440 320 Z"
          fill="url(#mtFront)"
          stroke="rgba(139,108,255,0.35)"
          strokeWidth="1"
        />
      </svg>
    </div>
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
