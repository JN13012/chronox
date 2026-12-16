# Chronox

**Votre daily report et votre feuille de temps se remplissent tout seuls.**

Chronox enregistre en local ce sur quoi vous travaillez (application, fenêtre,
projet, commits). Chaque soir, vous relisez un brouillon (rapport du jour et
temps par projet) et vous le validez en une à deux minutes. Rien n'est partagé
sans votre accord.

Pour qui : équipes de 1 à 100 personnes (développeurs d'abord), freelances,
et usage personnel.

## État du projet

Reconstruction en cours. La version 0 (C++/Win32) est archivée ; la nouvelle
version (Tauri 2 + Rust + React/TypeScript) commence par un prototype
technique. Voir la [roadmap](docs/product/ROADMAP.md).

## Documentation

| Document | Contenu |
|---|---|
| [Stratégie](docs/product/STRATEGY.md) | Marché, cible, positionnement, offres, limites (performance, international) |
| [Roadmap](docs/product/ROADMAP.md) | Étapes, critères de sortie, état |
| [Décision 001 — stack](docs/decisions/001-stack-tauri-rust.md) | Choix technique et prototype de validation |
| [Décision 002 — absences et temps hors clavier](docs/decisions/002-temps-hors-clavier.md) | Veille, inactivité, présence, classement des absences |
| [Décision 003 — la boucle du soir d'abord](docs/decisions/003-boucle-du-soir-d-abord.md) | Ordre des étapes, le détail comme indice, ce que Chronox doit faire |
| [Règles de mesure](docs/spec/MEASUREMENT_RULES.md) | Spécification du cœur de capture |
| [Import v0](docs/spec/V0_IMPORT.md) | Format de l'ancienne base et règles d'import de l'historique |
| [Roadmaps de projet](docs/spec/PROJECT_ROADMAPS.md) | Étapes et échéances d'un projet, comparées au temps réel |

## Structure du dépôt

```text
app/    nouvelle application (Tauri 2 + Rust + React), voir app/README.md
docs/   documentation
```

L'ancienne version a été retirée du dépôt et du poste le 15 décembre 2026.
Elle reste consultable dans l'historique Git :

| Étiquette Git | Contenu |
|---|---|
| `v0-cpp-final` | Application C++/Win32 complète, ses tests et sa documentation |
| `cadrage-v1-archive` | Ancien cadrage produit/UX (ChatGPT) et prototype React, dans `legacy/cadrage-v1/` |

Exemple : `git show v0-cpp-final:src/core/activity_tracker.cpp`.

## Confidentialité

Pas de touches, de captures d'écran ni de contenu enregistrés. Données
stockées sur le poste. Pas de surveillance cachée ni de classement automatique
des personnes.

## Licence

Aucune licence n'est encore choisie. Les visuels des anciennes versions (images
générées, références) ne sont pas déclarés libres d'usage commercial.
