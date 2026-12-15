# Chronox — Vision produit

| Métadonnée | Valeur |
|---|---|
| Version | 1.1 |
| Date | 2026-12-14 |
| Phase | 02.8 — Alignement sur les arbitrages KPI |
| Statut | Vision et document ratifiés en 01.9 ; alignement 02.8 à ratifier |
| Références | [Roadmap](PRODUCT_ROADMAP.md) · [Spécification UX V1](../ui-ux/CHRONOX_UX_SPECIFICATION.md) |

## 1. Mission

Chronox est un système de **Personal & Professional Work Intelligence** qui transforme le temps enregistré en informations compréhensibles, en analyses exploitables, en rapports fiables et en accomplissements personnels, tout en laissant à l'utilisateur le contrôle de ses données.

Promesse produit proposée : **Your time. Your work. Your progress.**

Cycle cible : **Mesurer → Comprendre → Organiser → Rapporter → Facturer → Collaborer.**

Cette vision définit une destination, pas l'état actuel du logiciel ni une promesse de livraison immédiate.

## 2. Positionnement et publics

Les quatre positionnements sont complémentaires, sous une marque et un socle communs.

| Axe | Public | Valeur |
|---|---|---|
| A — Personal Performance | Particuliers, étudiants | Suivre son activité, ses tendances et ses accomplissements. |
| B — Developer Intelligence | Développeurs, ingénieurs, chercheurs | Mesurer le temps par projet, étude et tâche ; comprendre le contexte technique. |
| C — Professional Time Management | Freelances, consultants | Suivre les missions, établir des relevés fiables, facturer. |
| D — Work Intelligence | Professionnels et organisations | Comprendre, organiser et restituer le travail ; coordonner les équipes. |

D constitue le positionnement global, A–C des usages complémentaires. Le lancement privilégie les développeurs, ingénieurs et étudiants IT, sans exclure les autres usages. Windows est la plateforme initiale ; les autres plateformes sont différées.

## 3. Piliers

| Pilier | Responsabilité | Première version cible |
|---|---|---|
| Tracking | Mesure automatique et contrôle utilisateur | V1 |
| Analytics | KPI, tendances, calendrier, comparaisons | V1 |
| Projects | Organisation du temps par projet, sous-projet, tâche et catégorie | V1 |
| Achievements | Objectifs, records, trophées et profil local | V1 |
| Intelligence | Attribution déterministe simple en V1 ; contexte enrichi et IA en V2 | V1/V2 |
| Reporting | Rapports fondés sur des preuves, validation humaine | V2 |
| Professional | Clients, devis, factures, paiements et rentabilité | V3 |
| Collaboration | Organisations, partage autorisé, gestion des équipes | V4 |

## 4. Expérience et principes transversaux

- **Local-first** : l'usage individuel fonctionne sans compte distant ni connexion obligatoire. La V1 conserve le socle natif C++20/Win32/Direct2D/SQLite, à confirmer contre le dépôt réel.
- **Data-first** : périodes, unités et provenance explicites ; aucun indicateur ne confond temps informatique, travail effectif et productivité.
- **Premium** : identité spatiale cinématique E + F, planète et montagnes, quatre ambiances horaires, palette stable, effets non intrusifs.
- **Contrôle humain** : correction et restauration traçables ; propositions automatiques révisables ; rapports et relevés facturables approuvés par une personne autorisée.
- **Gamification sobre** : valoriser les jalons, l'organisation et les réalisations établies, pas une course au volume horaire. Pas de classement public imposé ni d'incitation au surtravail.
- **Extensibilité proportionnée** : frontières métier propres, évolutions par incréments, pas d'infrastructure spéculative.

## 5. Intelligence et reporting (V2)

L'attribution hybride V1 (manuelle et règles déterministes locales, associations mémorisées sur confirmation) constitue le socle. V1 exploite uniquement les métadonnées autorisées et réellement accessibles sans extension, notamment application active et titre de fenêtre. La V2 enrichira les signaux avec Git, IDE, navigateur et autres intégrations selon autorisations et faisabilité. Priorité aux règles déterministes et signaux minimaux ; recours facultatif à une IA locale ou à un fournisseur externe explicitement choisi. Une attribution incertaine reste à confirmer ou non attribuée.

Le daily report est d'abord un brouillon : durées par projet/tâche, activités observées, sources et incertitudes. Les réalisations, blocages et prochaines étapes ne sont affirmés que sur la base de preuves ou de déclarations humaines. L'utilisateur corrige et valide avant partage. Les rapports hebdomadaires, projet et client pourront réutiliser ce socle. Un historique des révisions et validations est nécessaire ; les mécanismes détaillés seront spécifiés en V2.

## 6. Professional (V3)

Le module professionnel doit relier le temps attribué aux clients, prestations, budgets, tarifs, relevés, devis, factures et règlements. Les durées enregistrées, attribuées, facturables et approuvées sont distinctes. Facturation au temps ou au forfait ; suivi de rentabilité et intégrations comptables envisagés.

Chronox ne devient pas un logiciel de comptabilité généraliste. Les règles fiscales, la numérotation, la conservation, la facturation électronique et le recours éventuel à des prestataires agréés feront l'objet d'une étude juridictionnelle et technique dédiée avant développement. Le traitement effectif des paiements n'est pas décidé.

## 7. Team & Cloud (V4) et Ecosystem (V5)

Chronox Desktop reste autonome. Chronox Cloud apporte une synchronisation facultative pour les usages concernés, des organisations, une API, des identités et permissions. Chronox Web fournit les surfaces de gestion aux équipes ; une application mobile et des options avancées d'entreprise sont envisagées en V5.

| Rôle cible | Accès envisagé, à spécifier |
|---|---|
| Collaborateur | Activité personnelle, corrections, rapports et soumissions |
| Team leader | Projets autorisés, suivi et validation des rapports |
| Manager | Budgets, charge et allocation des ressources dans son périmètre |
| RH | Relevés nécessaires et autorisés, conformité et exports |
| Finance | Relevés approuvés, facturation et rentabilité |
| Administrateur | Organisations, permissions, intégrations, sécurité |
| Client | Rapports explicitement partagés, facultatif |

La séparation des organisations, le moindre privilège, les journaux d'accès, les politiques de conservation et la révocation des accès seront spécifiés avant le cloud. Le partage porte sur les données nécessaires aux finalités autorisées, et non sur la télémétrie brute par défaut. Les usages salariés feront l'objet d'une validation juridique et organisationnelle dédiée.

## 8. Confidentialité et limites

- Pas de keylogger ni de capture d'écran automatique ; pas de surveillance permanente ni d'évaluation individuelle sur le seul volume horaire.
- Collecte minimale, exclusions impératives avant toute collecte et mode privé à spécifier dès V1.2 ; collecte enrichie en V2.
- Pas de transfert à un fournisseur IA externe sans activation et contrôle explicites ; distinguer données locales et données partagées.
- Profil local en V1 ; partage public facultatif envisagé ultérieurement, sans exposition par défaut des projets, clients ou données sensibles.
- Chronox n'est ni un gestionnaire de projets généraliste, ni un outil de surveillance, ni un simple wrapper IA, ni un logiciel de comptabilité complet.

## 9. Décisions commerciales différées

Le freemium et les éditions Personal, Pro, Team et Enterprise sont des hypothèses commerciales. Les versions techniques V1–V5 ne correspondent pas automatiquement à des éditions ou tarifs. Licence, ouverture du code, tarification, hébergement, modèle de revenus et calendrier de lancement restent ouverts. Conserver le statut actuel du dépôt tant qu'une décision distincte n'est pas prise.

Les avantages concurrentiels visés sont l'association de la légèreté native, du local-first, de la traçabilité, de l'intelligence contrôlable et d'une expérience premium. Leur supériorité n'est pas démontrée ; une étude de marché approfondie et des retours utilisateurs pourront les valider.

## 10. Autorité et limites du document

Cette vision est une référence stratégique. Le périmètre de réalisation est défini par PRODUCT_ROADMAP.md ; les exigences d'expérience V1 par CHRONOX_UX_SPECIFICATION.md. Aucune fonctionnalité V2–V5 n'est autorisée à être implémentée par ce seul document. Les choix détaillés de conformité, d'architecture distribuée et d'IA restent hors de la phase actuelle.
