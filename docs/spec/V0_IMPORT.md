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
| `session_intervals` | Segments de session, source `v0-legacy`, sans activité ni contexte |
| `measured_spans` | Segments de session, source `v0` |
| `activity_spans` | Temps actif de ces segments |
| `activity_coverage` | Couverture de mesure de l'activité |
| — | Pas de contexte (application, fenêtre) ni d'attribution : ces périodes apparaissent comme « non attribuées », sans contexte |

## Critères d'acceptation

- Total des durées importées = total v0, à la microseconde, par jour local
  (vérifier au moins : total général, chaque mois, trois jours avec
  changement d'heure ou passage de minuit).
- Aucun chevauchement de durée créé ; aucune activité déduite d'une session.
- Import idempotent : le relancer ne crée pas de doublon.
- La base source n'est jamais modifiée.
