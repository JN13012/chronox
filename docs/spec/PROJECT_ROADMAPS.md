# Chronox — Roadmaps de projet (prévu / réel)

État : idée validée par l'utilisateur le 15 décembre 2026, à construire après
l'attribution par projet (roadmap produit, étape 7).

## 1. Besoin

Pour un projet en cours (développement d'un jeu, mission client, rénovation,
mémoire, préparation d'un concours…), poser des **étapes avec des dates
prévues** et une **échéance**, puis voir chaque jour si le temps réellement
passé et le rythme permettent de tenir les dates.

Chronox sait déjà ce qui manque aux outils de planification : **le temps réel
passé**, mesuré et validé. La roadmap n'est utile que parce qu'elle est
comparée à ce temps.

## 2. Contenu

| Élément | Champs |
|---|---|
| Projet | Nom, client (facultatif), échéance finale (facultative) |
| Étape (jalon) | Nom, date de début prévue, date de fin prévue, temps estimé (facultatif), état : à faire / en cours / terminée (date réelle) |
| Rattachement du temps | Le temps attribué au projet est rattaché à l'étape en cours, ou à une étape choisie lors de la validation du soir |

## 3. Ce que Chronox affiche

- Frise du projet : étapes prévues, aujourd'hui, échéance.
- Par étape : temps estimé, temps passé (validé), reste ; date prévue et date
  réelle.
- Alerte simple quand une étape dépasse sa date ou son estimation, et rythme
  nécessaire pour tenir l'échéance (heures par semaine), calculé uniquement
  à partir du temps validé.
- Dans le daily report : étape en cours et avancement.

## 4. Limites (voir la [stratégie](../product/STRATEGY.md) §3)

- Chronox n'est **pas un gestionnaire de projets** : pas de tâches détaillées,
  de dépendances, de diagramme de Gantt ni d'affectation à des personnes.
  Pour cela, intégration avec Jira, Linear ou GitHub (étape 11).
- Aucun avancement n'est inventé : sans temps validé, rien n'est affiché comme
  avancé. L'état « terminée » est déclaré par l'utilisateur.
- Les prévisions sont de simples calculs sur le rythme passé, présentés comme
  tels.
- Usage personnel (Free) : quelques projets avec roadmap ; usage illimité dans
  les offres payantes (à décider).
