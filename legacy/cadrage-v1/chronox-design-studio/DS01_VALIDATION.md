# Validation DS-0 + DS-1 — version 0.1.0

## Entrées

Le dossier CHRONOX_DESIGN_STUDIO_PREPARATION a été ouvert et ses 10 empreintes vérifiées. Le brief prévaut pour les compositions postérieures aux spécifications KPI/UX, qui restent conservées sans modification. C4 est la référence de style ; les écarts identifiés sont corrigés (navigation unique, pas de Stop, jour/semaine seulement, timeline unique, moyenne glissante, projets segmentés, heatmap masquée par défaut).

## Résultat

| Exigence | Disposition |
|---|---|
| AppShell, sept destinations | Réalisé ; six destinations hors dashboard provisoires |
| Données partagées | 10h03 jour, 82h30 semaine, 50 sessions uniques, moyenne affichée 11h47 ; départ 13/12/2026 22:36:18 CET |
| Pause/reprise | Simulation, clôture puis nouvelle session |
| Sélecteur de projet | Simulation, changement de segment sans changer d'identité de session |
| Graphique | Fenêtres glissantes 7/14/30/90j, moyenne 7/30j ; 7j histogramme, autres courbes |
| Navigation contextuelle | Transmission du contexte aux destinations provisoires |
| Widgets | Projets, heatmap, sessions, objectif et exemple de trophée ; derniers quatre masqués au départ |
| Studio | Ambiance, accent, opacité, intensité, texte, densité, espacements, menu, largeur, widgets, jeux de données, import/export/reset |
| Persistance | localStorage si disponible, export JSON portable ; persistance sur poste réel à tester |
| Assets | SVG temporaire, logo orbital provisoire, icônes SVG, pas de bitmap de composants |
| Responsive | 1920×1080, 1440×900, 1280×720, 1024×640 : aucun débordement horizontal constaté ; défilement vertical prévu |

## Vérifications réellement exécutées

- TypeScript : transpilation de tous les modules du prototype, vérification stricte indépendante de model.ts et preferences.ts.
- Tests du modèle : total exact, somme des segments égale au total, non-chevauchement, compteurs, changement de projet, pause/reprise et couverture connue/inconnue/future.
- Chromium : navigation, filtres, contexte transmis, widgets, modes de données, session, export et import valide/invalide, reset, tailles et captures, absence d'erreur JavaScript et de requête HTTP(S) distante lors du test.
- Les tests ont révélé un chevauchement de huit minutes dans les données initiales et une erreur d'import liée au pooling des événements React 16. Les deux sont corrigés ; les tests finaux passent.

## Limites / décisions non définitives

- Registre npm inaccessible ; build Vite et vérification de types React complète non exécutés. HTML autonome compilé et testé avec les runtimes locaux React 16.0.0 et ReactDOM 16.0.1 (uniquement hors production). Le code source cible React 18, API de rendu compatible historique. Aucune équivalence avec l'application native n'est revendiquée.
- Le navigateur du conteneur interdit la navigation `file:` et localhost. Les tests chargent les octets du HTML via Playwright. Vérification du lancement réel par double-clic et persistance locale après rechargement à effectuer sur Windows. Aucun audit accessibilité exhaustif ; focus visibles et contrôles clavier élémentaires seulement.
- UTC+01 fixe sur la période fictive novembre–décembre 2026 ; pas d'implémentation générale des fuseaux IANA/DST ni moteur de suivi système. Le modèle de démonstration exclut les chevauchements, les corrections métier avancées ne sont pas développées. Les calculs sont en millisecondes ; l'affichage tronque à la minute (la somme des valeurs affichées peut différer d'une minute ou deux du total exact).
- Le paysage, le logo, les icônes, les couleurs, la densité et les proportions sont provisoires. Les quatre ambiances utilisent le même SVG et des filtres CSS ; pas de quatre fonds photoréalistes définitifs. La largeur simulée est limitée à la fenêtre réelle. Le panneau Studio flotte au-dessus de la maquette, il ne change pas la géométrie du produit.
- Les données et noms de projets sont des exemples, non une collecte réelle. Les objectifs/trophées sont des démonstrations facultatives. La date de référence est fixe au départ puis avance dans la simulation. Les captures n'ont pas valeur de spécification contractuelle.
- Le dépôt natif et la base SQLite n'ont pas été audités ni modifiés. Les documents canoniques seront consolidés en DS-5 / 03.10.

## Verdict

DS-0 + DS-1 : prototype de conception disponible, **à ratifier par le pilote**, avec réserve de vérification du build Vite et de l'ouverture locale sur Windows. DS-2 reste hors de cette livraison.
