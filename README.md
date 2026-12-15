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
| [Règles de mesure](docs/spec/MEASUREMENT_RULES.md) | Spécification du cœur de capture |

## Structure du dépôt

```text
app/            nouvelle application (à venir)
docs/           documentation actuelle
legacy/
├── cpp-v0/     ancienne application C++/Win32, figée (étiquette v0-cpp-final)
└── cadrage-v1/ ancien cadrage produit/UX et prototype React (référence)
```

`legacy/` est conservé comme référence pendant le portage, puis sera retiré ;
l'étiquette Git `v0-cpp-final` garde la version 0 complète.

## Confidentialité

Pas de touches, de captures d'écran ni de contenu enregistrés. Données
stockées sur le poste. Pas de surveillance cachée ni de classement automatique
des personnes.

## Licence

Aucune licence n'est encore choisie. Les visuels de `legacy/` (images générées,
références) ne sont pas déclarés libres d'usage commercial.
