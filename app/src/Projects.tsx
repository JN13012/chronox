import { useCallback, useEffect, useState } from "react";
import {
  NewProject,
  PastedProject,
  Project,
  createProject,
  createProjects,
  listProjects,
  listSubfolders,
  previewProjects,
  renameProject,
  setProjectDetails,
} from "./api";

const splitList = (text: string, separators = /[\n,;]/) =>
  text
    .split(separators)
    .map((s) => s.trim())
    .filter(Boolean);

export default function Projects({ onError }: { onError: (e: string | null) => void }) {
  const [projects, setProjects] = useState<Project[] | null>(null);

  const run = useCallback(
    async (action: () => Promise<Project[]>): Promise<boolean> => {
      try {
        setProjects(await action());
        onError(null);
        return true;
      } catch (e) {
        onError(String(e));
        return false;
      }
    },
    [onError],
  );

  useEffect(() => {
    run(listProjects);
  }, [run]);

  if (!projects) return null;
  return (
    <div className="projects-screen">
      <section className="projects-card">
        <h2>Projets</h2>
        <p className="hint">
          Un titre de fenêtre qui contient un mot-clé (3 lettres ou plus) est attribué au projet. Les dossiers et les
          sites servent aux suggestions ; ils ne sont jamais listés dans un historique.
        </p>
        <NewProjectForm onCreate={(name) => run(async () => (await createProject(name), listProjects()))} />
        {projects.length === 0 && <p className="empty">Aucun projet pour l'instant.</p>}
        {projects.map((p) => (
          <ProjectRow key={p.id} project={p} run={run} />
        ))}
      </section>
      <PasteProjects onCreate={(list) => run(() => createProjects(list))} onError={onError} />
    </div>
  );
}

function NewProjectForm({ onCreate }: { onCreate: (name: string) => Promise<boolean> }) {
  const [name, setName] = useState("");
  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (name.trim() && (await onCreate(name))) setName("");
  };
  return (
    <form className="new-project" onSubmit={submit}>
      <input value={name} placeholder="Nom du nouveau projet" maxLength={60} onChange={(e) => setName(e.target.value)} />
      <button className="primary" type="submit" disabled={!name.trim()}>
        Créer
      </button>
    </form>
  );
}

function ProjectRow({ project: p, run }: { project: Project; run: (a: () => Promise<Project[]>) => Promise<boolean> }) {
  const [open, setOpen] = useState(false);
  const [name, setName] = useState(p.name);
  const [keywords, setKeywords] = useState("");
  const [folders, setFolders] = useState("");
  const [sites, setSites] = useState("");

  const edit = () => {
    setName(p.name);
    setKeywords(p.keywords.join(", "));
    setFolders(p.folders.join("\n"));
    setSites(p.sites.join("\n"));
    setOpen(true);
  };
  const save = async () => {
    const renamed = name.trim() !== p.name;
    const ok = await run(async () => {
      if (renamed) await renameProject(p.id, name);
      // After a rename the old name, if it was a keyword, has become the new one.
      const kw = splitList(keywords).map((k) => (renamed && k.toLowerCase() === p.name.toLowerCase() ? name.trim() : k));
      return setProjectDetails(p.id, kw, splitList(folders, /\n/), splitList(sites));
    });
    if (ok) setOpen(false);
  };

  const summary = [p.keywords.length ? p.keywords.join(", ") : "aucun mot-clé"];
  if (p.folders.length) summary.push(`${p.folders.length} dossier${p.folders.length > 1 ? "s" : ""}`);
  if (p.sites.length) summary.push(`${p.sites.length} site${p.sites.length > 1 ? "s" : ""}`);

  if (!open)
    return (
      <div className="kw-row">
        <span>
          <i style={{ background: p.color }} />
          {p.name}
        </span>
        <span className="kw-list">{summary.join(" · ")}</span>
        <button className="link" onClick={edit}>
          Modifier
        </button>
      </div>
    );
  return (
    <div className="project-edit">
      <label>
        Nom
        <input value={name} maxLength={60} onChange={(e) => setName(e.target.value)} />
      </label>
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
        <button className="primary" onClick={save}>
          Enregistrer
        </button>
        <button className="link" onClick={() => setOpen(false)}>
          Annuler
        </button>
      </div>
    </div>
  );
}

function PasteProjects(props: { onCreate: (list: NewProject[]) => Promise<boolean>; onError: (e: string | null) => void }) {
  const [text, setText] = useState("");
  const [parent, setParent] = useState("");
  const [preview, setPreview] = useState<PastedProject[]>([]);
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const { onError } = props;

  // The preview follows the text; lines that can be created start ticked.
  useEffect(() => {
    if (!text.trim()) {
      setPreview([]);
      return;
    }
    const id = window.setTimeout(() => {
      previewProjects(text).then(
        (list) => {
          setPreview(list);
          setPicked(new Set(list.filter((p) => !p.problem).map((p) => p.name)));
        },
        (e) => onError(String(e)),
      );
    }, 250);
    return () => window.clearTimeout(id);
  }, [text, onError]);

  const addSubfolders = async () => {
    try {
      const list = await listSubfolders(parent);
      setText((t) => [t.trim(), ...list].filter(Boolean).join("\n"));
      onError(null);
    } catch (e) {
      onError(String(e));
    }
  };

  const create = async () => {
    const list = preview
      .filter((p) => !p.problem && picked.has(p.name))
      .map(({ name, folders, sites }) => ({ name, folders, sites }));
    if (await props.onCreate(list)) setText("");
  };

  const toggle = (name: string) =>
    setPicked((s) => {
      const next = new Set(s);
      if (next.has(name)) next.delete(name);
      else next.add(name);
      return next;
    });

  const count = preview.filter((p) => !p.problem && picked.has(p.name)).length;
  return (
    <section className="projects-card">
      <h2>Ajouter plusieurs projets</h2>
      <p className="hint">
        Colle une liste, un projet par ligne : un nom, un dossier, une adresse (github.com/equipe/projet), ou un nom suivi
        de ses dossiers et sites séparés par une tabulation ou un point-virgule, comme une copie de tableur.
      </p>
      <textarea
        className="paste"
        rows={6}
        value={text}
        placeholder={"Site client\nC:\\Users\\moi\\projets\\api-paie\nRefonte ; github.com/equipe/refonte"}
        onChange={(e) => setText(e.target.value)}
      />
      <div className="subfolders">
        <input
          value={parent}
          placeholder="Ou un dossier qui contient tes projets, ex. C:\Users\moi\projets"
          onChange={(e) => setParent(e.target.value)}
        />
        <button onClick={addSubfolders} disabled={!parent.trim()}>
          Ajouter ses sous-dossiers
        </button>
      </div>
      {preview.length > 0 && (
        <>
          <table className="paste-preview">
            <thead>
              <tr>
                <th />
                <th>Projet</th>
                <th>Dossiers et sites</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {preview.map((p) => (
                <tr key={p.name} className={p.problem ? "blocked" : ""}>
                  <td>
                    <input
                      type="checkbox"
                      aria-label={`Créer ${p.name}`}
                      checked={!p.problem && picked.has(p.name)}
                      disabled={!!p.problem}
                      onChange={() => toggle(p.name)}
                    />
                  </td>
                  <td>{p.name}</td>
                  <td className="kw-list">{[...p.folders, ...p.sites].join(" · ") || "—"}</td>
                  <td className="problem">{p.problem}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <div className="actions">
            <button className="primary" onClick={create} disabled={count === 0}>
              Créer {count} projet{count > 1 ? "s" : ""}
            </button>
          </div>
        </>
      )}
    </section>
  );
}
