# CHRONOX — Interactive Design Studio

Prototype DS-0 / DS-1, version 0.1.0. Maquette web, non destinée à la production.

## Ouvrir la maquette

Ouvrir `CHRONOX_Interactive_Design_Studio.html` dans Edge, Chrome ou Firefox, après extraction. Tout est incorporé dans le fichier : aucun téléchargement de ressources ni serveur nécessaire. Si une politique locale bloque les pages `file:`, servir le dossier avec `python -m http.server 8080` puis ouvrir `http://localhost:8080/CHRONOX_Interactive_Design_Studio.html`. Le bouton **Studio** (barre supérieure, à droite) ouvre le panneau d'itération. Le mode capture propre ferme le panneau. Le stockage des préférences dépend de la disponibilité de localStorage ; utiliser export/import JSON pour une sauvegarde portable.

## Modifier le code

Source React / TypeScript / Vite, conçue pour React 18.3.1. Avec Node.js 22 et accès npm :

```sh
npm install
npm run dev
npm run build
```

Le registre npm était inaccessible dans l'environnement de réalisation (EAI_AGAIN). L'installation des dépendances modernes, le verrouillage npm et le build Vite n'ont donc pas été exécutés. Le fichier autonome est une compilation TypeScript locale avec un runtime de compatibilité React 16.0.0 / ReactDOM 16.0.1 préinstallé, uniquement pour tester le prototype hors ligne. Ne pas utiliser cette version ancienne en production. Le fichier HTML autonome est généré par `npm run build:offline` (TypeScript disponible). Les scripts de test acceptent `TS_COMPILER` si le compilateur n'est pas résolu via npm. Pas de dépendance distante à l'exécution.

## Structure

- `src/main.tsx` : AppShell, navigation, contrôles de session, Studio et dashboard ; six routes provisoires.
- `src/model.ts` : modèle de sessions et segments, agrégations et jeu de données déterministe.
- `src/preferences.ts` : tokens provisoires, validation import et persistance facultative.
- `src/styles.css` : compositions, responsive et états.
- `public/assets/landscape.svg` : paysage vectoriel temporaire, généré par `scripts/make-landscape.py` ; quatre éclairages CSS.
- `tests/` : tests du modèle, tests Chromium, captures aux quatre tailles, résultats.
- `preparation/` : corpus initial et références visuelles, conservés sans modification ; SHA-256 vérifiés.
- `DS01_VALIDATION.md` : bilan, limites et décisions.

## Test reproductible

`node tests/model_test.cjs` (TypeScript local). `python tests/browser_test.py` (Playwright et Chromium installés ; adapter le chemin du binaire si nécessaire). Ce test charge le contenu HTML directement dans Chromium car les politiques du conteneur bloquent la navigation file:// et localhost. L'ouverture normale du fichier et la persistance réelle à travers un rechargement restent à vérifier sur le poste utilisateur.

## Périmètre et prochaine étape

DS-0/DS-1 seulement. Aucune connexion au moteur Windows, à SQLite, au cloud ni à LaBonneIA. Le prototype ne suit pas l'activité réelle. Les pages H1/A1/CAL1 et les autres destinations restent signalées comme provisoires jusqu'à DS-2 et suivants. Le mini-dashboard est un aperçu uniquement. Valider la composition et les tokens avant de commencer DS-2.
