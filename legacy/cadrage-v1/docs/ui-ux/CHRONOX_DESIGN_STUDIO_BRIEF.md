# CHRONOX — Interactive Design Studio

Version 0.1 — préparation du prototype — 14 décembre 2026

## 1. Mandat et autorité

Créer une maquette web interactive locale de Chronox V1.0–V1.5, destinée à éprouver les compositions avant l'implémentation native. Elle ne constitue ni une migration technologique, ni un produit de production, ni un serveur Chronox Cloud. Les règles métier restent celles de CHRONOX_KPI_SPECIFICATION.md (ratifié en 02.8), et le périmètre reste celui de PRODUCT_ROADMAP.md. Le présent brief consigne les arbitrages postérieurs de composition ; en cas de contradiction sur la disposition, ils prévalent sur les dispositions anciennes, sans changer les règles de calcul. La consolidation des spécifications UX/KPI est prévue en 03.10. Les décisions déjà ratifiées ne sont pas à rouvrir sans motif. Les choix de réalisation et compositions restantes ci-dessous sont des propositions, non des validations anticipées.

## 2. Socle technique proposé

- React + TypeScript + Vite + CSS (variables, Flexbox/Grid), composants SVG pour les graphiques ou bibliothèque légère si nécessaire. Dépendances locales, aucune ressource distante obligatoire à l'exécution.
- Répertoire isolé `prototype/chronox-design-studio/` (à adapter au dépôt après inspection), exécutable avec `npm install` puis `npm run dev`. Build avec `npm run build`. Pas de modification du moteur C++20, de SQLite ou des migrations.
- Une coquille partagée (AppShell), sept routes/pages, un magasin de données simulées typées et des fonctions de calcul partagées. Les composants et tokens ne sont pas copiés page par page.
- Persistance locale facultative des réglages de démonstration via localStorage, avec remise à zéro ; pas de données réelles ni de secrets. Aucune capture d'écran, surveillance ou connexion aux applications de l'utilisateur.
- Les interfaces du prototype couvrent la cible V1 complète ; indiquer la version d'apparition des fonctions si pertinent. Ne pas confondre prototype et disponibilité des fonctionnalités natives.

## 3. Références et décisions transversales

| Référence | Statut | Usage |
|---|---|---|
| references/C4_dashboard.png | Composition ratifiée | Dashboard et ambiance E+F |
| references/H1_historique.png | Composition ratifiée | Tableau et panneau contextuel |
| references/A1_analyses.png | Composition ratifiée | Trois onglets, filtres et graphiques |
| references/CAL1_calendrier.png | Arbitrages ratifiés ; image non ratifiée | Calendrier mensuel ; corriger les incohérences |
| references/chronox_dashboard_reference.png | Référence artistique historique | Ne prévaut pas sur C4 ou décisions ultérieures |

- Desktop 1920×1080 de référence ; vérifier 1440×900, 1280×720, 1024×640 (cibles à confirmer). Cibles logiques : navigation 216/64 DIP, en-tête 64 DIP, marges 24 DIP, gaps 16 DIP, grille 12 colonnes. En web utiliser des dimensions CSS adaptatives ; la transposition native et DPI sera auditée.
- Navigation pleine hauteur, rétractable manuellement et automatiquement si nécessaire ; contenu vertical défilant, aucun débordement horizontal global. Barre de titre personnalisée représentée dans le prototype, sans prétendre reproduire les comportements Windows natifs dans le navigateur.
- Sept destinations : Vue générale, Historique, Analyses, Calendrier, Projets, Records et trophées, Paramètres. Profil en onglet d'accomplissements et éventuellement raccourci de bas de menu ; pas de huitième destination. Logo unique. En-tête permanent avec état, chronomètre de session distinct du total journalier, projet actif, sélecteur rapide, bouton contextuel Pause/Reprendre, accès mini-dashboard. Aucun bouton Stop additionnel.
- Univers E+F : même paysage, quatre éclairages (aube/jour/crépuscule/nuit), palette UI stable, mode auto/manuel, effets facultatifs. Fond provisoire via CSS/SVG ou asset existant autorisé ; pas de découpage des maquettes en composants bitmap. Pas de génération massive d'assets avant validation des compositions. Les textes et chiffres restent lisibles sur des surfaces contrôlées.

## 4. Contrat de composition par page

### Vue générale — C4 rationalisée

Deux KPI dominants seulement : aujourd'hui (temps, sessions, timeline intégrée) ; cette semaine (temps, moyenne journalière, sessions, jours actifs). Temps mois/année/total dans Analyses, total aussi dans Profil. Une seule visualisation d'activité récente à modes 7/14/30/90 jours, 30 par défaut ; moyenne glissante 7/30 jours, histogramme en mode semaine si choisi ; distinguer explicitement semaine calendaire et 7 jours glissants. Répartition hebdomadaire des projets V1.2 : barre segmentée, non attribué visible. Heatmap annuelle, dernières sessions et prochains trophées facultatifs, masqués par défaut ; objectifs seulement si activés ; records détaillés hors dashboard. Le retrait par défaut de la heatmap est une décision postérieure à C4. Les KPI et graphiques sont cliquables vers les détails avec filtres transmis. Pas de duplication de timeline ou de graphes décoratifs trompeurs.

### Historique — H1

Table regroupée par jour par défaut, colonnes configurables, sélection multiple et actions groupées, filtres date/projet/catégorie/origine et recherche ; résumé compact filtré. Panneau de détail fermé par défaut, ouverture sur sélection ; segments dépliables, provenance, modifications et audit. Journal global et par session. Édition de session active interdite avant clôture ; seules actions compatibles disponibles, pas de restauration d'une session non supprimée. Les fusions excluent les interruptions. Simuler ajout, correction, scission, fusion, suppression logique et restauration sans ambiguïté. Exports CSV/JSON de démonstration uniquement.

### Analyses — A1 rationalisée

Trois onglets : Activité & évolution (temps mois/année/total, moyennes calendaire et jours actifs, courbes, catégories et comparaisons), Sessions (nombre, moyenne, médiane, min/max, distributions), Rythme & habitudes (heatmap horaire, jour de semaine, variabilité, historique objectifs). Mois en cours par défaut proposé, filtres communs conservés, comparaison facultative et périodes exactes, granularité adaptée. Pas de quatrième onglet Projets ou Objectifs. Pas de comparaison redondante : une synthèse unique et série de comparaison quand activée. Couleurs neutres pour les variations. Statistiques détaillées des projets dans Projets ; filtre projet transversal dans Analyses. Courbe cumulative secondaire, jamais sur Vue générale.

### Calendrier — CAL1

Mois par défaut, quatre vues jour/semaine/mois/année. Jour/semaine : occupation réelle sur axe horaire, vides visibles, couleur projet ; mois/année : intensité horaire selon seuils fixes proposés dans KPI §6. Panneau de détail de date : total, sessions, timeline discontinue, projets, objectif si activé ; lien vers Historique filtré pour corriger. Corriger l'image CAL1 : futur sans activité fictive, 0 distinct de données inconnues, pas d'objectif incohérent, pas de timeline couvrant 24 h si total inférieur, couleurs et légende cohérentes. Aucun rendez-vous futur ni moteur de réservation dans Chronox V1.

### Projets et attribution — à composer dans le prototype (03.6)

Proposition : liste/arbre des espaces, projets, sous-projets, tâches ; détail avec durées directes et agrégées, catégorie, estimation facultative et segments associés ; filtre temporel. Un espace « Non attribué » pour la correction rapide. Gestionnaire de règles accessible depuis Paramètres > Activités ; accès contextuel depuis Projets. Attribution manuelle et automatique déterministe en V1.2, apprentissage par confirmation explicite, prévisualisation des changements rétroactifs, conflits non résolus non attribués, exclusions avant collecte, provenance et audit. Simuler uniquement les signaux. Aucun client/facturation/IA en V1.

### Records et trophées — à composer dans le prototype (03.7)

Proposition : onglets Records, Collection et Profil ; six collections dont MASTERMIND différée V2, six prestiges, pas d'XP ni classement, conditions et progression explicites, vitrine locale configurable. Catalogue et seuils encore ouverts : utiliser des exemples explicitement fictifs, sans figer la politique de déblocage.

### Paramètres — à composer dans le prototype (03.8)

Proposition : navigation interne par sections Général, Suivi, Activités, Apparence, Dashboard, Objectifs, Notifications, Raccourcis, Données, À propos. Configurer objectifs facultatifs, seuil de 5 min par défaut compté jusqu'au seuil, règles, exclusions, composants affichables, ambiance, réinitialisation. Ne pas simuler de permissions Windows effectivement acquises ni accès au stockage de production.

### Mini-dashboard — à composer dans le prototype (03.9)

Proposition : fenêtre simulée compacte, chronomètre, état, temps du jour, projet et Pause/Reprendre, retour à la fenêtre principale ; test des tailles et mode réduit. L'option native toujours au-dessus et les raccourcis globaux réels relèvent de l'audit et du développement natif.

## 5. Design Studio : outils d'itération (hors produit final)

Panneau activable et clairement séparé de l'interface produit : choix des quatre ambiances, intensité du fond, opacité des surfaces, accents, taille de police, densité, espacements, menu ouvert/fermé, visibilité des widgets, largeur de fenêtre simulée ; bascule fermeture du panneau et mode capture propre ; restauration des paramètres ; export/import JSON de configuration si utile. Ne pas transformer ces commandes de design en fonctionnalités produit non validées. Utiliser des tokens partagés, une seule source de vérité pour les dimensions et couleurs. Les décisions retenues migrent ensuite dans le Design System (phase 06).

## 6. Données et interactions

Créer un jeu de démonstration cohérent et déterministe avec une date de référence affichée, par exemple 13 décembre 2026 en fin de journée ; inclure sessions, intervalles, segments, projets, catégories, objectifs, états inconnus, jours à zéro et futur. Les chiffres dérivent de ces données, pas de chaînes indépendantes. Les valeurs 10h03 et 82h30 peuvent servir de cible de démonstration, à condition de réconcilier sessions, périodes, moyennes et projets. Ne pas inventer l'historique réel de l'utilisateur. Simuler le temps actif et les mutations localement, sans démarrer de suivi système. Prévoir jeu vide et jeu de données partiel. Les corrections doivent actualiser les agrégats, les filtres et les vues liées ; les fonctionnalités non simulées doivent être annoncées, jamais présentées comme réelles.

## 7. Séquence de réalisation et critères de sortie

| Lot | Contenu | Validation attendue |
|---|---|---|
| DS-0 | Scaffold, AppShell, tokens provisoires, jeu de données partagé, panneau Studio minimal | Navigation et build, aucune ressource externe obligatoire |
| DS-1 | C4 rationalisée | Deux KPI, aucune redondance, interactions de base |
| DS-2 | H1, A1, CAL1 | Corrections de maquettes, filtres et navigation contextuelle cohérents |
| DS-3 | Projets, attribution hybride simulée | Composition 03.6 et validation explicite |
| DS-4 | Records/trophées/profil, Paramètres, mini-dashboard | Compositions 03.7–03.9 validées |
| DS-5 | Consolidation 03.10 et validation 04 | Références propres, doc mise à jour, tests interactifs et tailles |

La première réalisation vise DS-0 + DS-1 ; ne pas développer toutes les pages en détail avant validation de la coquille et du dashboard. Des routes provisoires signalées comme telles sont acceptables dans le studio. Les phases 05–06 remplacent ensuite les assets temporaires, figent les tokens et contrats d'interaction. Les phases 07–09 gardent leur rôle d'audit, implémentation C++ et validation native.

Critères de sortie : sept destinations navigables, aucun doublon de navigation, aucune donnée contradictoire entre vues pour un même filtre, pas de débordement horizontal global aux tailles cibles, clavier/focus lisibles, contrastes vérifiés, contrôles essentiels simulés, réinitialisation fiable, build réussi. Produire captures de référence aux tailles validées, inventaire composants/assets, liste des écarts et décisions ouvertes. Aucun résultat de test n'est revendiqué avant exécution.

## 8. Limites et décisions ouvertes

Le code Chronox et le schéma SQLite ne sont pas audités. Stack et organisation du prototype, dimensions exactes, détails des contrôles, catalogue des trophées, accessibilité et budgets de performance restent à valider. Les contraintes natives (Win32, Direct2D, DPI, barre de titre, raccourcis globaux et signaux Windows) ne sont pas démontrées par le prototype web. Les changements de présentation UX/KPI seront intégrés à leurs documents en 03.10 ; la roadmap est actualisée maintenant. Ne pas élargir le périmètre V1 à la facturation, au cloud, à l'IA avancée ou aux réservations LaBonneIA.
