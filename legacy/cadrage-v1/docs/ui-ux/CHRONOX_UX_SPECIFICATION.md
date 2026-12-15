# Chronox — Spécification UX

| Métadonnée | Valeur |
|---|---|
| Version | 2.1 |
| Date | 2026-12-14 |
| Phase | 02.8 — Alignement du cadrage UX V1 |
| Statut | Cadrage 2.0 ratifié en 01.9 ; alignement phase 02 à ratifier |
| Périmètre | V1.0–V1.5 ; ne décrit pas l'état du code existant |
| Références | [Vision](../product/PRODUCT_VISION.md) · [Roadmap](../product/PRODUCT_ROADMAP.md) · [KPI](CHRONOX_KPI_SPECIFICATION.md) |
| Direction artistique | Data Intelligence × Cinématique spatiale (E + F) |

## 1. Objet et principes

Chronox V1 doit évoluer d'un outil de suivi des sessions vers un tableau de bord personnel d'activité temporelle, précis, premium et léger, incluant la mesure du temps par projet et un profil local. La richesse analytique doit servir la compréhension des données, sans introduire de complexité inutile. La vision globale Work Intelligence couvre à terme l'intelligence contextuelle, les rapports, la facturation et la collaboration ; ces modules sont hors périmètre V1. La roadmap définit les incréments et les fondations architecturales approuvés.

- **Data-first** : priorité aux données utiles, aux périodes explicites et à la lisibilité.
- **Premium** : identité spatiale distinctive, surfaces sombres, typographie soignée, effets maîtrisés.
- **Non intrusif** : objectifs, notifications, catégories et projets facultatifs ; aucune gamification excessive.
- **Local-first** : conserver le fonctionnement local et la légèreté native ; aucune dépendance réseau introduite par la refonte sans décision distincte.
- **Intégrité** : ne pas confondre temps enregistré, travail effectif et productivité ; préserver l'historique et la traçabilité des corrections.
- **Accessibilité** : lisibilité, contraste, navigation clavier et adaptation aux dimensions de fenêtre.

Convention : **VALIDÉ** désigne un arbitrage explicitement approuvé ; **CIBLE UX** désigne une proposition issue du cadrage, intégrée à la cible sous réserve de validation finale ; **OUVERT** désigne une décision à préciser lors d'une phase ultérieure. Aucun de ces statuts n'atteste une implémentation.

## 2. Registre des arbitrages validés

| ID | Domaine | Décision validée |
|---|---|---|
| UX-001 | Direction artistique | Combiner la richesse analytique E avec le style cinématique F : planète, montagnes et espace. |
| UX-002 | Navigation | Six pages principales (historique ; remplacé par UX-033). |
| UX-003 | Objectifs | Objectifs facultatifs. |
| UX-004 | Records | Records personnels et jalons historiques. |
| UX-005 | Personnalisation | Composants affichables ou masquables. |
| UX-006 | Apparence | Ambiance évolutive selon l'heure. |
| UX-007 | Historique | Modification et suppression avec journal des corrections. |
| UX-008 | Objectifs | Objectifs journalier, hebdomadaire et mensuel indépendants. |
| UX-009 | Calendrier | Quatre vues : jour, semaine, mois et année. |
| UX-010 | Jalons | Paliers horaires, nombre de sessions et jours actifs. |
| UX-011 | Notifications | Notifications facultatives pour les objectifs et jalons. |
| UX-012 | Activités | Catégories et projets facultatifs. |
| UX-013 | Export | CSV et JSON. |
| UX-014 | Sessions | Suivi automatique et pause/reprise manuelle. |
| UX-015 | Suppression | Suppression logique et restauration. |
| UX-016 | Catégorisation | Attribution manuelle et règles automatiques facultatives ; report V2 historique supersédé en 02.7 (UX-034). |
| UX-017 | Disposition | Masquage et réorganisation automatique des composants. |
| UX-018 | Navigation | Menu latéral rétractable. |
| UX-019 | Affichage réduit | Mini-dashboard flottant facultatif. |
| UX-020 | Clavier | Raccourcis internes et globaux configurables. |
| UX-021 | Univers | Même paysage avec quatre éclairages. |
| UX-022 | Évolution | Quatre ambiances avec transitions douces. |
| UX-023 | Animation | Animations subtiles facultatives. |
| UX-024 | Apparence | Mode automatique et sélection manuelle. |
| UX-025 | Palette | Palette UI fixe, environnement évolutif. |
| UX-026 | Logo | Horloge orbitale et planète. |

### 2.1 Évolutions validées après la version 1.0

| ID | Domaine | Décision validée en 01.7–01.8 |
|---|---|---|
| UX-027 | Périmètre | V1 Personal Performance, livraisons incrémentales V1.0–V1.5 ; V2–V5 hors réalisation immédiate. |
| UX-028 | Organisation | Projets, sous-projets, tâches et catégories facultatifs en V1. |
| UX-029 | Attribution | Distinction entre sessions et segments d'activité ; attribution manuelle en V1, enrichie par UX-034. |
| UX-030 | Accomplissements | Trophées et profil local en V1 ; moteur extensible. |
| UX-031 | Autonomie | Monolithe local-first ; cloud facultatif pour les usages personnels, infrastructure différée. |
| UX-032 | Intégrité | Préservation des données, migration sécurisée, séparation métier/UI. |
| UX-033 | Navigation (01.9) | Sept destinations, Projets en V1.2, Profil rattaché à Records et trophées. |
| UX-034 | Attribution (02.7) | Attribution hybride V1, manuelle et règles déterministes, apprentissage des associations sur confirmation ; extensions et IA en V2. |

Les 32 arbitrages historiques sont conservés, avec évolution explicite de UX-002, UX-016 et UX-029. Les décisions phase 02 sont détaillées dans CHRONOX_KPI_SPECIFICATION.md ; les principes architecturaux dans PRODUCT_ROADMAP.md.

## 3. Architecture de navigation

**VALIDÉ — UX-002, UX-018.** Les six destinations historiques restent nécessaires, sans pages principales séparées pour les tendances ou les objectifs. **VALIDÉ EN 01.9** : ajouter une destination Projets (V1.2) et faire évoluer Records en « Records et trophées », avec un onglet Profil (V1.3). Cela porte la cible à sept destinations principales sans créer une huitième page Profil. Les autres pages restent inchangées :

| Page | Responsabilité | Destination des interactions |
|---|---|---|
| Vue générale | Comprendre l'activité actuelle et récente en quelques secondes. | Point d'entrée principal. |
| Historique | Explorer et corriger les sessions individuelles. | Session, liste filtrée, journal de correction. |
| Analyses | Étudier les tendances, comparaisons et distributions. | Période, série et filtre transmis. |
| Calendrier | Explorer l'activité dans le temps. | Jour, semaine, mois, année. |
| Projets (V1.2) | Organiser les projets, sous-projets, tâches et temps attribué. | Projet, tâche et segments filtrés. |
| Records et trophées | Consulter les records, jalons, trophées et le profil local. | Détail et contexte du record ou jalon ; profil. |
| Paramètres | Configurer Chronox. | Apparence, suivi, objectifs, données et personnalisation. |

**CIBLE UX.** Le menu latéral est rétractable ; en mode réduit, les icônes restent accessibles et identifiables. Les états de navigation et de filtrage doivent être préservés lors d'un retour contextuel. Les objectifs sont configurés dans Paramètres et consultables dans Vue générale ou dans la vue analytique pertinente.

## 4. Spécification fonctionnelle par page

### 4.1 Vue générale — pilotage quotidien

**CIBLE UX.** Organiser les composants par priorité, sans figer encore leur position exacte.

| Composant | Priorité | Période |
|---|---|---|
| Chronomètre et état de session | Essentielle | Session active |
| Temps enregistré aujourd'hui | Essentielle | Jour courant |
| Temps enregistré cette semaine | Essentielle | Semaine courante |
| Temps enregistré ce mois, cette année, depuis le début | Haute | Périodes fixes, explicitement nommées |
| Moyenne journalière et nombre de sessions | Haute | Période explicitement indiquée |
| Timeline de la journée | Haute | Jour courant |
| Activité journalière et moyenne glissante | Haute | 30 jours par défaut, 7/14/30/90 ; moyennes glissantes 7/30 jours |
| Histogramme hebdomadaire | Haute | Semaine sélectionnée, courante par défaut |
| Heatmap annuelle | Haute | Année sélectionnée, courante par défaut |
| Dernières sessions | Haute | Liste récente |
| Aperçu des records | Moyenne | Historique ou période explicitement nommée |
| Durée moyenne des sessions | Moyenne | Période explicitement indiquée |
| Progression des objectifs | Facultative | Jour/semaine/mois si configurés |
| Répartition du temps par projet (V1.2) | Facultative | Période explicite, non-attribué inclus |

Les heures du jour et de la semaine dominent visuellement. Les KPI principaux et le contrôle de session restent accessibles. Les autres composants peuvent être masqués avec réorganisation automatique, sans glisser-déposer libre (UX-005, UX-017).

La courbe cumulative n'est pas le graphique principal : elle est déplacée vers Analyses. Le diagramme circulaire de la maquette n'est pas une exigence ; privilégier des statistiques exploitables, sauf si une répartition catégorielle a un sens.

### 4.2 Historique — sessions et corrections

**VALIDÉ — UX-007, UX-012, UX-013, UX-015, UX-016, UX-029.** Consulter, catégoriser, modifier, supprimer logiquement et restaurer les sessions ; conserver un journal des corrections ; proposer CSV et JSON. L'attribution est hybride en V1 et s'applique à une session entière ou à des segments ; les règles locales déterministes sont facultatives, les extensions et l'inférence avancée sont différées à V2.

**CIBLE UX :** liste chronologique, regroupement par jour, filtres temporels et recherche, tri par date/durée, détail dans un panneau latéral. Une session affiche ses horaires, sa durée, son état, sa provenance si disponible, ses segments, catégories, projets et tâches facultatifs. Le détail permet de scinder et réattribuer les segments sans créer de temps ni augmenter artificiellement le nombre de sessions.

Le journal présente au minimum la nature et la date de l'opération ainsi que les valeurs avant/après pertinentes. La restauration est accessible sans supprimer l'historique des corrections. Une suppression est distincte d'une destruction définitive. Les modalités de persistance et de recalcul sont à définir aux phases KPI et audit technique.

### 4.3 Analyses — intelligence statistique

**CIBLE UX :** heures journalières, moyennes glissantes 7 et 30 jours, comparaisons entre périodes, courbe cumulative, distribution des durées de sessions, activité moyenne selon le jour de semaine, activité par tranche horaire, durée moyenne et médiane des sessions, régularité. Les catégories et projets pourront servir de filtres et d'axes d'analyse lorsqu'ils sont renseignés, sans pénaliser les sessions non classées.

Les agrégations et unités évoluent selon la période : activité horaire pour une journée, journalière pour semaine/mois, mensuelle pour année ; granularité historique à préciser. Les données manquantes ne doivent pas être confondues avec une activité nulle.

### 4.4 Calendrier — exploration temporelle

**VALIDÉ — UX-009.** Quatre vues :

| Vue | Présentation cible |
|---|---|
| Jour | Timeline détaillée avec sessions et interruptions. |
| Semaine | Répartition des sessions sur sept jours. |
| Mois | Grille calendaire avec durée et intensité quotidiennes. |
| Année | Heatmap calendaire, une case par jour, alignement réel des dates. |

Les vues supportent la navigation précédent/suivant et l'accès au jour détaillé. La heatmap doit gérer les années bissextiles et les semaines partielles sans confondre les cases hors période avec des journées à zéro.

### 4.5 Projets — organisation du travail (V1.2)

**VALIDÉ — UX-028, UX-029.** La V1 permet d'attribuer manuellement ou par règles déterministes du temps à des projets, sous-projets, tâches et catégories facultatives. Un utilisateur peut conserver l'ensemble de ses activités non attribuées.

**CIBLE UX, à préciser en composition :** vue de liste et détail projet ; créer, renommer et archiver les éléments de la hiérarchie ; consulter les durées directes et agrégées, les tâches, la part non attribuée et les sessions/segments associés ; filtrer par période. Les catégories transversales ne constituent pas une deuxième comptabilisation du temps. Le panneau de session permet de répartir une session entre plusieurs activités. Les modifications d'attribution doivent être traçables dès leur introduction. L'archivage préserve l'accès historique et désactive les règles concernées. Espaces locaux multiples facultatifs, sous-projets imbriqués, tâches simples avec statut, catégories personnalisables, tags multiples et estimations horaires facultatives. Sélecteur rapide et raccourci global, correction et segmentation après session. Afficher l'origine de l'attribution, le mode manuel/automatique et les conflits ; proposer la mémorisation d'une association uniquement sur confirmation.

Le modèle logique sessions/segments est défini dans PRODUCT_ROADMAP.md. La granularité, les règles de comptage, la réconciliation et les cas limites sont spécifiés dans CHRONOX_KPI_SPECIFICATION.md. Pas de gestion des clients, de tarif, de rapport généré par IA, de collecteur contextuel avancé ni de gestion d'équipes en V1.

### 4.6 Records et trophées — accomplissements et profil (V1.3)

**VALIDÉ — UX-004, UX-010.** Records personnels et jalons basés sur les heures cumulées, le nombre de sessions et les jours actifs.

**CIBLE UX :** meilleure journée, semaine, mois et plus longue session ; détail de la date, de la valeur et de la période. Les paliers horaires proposés sont 100, 250, 500, 1 000, 2 500, 5 000 et 10 000 heures. Les paliers de sessions et jours actifs restent à définir. Aucun classement compétitif ni niveau artificiel n'est requis.

**VALIDÉ — UX-030.** Trophées et profil local. Cible UX : collection de trophées obtenus/verrouillés, progression vers les jalons, date et critères d'attribution, profil local avec sélection d'accomplissements à mettre en avant. Les records sont descriptifs ; les trophées ne doivent pas récompenser le dépassement de limites de travail. En V1, seules des mesures disponibles et vérifiables déclenchent des trophées (jalons cumulés, sessions, jours actifs, objectifs selon règles à valider). Six collections thématiques validées, cinq exploitables en V1 et MASTERMIND en V2 ; projets terminés déclarés et qualité d’attribution selon règles vérifiables. Six prestiges visuels, noms anglais, sans XP, jours actifs cumulés, déblocage rétroactif et retrait tracé après correction. Avatar, bannière, titre et vitrine personnalisables ; progression facultative au dashboard. Voir la spécification KPI pour les conditions, le catalogue exact reste à définir. Profil public et classement mondial hors V1.

### 4.7 Paramètres — configuration

| Section | Contenu cible |
|---|---|
| Général | Démarrage, langue, comportement. |
| Suivi | Détection d'activité, interruptions, pause/reprise. |
| Activités | Catégories, attribution manuelle et gestionnaire de règles locales V1.2 : créer, modifier, tester, activer/désactiver, supprimer ; prévisualiser toute rétroactivité et confirmer. Exclusions de confidentialité avant collecte. |
| Apparence | Ambiance automatique/manuelle, effets, désactivation du paysage. |
| Dashboard | Visibilité des composants, restauration de la disposition par défaut. |
| Objectifs | Objectifs horaires jour/semaine/mois indépendants et facultatifs, planning journalier par jour de semaine, historique des cibles et modifications tracées. |
| Notifications | Activation facultative des notifications d'objectifs et jalons. |
| Raccourcis | Configuration des raccourcis internes et globaux. |
| Données | Stockage, sauvegarde, exports CSV/JSON. |
| À propos | Version et informations techniques. |

La disponibilité réelle des options générales et de sauvegarde sera vérifiée dans le dépôt. Les catégories, projets et objectifs ne doivent jamais être obligatoires pour démarrer ou continuer le suivi.

## 5. Contrats d'interaction UX

### 5.1 Navigation contextuelle

| Interaction | Destination cible |
|---|---|
| Clic sur KPI du jour | Calendrier, journée correspondante. |
| Clic sur KPI semaine/mois/année/total | Analyses, période correspondante. |
| Clic sur une barre journalière, un point ou une case de heatmap | Calendrier, journée correspondante. |
| Clic sur une session | Panneau de détail de la session. |
| Clic sur un record/jalon | Détail et contexte dans Records. |
| Clic sur un objectif | Progression et accès à la configuration. |
| Clic sur un projet ou une tâche | Détail filtré sur la période concernée. |
| Clic sur un trophée | Critère, progression, date et provenance disponibles. |

Le contexte temporel est transmis ; revenir à la vue précédente restaure ses filtres. Un survol affiche la date et les valeurs pertinentes ; le clavier offre un accès équivalent. Les légendes de séries permettent leur masquage lorsque cela est pertinent.

### 5.2 Périodes et filtres

Les KPI permanents du dashboard affichent les périodes courantes et ne sont pas modifiés par le filtre de la zone analytique. Les composants filtrables indiquent explicitement leur intervalle. Les vues analytiques acceptent les périodes jour, semaine, mois, année, total et intervalle personnalisé. Les fenêtres comparées doivent être équivalentes lorsqu'une période est incomplète.

### 5.3 Suivi et mini-dashboard

**VALIDÉ — UX-014, UX-019, UX-020.** Le suivi automatique est conservé avec pause/reprise manuelle. Les raccourcis sont configurables, y compris globalement. Le mini-dashboard flottant est facultatif.

**CIBLE UX :** le mini-dashboard privilégie le chronomètre, le statut de session, les heures du jour et la pause/reprise ; les contrôles doivent présenter un état explicite et cohérent entre toutes les surfaces. Les conflits de raccourcis, transitions du moteur et cas de pause automatique/manuelle seront arbitrés à partir du code existant. Ne pas modifier le moteur sans validation d'impact.

### 5.4 États et accessibilité

Cibles à détailler dans le Design System : normal, survol, focus clavier, pressé, sélectionné, désactivé ; absence de données, erreur et chargement lorsqu'applicables ; distinction des états actif, en pause et inactif. Les actions destructives ou modifiant l'historique doivent être explicites. Les graphiques ne reposent pas exclusivement sur la couleur. Aucun effet décoratif ne doit empêcher la lecture ni l'interaction.

## 6. Direction artistique évolutive

**VALIDÉ — UX-001, UX-006, UX-021 à UX-026.** Identité E + F : même paysage de montagnes extraterrestres et même planète, quatre éclairages, transitions douces, animations subtiles facultatives, mode automatique et manuel, palette UI fixe, logo horloge orbitale/planète.

### 6.1 Ambiances horaires

| Ambiance | Plage locale proposée | Traitement |
|---|---|---|
| Aube | 06:00–09:00 | Violet doux, horizon rosé. |
| Journée | 09:00–17:00 | Bleu profond et cyan froid. |
| Crépuscule | 17:00–21:00 | Violet/magenta, reflets orangés. |
| Nuit | 21:00–06:00 | Noir profond, étoiles, halo violet. |

Les horaires exacts et le fondu de deux secondes sont des propositions, non des arbitrages explicites. Les assets doivent conserver un cadrage et des éléments géométriques identiques afin de permettre les transitions. Cibles UX : possibilité de désactiver le paysage, de réduire son intensité et d'utiliser un mode faible consommation ; aucune animation permanente imposée. L'effet de parallaxe éventuel n'est pas requis.

### 6.2 Palette de référence (provisoire)

| Token conceptuel | Couleur | Usage |
|---|---|---|
| `background` | `#080B14` | Noir spatial |
| `surface` | `#111827` | Bleu graphite |
| `accent` | `#8B5CF6` | Violet signature, sélection |
| `active` | `#22D3EE` | Cyan, session active et données |
| `accent_secondary` | `#D946EF` | Magenta |
| `text_primary` | `#F1F5F9` | Blanc froid |
| `text_secondary` | `#94A3B8` | Gris bleuté |
| `achievement` | `#F5C76B` | Or, records et jalons |

Les contrastes, la typographie, les dimensions, les couleurs sémantiques et les composants seront finalisés au Design System. Les surfaces analytiques restent visuellement stables malgré les changements d'ambiance.

### 6.3 Intensité par page

Vue générale : forte ; Records et trophées / Profil : maximale ; Analyses et Calendrier : modérée ; Historique et Paramètres : faible. Pour Projets, une intensité faible à modérée est proposée. L'intensité est une intention artistique et non une valeur d'opacité. La décoration doit rester derrière les données et non les gêner.

### 6.4 Référence visuelle et ressources futures

Maquette retenue : `references/chronox_dashboard_reference.png` (image conceptuelle E + F, à versionner avec cette spécification). Elle n'est ni une capture de l'application, ni une source de données réelles, ni une spécification pixel-perfect. En cas de conflit, les arbitrages UX validés priment sur l'image.

| Ressource | Format cible proposé | Statut |
|---|---|---|
| `background_dawn`, `background_day`, `background_dusk`, `background_night` | Images 16:9, cible 3840 × 2160 ; format final à définir | Nécessaires, non produites |
| `chronox_logo.svg` | Vectoriel | Nécessaire, non produit |
| `chronox.ico` | ICO multi-résolution | Nécessaire, non produit |
| Icônes de navigation | Vectorielles, cohérentes et sous licence compatible | Nécessaires, sélection à faire |
| `planet.png`, `mountains.png` | PNG transparent | Optionnels, selon les compositions |
| Ressources trophées et profil | Vectoriel ou PNG transparent selon style | À définir après catalogue et maquettes |

Les assets définitifs seront produits après validation des compositions et des maquettes. Les boutons, cartes, graphiques et données ne sont pas des images pré-rendues : ils doivent être des composants dynamiques développés en code.

## 7. Périmètre et garde-fous techniques

La cible V1 reste une application native locale, en monolithe modulaire. Le maintien de C++20, Win32, Direct2D et SQLite est validé ; la conformité de cette pile, de DirectWrite/WIC et du modèle proposé au dépôt réel devra être vérifiée par Copilot avant implémentation. Aucune migration de framework, modification du moteur de suivi ou refonte du stockage n'est autorisée implicitement par ce document. Une évolution de schéma nécessaire aux fonctions validées devra faire l'objet d'une migration explicitement conçue et testée, préservant les données.

Copilot doit distinguer fonctionnalités existantes, modifications UI et fonctionnalités nouvelles. Les écrans doivent consommer des données réelles ; aucun chiffre fictif provenant de la maquette ne doit être injecté dans l'application. L'audit technique vérifiera notamment le DPI, le redimensionnement, les performances, le stockage, la compatibilité des exports et les tests de non-régression. Les contraintes de build et de publication seront confirmées contre les règles du dépôt.

### 7.1 Frontières de version

V1.0 à V1.5 suivent les livraisons décrites dans PRODUCT_ROADMAP.md. Les écrans définitifs de la V1 peuvent être conçus ensemble, mais chaque incrément doit rester utilisable et préserver les fonctions existantes. Ne pas exposer de fonctions fictives ou de boutons sans action. Toute fonctionnalité nouvelle doit être reliée à son incrément et à des critères de validation.

Hors V1 : extensions IDE/navigateur, analyse Git et contexte avancés, LLM, daily/weekly reports générés, gestion des clients et facturation, cloud et collaboration, RH/management, profil public, portages mobiles et multiplateformes. Préparer uniquement les frontières métier et le modèle local nécessaires. Aucun serveur distant, compte distant ou dépendance IA n'est requis. Le partage futur est décrit dans la vision, non implémenté par la refonte.

## 8. Critères d'acceptation UX de haut niveau

- Les sept destinations validées sont accessibles au terme de V1 ; Profil rattaché à Records et trophées. Toutes les destinations livrées ont des responsabilités distinctes.
- Les heures du jour et de la semaine, ainsi que l'état de session, sont immédiatement identifiables.
- Chaque statistique expose son unité et sa période ; les valeurs agrégées sont cohérentes avec l'historique.
- Les filtres et interactions contextuelles conduisent à la bonne période, sans ambiguïté.
- Les quatre vues calendaires sont utilisables et respectent les dates réelles.
- Les modifications, suppressions logiques et restaurations sont traçables.
- L'absence de catégorie, projet ou objectif ne bloque jamais le suivi.
- Les segments d'une session se réconcilient avec le temps comptabilisé sans double comptage ; les durées non attribuées restent visibles.
- Les projets, tâches et catégories sont facultatifs, et les agrégations de la hiérarchie sont explicites.
- Les trophées et le profil local utilisent des mesures vérifiables, sans exposition publique par défaut.
- L'ensemble de la V1 fonctionne sans service distant obligatoire.
- Les quatre ambiances conservent une continuité graphique, avec sélection manuelle et animations facultatives.
- Les composants masqués libèrent leur espace ; le menu se rétracte ; le mini-dashboard est facultatif.
- L'interface reste lisible et utilisable au clavier et au redimensionnement ; les effets décoratifs ne compromettent pas la légèreté.

Les seuils mesurables, scénarios de tests et critères pixel-level seront précisés aux phases suivantes.

## 9. Décisions ouvertes et prochaines phases

| Phase | Travail restant |
|---|---|
| 02 — Spécification des KPI (consolidation à ratifier) | Définitions, périodes, fuseaux/DST, sessions chevauchant minuit, sessions actives, pauses, comptage, moyenne sur jours écoulés/actifs, comparaisons, données manquantes, objectifs, records/jalons/trophées, projets et segments, effets des corrections. |
| 03 — Composition | Layouts, navigation rétractée, tailles de fenêtre, hiérarchie et reflow des composants, mini-dashboard. |
| 04 — Maquettes | Pages V1, projets et profil compris, états principaux et variantes de taille ; conformité aux exigences UX. |
| 05 — Assets | Fonds cohérents, logo, icônes, ressources optionnelles. |
| 06 — Design System | Tokens définitifs, typographie, états, contraste, transitions, plages horaires et règles de réduction des effets. |
| 07 — Audit technique | Vérifier le dépôt réel, inventaire de l'existant, écarts, faisabilité, dépendances, plan de migration et de tests. |
| 08 — Développement | Implémentation incrémentale après validation du plan ; aucun développement lancé par cette spécification. |
| 09 — Validation | Fidélité visuelle, ergonomie, données, performances et non-régression. |

Le catalogue exact des trophées, les seuils et les précisions ouvertes listées dans la spécification KPI restent à finaliser avant leurs incréments respectifs. Les règles déterministes locales V1 sont spécifiées en phase 02 ; collecte enrichie et IA différées à V2. Le périmètre UX est une cible V1.0–V1.5, pas un engagement à tout livrer dans V1.0.

## 10. Historique de ratification et alignement phase 02

Les sous-phases 01.1–01.5 ont fait l'objet d'arbitrages explicites ; 01.6 a produit la version 1.0. Les sous-phases 01.7–01.8 ont élargi la vision et approuvé le découpage et les fondations. La version 2.0 a été ratifiée en 01.9 et a remplacé la version 1.0. La version 2.1 aligne le cadrage sur les décisions de phase 02.

Décisions de ratification et évolution :

- Navigation validée : sept destinations principales (six historiques + Projets), Profil rattaché à Records et trophées.
- Décision initiale V1 manuelle supersédée en 02.7 : attribution hybride déterministe locale V1.2, collecte facultative et minimale ; extensions et IA V2.
- Traçabilité des attributions et migrations introduite dès les premiers besoins ; workflow complet de correction en V1.4.

La référence graphique demeure la maquette E + F initiale : elle n'intègre pas encore toutes les évolutions V1. Les compositions et maquettes ultérieures devront intégrer Projets, Profil et trophées sans surcharger le dashboard. Les couleurs, seuils, horaires, dimensions et autres choix provisoires ne deviennent pas définitifs par la présente consolidation.

Le socle phase 01 est ratifié. La phase 02 ajoute la spécification KPI, dont les règles et arbitrages les plus récents priment pour les calculs. Aucune modification du code n'est lancée avant l'audit et la validation du plan d'implémentation.

Rangement proposé : `docs/product/` pour la vision et la roadmap, `docs/ui-ux/` pour la présente spécification et `references/chronox_dashboard_reference.png` pour la maquette. Aucun changement de dépôt ni publication Git n'est effectué ici.
