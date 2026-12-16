# Décision 003 — La boucle du soir d'abord, la capture enrichie ensuite

État : décidée le 15 décembre 2026. Réordonne la [roadmap](../product/ROADMAP.md)
à partir de l'étape 2.

## Constat (vraie journée, 15 décembre 2026)

Temps actif : 8,4 h. Calcul fait sur les totaux, sans lire aucun titre.

| Application | Part | Ce que la capture permet de savoir sur le projet |
|---|---|---|
| Claude (app) | 49 % | Rien : un seul titre toute la journée |
| Chrome | 38 % | Peu : 121 titres, 4 % du temps cite un projet |
| Teams | 7 % | Réunions, sans projet visible |
| VS Code | 1 % | Là où le contexte Git aurait aidé |

Aucune capture, aussi riche soit-elle, ne devine seule le projet d'une
journée réelle. La valeur promise, c'est la feuille de temps validée en
1 à 2 minutes chaque soir. Or rien ne transforme encore la capture en
feuille de temps.

## Décision

1. **La boucle du soir passe avant le reste de la capture.** Elle comprend
   les projets, les blocs regroupés, l'attribution en un clic, les règles
   apprises et les absences à classer. Le reste de l'ancienne étape 2 est
   déplacé :
   - l'enrichissement de la capture va à l'étape 4 ;
   - la fiabilité et l'import v0 vont à l'étape 6.
2. **Le détail est un indice, jamais une liste.** Dossiers, sites et titres
   servent à **proposer** un projet. Les écrans montrent des blocs par
   projet, jamais un historique de dossiers ou de pages. Le détail n'apparaît
   que si l'utilisateur ouvre un bloc, et il est regroupé (domaine, jamais
   l'URL).
3. **Un projet se déclare une fois**, avec son nom, ses dossiers et ses
   sites ou dépôts (par exemple `C:\...\Chronox` et
   `github.com/JN13012/chronox`). Chronox vérifie seulement si le contexte
   courant appartient à un projet déclaré. Un dossier ou un site non déclaré
   n'est ni listé ni retenu pour l'attribution.
4. **La capture s'enrichit d'après la mesure, pas par intuition.** L'étape 3
   mesure la part du temps restée non attribuée, par source. On enrichit
   d'abord la source qui laisse le plus de temps sans projet : probablement
   le domaine du navigateur, puis l'agenda, puis les dossiers de projet et
   la branche Git.

## Ce que Chronox doit faire, et ne pas faire

| Doit | Ne doit pas |
|---|---|
| Proposer, l'utilisateur valide en un clic | Attribuer seul sans validation |
| Retenir les choix de l'utilisateur comme règles | Demander de configurer des règles avant d'être utile |
| Compter et classer les absences (pause, réunion, appel, lecture) | Considérer une absence comme du travail ou comme rien |
| Distinguer « non attribué », « privé » et « non mesuré » | Combler un trou par une estimation |
| Montrer un détail regroupé sur demande | Afficher des historiques de dossiers, de pages ou de titres |
| Fonctionner sans connexion, tout en local | Lire le contenu : conversations, pages, fichiers, frappes, captures d'écran |

## Questions ouvertes (étape 3)

- ~~**Conservation des titres bruts.**~~ **Tranché le 16 décembre 2026** :
  les titres d'une journée validée sont supprimés 30 jours après. Le projet
  qu'ils faisaient reconnaître est figé avant, pour que la feuille de temps
  ne change pas.
- **Assistants IA, comme l'app Claude, qui couvrent plusieurs projets.**
  Pistes : classer par proximité dans le temps avec l'autre application
  utilisée, ou utiliser l'activité des dossiers de projet déclarés
  (fichiers modifiés, commits) sans lire leur contenu.
