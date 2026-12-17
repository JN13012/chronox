# Import de l'historique Chronox v0

Comment reprendre dans le nouveau Chronox l'historique enregistré par la v0
(C++/Win32). Le code v0 reste disponible via l'étiquette Git `v0-cpp-final`
(`git show v0-cpp-final:src/storage/session_database.cpp`).

## Où est la base

- Base v0 d'origine : `%LOCALAPPDATA%\Chronox\chronox.db`.
- Après désinstallation de la v0 (15 décembre 2026), la base est **conservée en
  sauvegarde** dans `WorkShop\Chronox-archives-privees\v0-database\chronox.db`.
- Toujours importer depuis une **copie**, ouverte en lecture seule.

## Format

SQLite, `PRAGMA user_version = 3`. Toutes les dates sont des entiers en
**microsecondes depuis le 1er janvier 1970 UTC**. Les durées (`duration_us`)
sont en microsecondes.

| Table | Contenu | Lignes au 15/12/2026 |
|---|---|---|
| `session_intervals` | Historique v1 (avant le moteur monotone) : `started_at_us`, `checkpoint_at_us`, `ended_at_us` (NULL si interrompu) | 48 |
| `temporal_runs` | Une ligne par lancement de la v0 (`id`, `started_utc_us`, `uncertainty_count`) | 27 |
| `measured_spans` | **Temps de session** : `run_id`, `seq`, `epoch`, `session`, `utc_start`, `utc_end`, `mono_start`, `mono_end`, `duration_us`, `active` | 248 |
| `activity_tracking_runs` | Lancements avec mesure d'activité (`run_id` = `temporal_runs.id`) | 25 |
| `activity_spans` | **Temps actif** (clavier/souris), mêmes colonnes + `detection_enabled`, `threshold_minutes` | 257 |
| `activity_coverage` | Périodes où l'activité était mesurée (pour distinguer « zéro » de « non mesuré ») ; n'ajoute aucune durée | 243 |

Notes :

- `active = 1` signifie « segment encore ouvert » au dernier checkpoint, pas
  « actif clavier/souris ». Un segment resté ouvert se termine à `utc_end`
  (dernier checkpoint durable) ; ne jamais le prolonger.
- `epoch` change après une correction de l'heure système ; les dates de deux
  époques peuvent se chevaucher, les durées non.
- `session` numérote les sessions continues dans un lancement.
- Pour `session_intervals`, la fin réelle est
  `COALESCE(ended_at_us, checkpoint_at_us)`.
- Dans la base actuelle, `session_intervals` (jusqu'au 1er novembre 2026
  environ) et `measured_spans` (ensuite) **ne se chevauchent pas**.

## Correspondance proposée

| v0 | Nouveau Chronox |
|---|---|
| `session_intervals` | Segments source `v0-legacy`, inactifs, activité non mesurée |
| `measured_spans` couvert par `activity_coverage` | Segments source `v0`, actifs dans `activity_spans`, inactifs ailleurs |
| `measured_spans` hors couverture | Segments source `v0-unmeasured`, inactifs, activité non mesurée |
| — | Application « Historique v0 », sans titre ni domaine |

Découpage : chaque session est coupée aux bornes des activités et de la
couverture (en temps monotone, même lancement et même époque), puis à chaque
minuit local. La durée d'un segment est sa longueur en microsecondes ; les
dates en millisecondes ne servent qu'à le situer.

Dans l'écran du soir, le temps actif v0 apparaît comme « Historique v0 », à
classer comme le reste ; le temps sans mesure d'activité n'est pas proposé
(aucune activité déduite) mais reste compté en temps de session (« dont … sans
mesure d'activité » dans Mesure brute). Pour l'attribuer, ajouter du temps à la
main.

## Critères d'acceptation

- Total des durées importées = total v0, à la microseconde, par jour local
  (vérifier au moins : total général, chaque mois, trois jours avec
  changement d'heure ou passage de minuit).
- Aucun chevauchement de durée créé ; aucune activité déduite d'une session.
- Import idempotent : le relancer ne crée pas de doublon.
- La base source n'est jamais modifiée.

## Mise en œuvre (17 décembre 2026)

- Code : `app/src-tauri/src/v0import.rs` ; colonne `segments.source` (schéma 10).
- Outil : `cargo run --bin import-v0 -- <base v0> <base Chronox>`. Il remplace
  tout l'historique importé en une transaction, et refuse si l'historique
  chevauche du temps capturé par le nouveau Chronox.
- Vraie base : `app/scripts/import-v0.ps1` (arrêt, sauvegarde, import,
  redémarrage), à lancer seulement avec l'accord de l'utilisateur.

Vérification sur copies (base v0 et base Chronox du 17/12) :

| Contrôle | Résultat |
|---|---|
| Total général | 1 386 524 386 771 µs (≈ 385 h 09) des deux côtés |
| Par mois | octobre, novembre, décembre identiques |
| Par jour local | 43 jours sur 43 identiques à la µs (contrôle Python indépendant) |
| Passage de minuit | 9 sessions coupées, totaux identiques |
| Changement d'heure | aucun dans l'historique (début le 31/10) ; couvert par un test (25/10) |
| Temps actif | 476 385 065 575 µs = total `activity_spans` |
| Relance | même résultat, aucun doublon |
| Source | empreinte SHA-256 inchangée |
| Temps capturé par le nouveau Chronox | 3 553 segments intacts |

Répartition : 1 122 071 s de session avec activité mesurée, 13 591 s sans
mesure (lancements 1 et 2), 250 863 s d'intervalles v1. Les chevauchements de
dates entre époques (10 cas, 2 s au plus) viennent de la v0 ; les durées ne se
chevauchent pas.
