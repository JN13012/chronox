import { useCallback, useEffect, useState } from "react";
import { LiveStatus, getAutostart, getStatus, setAutostart } from "./api";
import { formatHourMinute } from "./format";
import EveningReview from "./EveningReview";
import Inspector from "./Inspector";
import Projects from "./Projects";
import "./App.css";
import "./EveningReview.css";

const STATUS_REFRESH_MS = 5000;

const STATE_LABEL: Record<LiveStatus["state"], string> = {
  starting: "Démarrage…",
  present: "Capture en cours",
  locked: "Session verrouillée : mesure arrêtée",
  displayOff: "Écran éteint : mesure arrêtée",
  suspended: "Veille : mesure arrêtée",
  unknown: "État de session illisible : mesure arrêtée",
  uncertain: "Mesure incertaine : portion exclue",
};

type Tab = "review" | "projects" | "measure";

export default function App() {
  const [tab, setTab] = useState<Tab>("review");
  const [status, setStatus] = useState<LiveStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const onError = useCallback((e: string | null) => setError(e), []);

  useEffect(() => {
    const poll = () => getStatus().then(setStatus, (e) => setError(String(e)));
    poll();
    const id = window.setInterval(poll, STATUS_REFRESH_MS);
    return () => window.clearInterval(id);
  }, []);

  const pausedUntil = status?.pausedUntilUtcMs ?? null;

  return (
    <main className="app">
      <header className="top">
        <h1>Chronox</h1>
        <nav className="tabs" aria-label="Écrans">
          <button className={tab === "review" ? "on" : ""} aria-pressed={tab === "review"} onClick={() => setTab("review")}>
            Journée
          </button>
          <button className={tab === "projects" ? "on" : ""} aria-pressed={tab === "projects"} onClick={() => setTab("projects")}>
            Projets
          </button>
          <button className={tab === "measure" ? "on" : ""} aria-pressed={tab === "measure"} onClick={() => setTab("measure")}>
            Mesure brute
          </button>
        </nav>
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

      {tab === "review" && <EveningReview onError={onError} onManageProjects={() => setTab("projects")} />}
      {tab === "projects" && <Projects onError={onError} />}
      {tab === "measure" && <Inspector status={status} onStatus={setStatus} onError={onError} />}
    </main>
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
