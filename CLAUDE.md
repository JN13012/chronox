# Chronox — instructions pour Claude

## Le projet

Chronox : suivi du temps automatique et local. Chaque soir, l'utilisateur
valide en 1 à 2 minutes un brouillon de daily report et de feuille de temps
par projet. Cible : équipes de 1 à 100 personnes (développeurs d'abord),
freelances, usage perso.

Avant toute tâche, lire [README.md](README.md) puis, selon le besoin :

- [docs/product/ROADMAP.md](docs/product/ROADMAP.md) : étape en cours et critères de sortie
- [docs/decisions/001-stack-tauri-rust.md](docs/decisions/001-stack-tauri-rust.md) : stack et prototype (§6)
- [docs/spec/MEASUREMENT_RULES.md](docs/spec/MEASUREMENT_RULES.md) : règles de capture, à respecter strictement
- [docs/spec/EVENING_REVIEW.md](docs/spec/EVENING_REVIEW.md) : écran du soir (étape 3)
- [docs/spec/ENRICHED_CAPTURE.md](docs/spec/ENRICHED_CAPTURE.md) : capture enrichie (étape 4)
- [docs/spec/V0_IMPORT.md](docs/spec/V0_IMPORT.md) : import de l'historique v0
- [docs/product/STRATEGY.md](docs/product/STRATEGY.md) : positionnement, limites produit

## État au 16 décembre 2026

- Ancienne version C++/Win32 retirée du dépôt et du poste. Référence :
  étiquette Git `v0-cpp-final` (`git show v0-cpp-final:<chemin>`).
- Étapes 1 à 3 codées dans `app/`, en vérification réelle. Prochaine :
  **étape 4, capture enrichie** (spec à valider).

## Stack

- Tauri 2 ; cœur en Rust (capture, SQLite via `rusqlite`, API Windows via la
  crate `windows`) ; interface React + TypeScript + Vite.
- Windows d'abord, macOS plus tard : isoler le code propre à chaque OS.
- La capture tourne dans le cœur Rust, **indépendamment de la fenêtre** ;
  la fenêtre peut être détruite quand elle est fermée.

## Environnement du poste

- Windows 11, PowerShell 5.1 et 7, Git Bash.
- Installés : Node 24, npm, .NET, Visual Studio Build Tools 2022 (MSVC),
  WebView2 Runtime.
- **Pas encore installé : Rust** (`rustup`). Demander avant d'installer.
- Les écritures dans `%LOCALAPPDATA%` / `%APPDATA%` et le registre HKCU faites
  depuis l'app Claude restent privées à l'app : passer par le terminal de
  l'utilisateur (`run_in_terminal`) pour ce qui doit être réel.

## Règles de travail

- Répondre et documenter en **français**, avec tutoiement. Code, identifiants
  et messages de commit en **anglais**, format `type: message`
  (`feat`, `fix`, `docs`, `chore`, `refactor`, `test`).
- Travailler sur une **branche**. Mode autonome (accord du 16 décembre 2026) :
  commiter et pousser sur `feat/tauri-prototype` sans demander chaque lot
  dont `cargo test`, `cargo clippy` et `npm run build` passent. Toujours
  demander avant : fusion dans `main`, pull request, installation, compte,
  achat, publication, modification de la vraie base hors migration.
- Garder la documentation courte : un document par sujet, mis à jour plutôt
  que dupliqué. Tenir à jour la colonne « État » de la roadmap. Toute décision
  structurante devient un fichier `docs/decisions/NNN-titre.md`.
- Pas de données simulées présentées comme réelles dans l'interface.
- Tester le cœur de mesure (`cargo test`) ; porter les cas de test v0 utiles.

## Confidentialité (non négociable)

- Jamais de frappes, contenus, captures d'écran ni URL complètes enregistrés.
- Pas de surveillance cachée, pas de score ni de classement automatique des
  personnes.
- Ne jamais commiter de base `.db`, de journal d'activité réel ni de fichier
  `.env`.
- Historique personnel v0 : `..\Chronox-archives-privees\v0-database\chronox.db`.
  Ne jamais le modifier ; travailler sur une copie.
