import { useCallback, useEffect, useRef, useState } from "react";
import { DayRhythm, LiveStatus, Project, getAutostart, getRhythm, getStatus, listProjects, setAutostart } from "./api";
import { addDays } from "./charts";
import { formatHourMinute, localDay } from "./format";
import EveningReview from "./EveningReview";
import History from "./History";
import Inspector from "./Inspector";
import Projects from "./Projects";
import Rhythm from "./Rhythm";
import logoUrl from "./assets/logo.svg";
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
  return <img src={logoUrl} width={40} height={40} alt="" style={{ filter: "drop-shadow(0 0 8px rgba(167, 139, 250, 0.55))" }} />;
}

/** Background illustration, see the .decor rule in App.css. */
function Decor() {
  return <div className="decor" aria-hidden="true" />;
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
