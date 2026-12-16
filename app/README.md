# Chronox — application (prototype, étape 1)

Tauri 2 : cœur Rust (`src-tauri/`) et interface React + TypeScript (`src/`).

## Ce que fait le prototype

- Capture **toutes les secondes, dans le cœur Rust**, que la fenêtre soit
  ouverte ou non : exécutable au premier plan, titre de la fenêtre (URL
  réduites à leur domaine), inactivité (seuil 5 min), verrouillage.
- Verrouillage, veille, échantillons manqués et sauts d'horloge arrêtent la
  mesure : rien n'est estimé. Durées issues de l'horloge d'éveil
  (`QueryUnbiasedInterruptTime`), dates en UTC.
- Segments écrits dans SQLite (`%LOCALAPPDATA%\com.chronox.desktop\chronox.db`),
  point de sauvegarde toutes les 30 s et à chaque changement.
- Icône dans la barre : clic = ouvrir ; menu « Quitter Chronox ». Fermer la
  fenêtre la **détruit** (WebView libérée) ; la capture continue.
- Une seule instance.
- Mots exclus des titres (temps privé, comme une application exclue).
- Applications exclues et mode privé (15 min, 1 h, jusqu'à demain ; menu de
  l'icône ou fenêtre) : temps compté comme « Temps privé », sans application
  ni titre.
- Option « Lancer au démarrage de Windows », désactivée par défaut : tâche
  planifiée « Chronox » (ouverture de session de l'utilisateur seulement,
  sans droits administrateur), lancée avec `--autostart` pour démarrer dans
  la barre sans ouvrir la fenêtre. Remplace l'entrée `HKCU\...\Run`, que
  Windows retardait de plusieurs minutes (3 min 36 s mesurées le 16/12) ;
  l'ancienne entrée est migrée au lancement. La désinstallation devra
  supprimer la tâche.
- Écran « Journée » (étape 3, [spec](../docs/spec/EVENING_REVIEW.md)) :
  projets (mots-clés, dossiers, sites), plages et absences à classer en un clic,
  suggestions, temps hors ordinateur, totaux par projet, validation et
  feuille de temps.
- Domaine de la page dans Chrome, Edge, Brave et Firefox (UI Automation, lu
  quand le titre change ; l'URL n'est jamais écrite). Titres supprimés 30
  jours après la validation du jour.
- Activité des dossiers déclarés : minute et projet seulement, pour suggérer
  un projet (dossiers `.git`, `node_modules`, `target`… ignorés).
- Daily report sous la feuille de temps validée : brouillon (temps par
  projet, tes commits du jour dans les dépôts des dossiers déclarés, appels),
  modifiable, enregistré, copié en un clic. Rien n'est envoyé.
- Écran « Mesure brute » : temps de session, temps actif, par application,
  liste des segments, part non reconnue par application (7 jours validés).

- Fiabilité (spec §5 et §11) : époque d'horloge sur une correction de plus de
  50 ms, quarantaine de la dernière entrée (régression, valeur future, tour du
  compteur 32 bits), lecture de plus de 100 ms exclue (« Mesure incertaine »).

Pas encore : notifications de session (lecture de l'état chaque seconde à la
place), import v0. Voir les étapes 4 et 6 de la
[roadmap](../docs/product/ROADMAP.md).

## Code

| Fichier | Rôle |
|---|---|
| `src-tauri/src/capture/` | Lecture Windows (Win32), isolée par OS |
| `src-tauri/src/segmenter.rs` | Observations → segments (logique pure, testée) |
| `src-tauri/src/recorder.rs` | Segments → SQLite, points de sauvegarde |
| `src-tauri/src/storage.rs` | Schéma, intégrité, version refusée si inconnue |
| `src-tauri/src/timeline.rs` | Bornes du jour local, totaux |
| `src-tauri/src/privacy.rs` | Filtre des titres (URL → domaine) |
| `src/` | Interface React |

## Commandes

```powershell
npm install
npm run tauri dev          # développement
.\scripts\check.ps1        # tests, clippy (avertissements = erreurs), build de l'interface
.\scripts\restart.ps1      # sauvegarde de la base, build release, relance de Chronox
.\scripts\build.ps1        # exécutable + installeur NSIS (release)
.\scripts\measure.ps1 -Minutes 10   # mémoire privée et CPU de chronox.exe
cd src-tauri; cargo test   # tests du cœur
```
