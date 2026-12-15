# Chronox — Roadmap produit et fondations architecturales

| Métadonnée | Valeur |
|---|---|
| Version | 1.2 |
| Date | 2026-12-14 |
| Phase | 03.5 — transition vers prototype web |
| Statut | Socle 01.9 et 02.8 ratifié ; méthode de prototypage web approuvée ; détail du plan de réalisation proposé |
| Références | [Vision](PRODUCT_VISION.md) · [UX V1](../ui-ux/CHRONOX_UX_SPECIFICATION.md) |

## 1. Règle de périmètre

Penser l'écosystème à long terme, concevoir les fondations nécessaires aux évolutions, développer uniquement la V1. Les versions sont des jalons fonctionnels, sans date de livraison, estimation d'effort ni engagement commercial. Le numérotage est conceptuel : sa correspondance avec les tags Git existants sera vérifiée avant publication.

## 2. Versions majeures

| Version | Contenu cible | Dépendances et limites |
|---|---|---|
| V1 — Personal Performance | UI E + F, suivi, analyses, calendrier, projets et attribution hybride locale, objectifs, records, trophées, profil local, corrections, exports | Application native autonome, données locales ; aucun serveur obligatoire |
| V2 — Work Intelligence | Signaux contextuels enrichis, extensions, attribution intelligente, IA facultative, daily/weekly reports révisables | Segments et provenance V1 ; confidentialité et contrats de validation à spécifier |
| V3 — Professional | Clients, budgets, tarifs, temps facturable, devis, factures, paiements, rentabilité | Relevés fiables et approuvés ; étude conformité, intégrations et règles financières |
| V4 — Team & Cloud | Organisations, équipes, identités, permissions, synchronisation, Web management/RH/finance | Sécurité multi-tenant, consentements/autorisation, politique de partage, conflits de synchronisation |
| V5 — Enterprise & Ecosystem | macOS/Linux, mobile, SSO, déploiement privé, API et intégrations avancées | Priorités selon retours utilisateurs et audit de portabilité ; pas d'engagement de simultanéité |

Les éditions Personal/Pro/Team/Enterprise, les licences et tarifs sont des décisions commerciales distinctes et différées.

## 3. Livraisons incrémentales V1

| Incrément | Livrable fonctionnel | Condition de sortie proposée |
|---|---|---|
| V1.0 | Refonte visuelle E + F, design system initial, navigation et dashboard basé sur les capacités existantes | Suivi préservé, aucune donnée fictive, composants disponibles lisibles, ambiance conforme |
| V1.1 | KPI, agrégations, Analyses, quatre vues Calendrier, graphiques et filtres | Règles KPI spécifiées et testées, cohérence historique, cas limites couverts |
| V1.2 | Espaces locaux, projets et sous-projets imbriqués, tâches et catégories facultatives, tags, estimations, attribution hybride par segments, gestionnaire de règles et associations | Durées réconciliées, données existantes migrées sans perte, non-attribué accepté, règles testées, exclusions et provenance vérifiées |
| V1.3 | Objectifs, records, trophées et profil local | Règles versionnées et recalculables ; pas de classement public ni incitation au surtravail |
| V1.4 | Corrections de sessions, journal d'audit, restauration, CSV/JSON et personnalisation avancée | Corrections atomiques et traçables, exports vérifiés, reflow fonctionnel |
| V1.5 | Mini-dashboard, raccourcis, optimisations, stabilisation | Parité avec les fonctions validées, tests et critères de performance convenus |

Ces incréments ne justifient pas de retirer une fonction existante. Les fondations de traçabilité, de migrations et d'intégrité sont introduites dès la première opération qui en a besoin, notamment V1.2 : V1.4 finalise les interfaces et le workflow de correction, elle ne reporte pas les garanties d'intégrité. Le sélecteur rapide et son raccourci de projet sont disponibles en V1.2 ; V1.5 finalise les autres raccourcis et le mini-dashboard. Les règles hybrides sont soumises à un contrôle de faisabilité et de confidentialité en phase 07. Les destinations non encore livrées ne doivent pas afficher de statistiques simulées ni de contrôles inertes ; leur présentation transitoire sera définie en composition. Les fonctions validées mais non disponibles dans un incrément restent au backlog.

## 4. Principes architecturaux validés

1. Monolithe modulaire local-first pour Desktop.
2. Conservation du socle C++20, Win32, Direct2D et SQLite pour V1 ; DirectWrite/WIC à vérifier dans le code.
3. Développement incrémental V1.0–V1.5.
4. Distinction sessions et segments d'activité.
5. Séparation métier, stockage et UI.
6. Projets et sous-projets dès V1.
7. Cloud facultatif pour les usages personnels.
8. Validation humaine des futurs rapports et relevés facturables.
9. Aucune infrastructure future développée prématurément.
10. Préservation et migration sécurisée des données existantes.

Les principes sont validés ; leur réalisation concrète dépend de l'audit du dépôt.

## 5. Frontières logiques (pas une arborescence imposée)

```mermaid
flowchart TD
  UI[UI native et design system] --> APP[Services applicatifs / cas d'usage]
  APP --> DOM[Modules métier locaux]
  DOM --> DATA[Contrats de persistance]
  DATA --> DB[(SQLite)]
  APP --> RULES[Règles locales V1.2]
  APP -. V2 .-> INT[Collecteurs enrichis et fournisseurs IA]
  APP -. V4 .-> SYNC[Adaptateur de synchronisation]
  SYNC -.-> CLOUD[Chronox Cloud / Web]
```

| Module logique | Responsabilité | Version |
|---|---|---|
| Tracking | Mesure, détection, pause/reprise | V1 |
| Sessions | Intervalles et état des sessions | V1 |
| Analytics | KPI, agrégations, comparaisons | V1 |
| Projects | Hiérarchie projet/tâche, catégories et segments attribués | V1 |
| Goals | Objectifs facultatifs | V1 |
| Achievements | Règles, jalons, records, trophées | V1 |
| Profile | Profil local et affichage des accomplissements | V1 |
| Audit | Corrections, provenance et restauration | V1 |
| Attribution | Sélection manuelle, règles déterministes, associations confirmées, collecte minimale autorisée | V1.2 |
| Intelligence | Collecte enrichie et attribution intelligente proposée | V2 |
| Reporting | Brouillons, sources, révisions et validation | V2 |
| Billing | Relevés, devis, factures et règlement | V3 |
| Organizations / Identity / Sync | Organisations, autorisations, synchronisation | V4 |

Ces frontières ne requièrent pas une bibliothèque par module. Réutiliser les abstractions existantes utiles ; ne pas déplacer du code pour satisfaire un diagramme. Les modules futurs ne doivent pas être créés vides ni accompagnés d'une API distante factice.

## 6. Fondations du modèle de données

Le modèle logique suivant n'est pas un schéma SQL définitif.

| Entité | Rôle V1 |
|---|---|
| Profil / espace de travail local | Contexte individuel, sans identité cloud obligatoire |
| Session | Intervalle enregistré et état, préservation des sources existantes |
| Segment d'activité | Sous-intervalle de temps comptabilisé, attribué ou non |
| Projet / sous-projet | Hiérarchie de travail facultative |
| Tâche / catégorie / tag | Tâche liée à un projet et classifications transversales facultatives |
| Règle / provenance | Conditions locales autorisées, destination, version et activation ; trace minimale d’attribution |
| Objectif | Période, valeur et activation |
| Accomplissement | Règle, valeur, provenance et état |
| Journal de corrections | Nature, date, avant/après, restauration |

Exemple : une session de 10 h comptabilisées peut contenir 3 h 30 sur un projet A, 2 h sur B, 2 h 30 en formation, 1 h 30 sur C et 30 min non attribuées. Elle reste une session ; les segments ne créent pas cinq nouvelles sessions.

Invariants cibles : identifiants stables, durées exactes sans double comptage, segments non chevauchants pour un même temps comptabilisé, conservation du non-attribué et exclusion des pauses selon le contrat du moteur. L'attribution d'une tâche ne duplique pas la durée de son projet parent. Les catégories sont des axes de classification, pas des durées supplémentaires. La modification d'une attribution ou d'une durée doit permettre la réconciliation des agrégats et laisser une trace. L'origine manuelle/automatique sera distinguée lorsqu'elle existe ; V1 applique des règles déterministes simples facultatives sur signaux disponibles et autorisés ; extensions et inférence avancée en V2.

À définir en phase 02 puis en audit : représentation des intervalles, fuseau/DST, sessions actives, précision et arrondi, événements de correction, gestion des données antérieures, stratégie d'identifiants, intégrité référentielle, transaction et rollback. La synchronisation future ne justifie pas une base distribuée ou un protocole de conflits en V1.

## 7. Préparation et exclusions V1

| Préparer maintenant | Reporter |
|---|---|
| Migrations sûres, identifiants stables, séparation métier/UI | Infrastructure cloud, multi-tenant, authentification distante |
| Modèle segments/projets, provenance, règles locales et associations confirmées | Collecteurs IDE/Git/navigateur, inférence avancée, LLM |
| Mesure exacte et exports structurés | Tarifs, fiscalité, facture, paiement |
| Règles d'accomplissements extensibles | Classements publics, profil en ligne |
| Frontières plateforme raisonnables | Portages complets, application mobile |

## 8. Organisation documentaire

```text
docs/
├── product/
│   ├── PRODUCT_VISION.md
│   └── PRODUCT_ROADMAP.md
└── ui-ux/
    ├── CHRONOX_UX_SPECIFICATION.md
    ├── CHRONOX_KPI_SPECIFICATION.md
    └── references/
        └── chronox_dashboard_reference.png
```

Le placement est proposé, à adapter à l'existant. La [spécification KPI](../ui-ux/CHRONOX_KPI_SPECIFICATION.md), les futures compositions, maquettes, assets et Design System complètent ce dossier. Le présent cadrage ne commande ni restructuration du dépôt ni changement de code.

## 9. Séquence de conception et développement

| Phase | Livrable / objectif |
|---|---|
| 00 | Direction artistique E + F |
| 01 | Cadrage UX, vision, roadmap et fondations |
| 02 | CHRONOX_KPI_SPECIFICATION.md : règles et cas limites |
| 03 | Compositions, tailles, navigation et états ; terminer 03.5–03.9 dans le prototype web |
| 04 | Interactive Design Studio : prototype web V1, interactions et validation des compositions ; captures de référence issues du prototype |
| 05 | Assets définitifs (fonds, logo, icônes, trophées selon besoin) intégrés au prototype |
| 06 | Design System extrait du prototype : tokens, composants, états et contrats de rendu |
| 07 | Audit technique Copilot : état réel, écarts, migrations, faisabilité, plan et tests |
| 08 | Implémentation incrémentale après approbation du plan |
| 09 | Validation fonctionnelle, visuelle, performance et non-régression |

L'audit devra confirmer l'architecture, le schéma SQLite, la version logicielle, les contraintes de build, l'état des fonctions existantes et l'impact des migrations. Les seuils de performance et scénarios d'acceptation restent à fixer. Aucune publication Git ni modification du dépôt n'est effectuée par ce cadrage.

### 9.1 Transition de méthode (décision ratifiée en 03.5)

Les phases 00–02 et les compositions C4, H1 et A1 sont conservées. Les arbitrages CAL1 sont approuvés ; sa représentation graphique reste à corriger. Les travaux 03.5–03.9 et la construction du prototype 04 avancent conjointement, page par page. 03.10 consolide les décisions de composition et les corrections UX/KPI ; la phase 04 se clôt après validation du prototype complet. Les PNG existants sont des références artistiques, non des spécifications exactes ni des captures fonctionnelles. Les captures finales seront dérivées du prototype, sans nouvelle série obligatoire d'images génératives.

Le prototype est une maquette exécutable locale, distincte du produit : données fictives, aucune connexion à SQLite réel, aucun backend, aucune collecte contextuelle réelle. Sa stack web n'est pas une décision de migration du Desktop natif. Voir [cahier de réalisation](../ui-ux/CHRONOX_DESIGN_STUDIO_BRIEF.md). Les incréments V1.0–V1.5 et versions V2–V5 restent inchangés.

### 9.2 Frontière Chronox / LaBonneIA

Deux produits distincts et potentiellement interopérables : Chronox mesure et analyse le temps enregistré ; LaBonneIA organise les rendez-vous futurs, disponibilités et appels. Le moteur de réservation relève de LaBonneIA. Aucun ajout de réservation à Chronox V1, aucune infrastructure commune anticipée. Une future API pourrait relier une intervention planifiée à du temps effectivement enregistré, sans assimiler durée prévue et durée réelle. L'échange de données serait autorisé, minimal et soumis à des contrats à définir ultérieurement. LaBonneIA Mobile et Chronox Mobile demeurent des produits/interfaces distincts ; les décisions commerciales et les modalités d'intégration restent différées.
