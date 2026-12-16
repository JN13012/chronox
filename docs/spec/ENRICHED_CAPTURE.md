# Capture enrichie (étape 4) — proposition

État : préparée le 16 décembre 2026, à valider avant le code. Cadre :
[décision 003](../decisions/003-boucle-du-soir-d-abord.md) et
[règles de mesure](MEASUREMENT_RULES.md) §8.

## Objectif

Critère de sortie : la majorité des plages proposées avec le bon projet.
Chaque enrichissement sert à **reconnaître** un projet déclaré ou à
**suggérer** un projet, jamais à afficher un historique.

## Point de départ mesuré

Journée réelle du 15 décembre : Claude (app) 49 %, Chrome 38 %, Teams 7 %,
VS Code 1 % du temps actif. Le tableau « Temps non reconnu par application »
(écran « Mesure brute ») confirmera ce classement sur les journées validées
avant chaque chantier.

## Chantiers, dans l'ordre proposé

### 4.1 Déclarer dossiers et sites d'un projet — faite

Préalable aux autres chantiers. Dans « Projets : mots-clés, dossiers,
sites » (écran « Journée »), un projet gagne :
- des **dossiers** : chemins absolus existants, un par ligne (sélecteur
  de Windows plus tard) ;
- des **sites** : un domaine (`figma.com`) ou un domaine suivi d'un début de
  chemin (`github.com/JN13012/chronox`).

### 4.2 Activité des dossiers de projet — faite

Le plus gros gain attendu : un assistant IA (l'app Claude, 49 %) ou un
terminal modifie des fichiers du projet alors que son titre ne dit rien.

- Surveillance des dossiers déclarés (`ReadDirectoryChangesW`), sans lire
  le contenu des fichiers.
- On stocke seulement, par minute et par projet, le fait qu'au moins un
  fichier a changé. Pas de nom de fichier ni de chemin. `.git`, `node_modules`,
  `target` et les fichiers de build sont ignorés.
- Usage : nouvelle suggestion « fichiers du projet X modifiés pendant cette
  plage », placée avant les règles apprises. Jamais d'attribution d'office.
- Pendant une pause du mode privé, l'activité n'est pas enregistrée.

### 4.3 Domaine du navigateur

- Chrome, Edge, Brave et Firefox. L'URL est lue dans la barre d'adresse via
  UI Automation, **seulement quand le titre change**, puis traitée en mémoire :
  - on garde le domaine, sans `www.` ;
  - si un site déclaré correspond (domaine et début de chemin), on garde
    l'identifiant du projet ;
  - l'URL est jetée aussitôt, jamais écrite.
- Nouveau champ du segment : `domain`. Le domaine change le segment, comme
  le titre.
- Risque à lever par un prototype d'un jour : fiabilité de la lecture selon
  le navigateur, et coût CPU. Plan B : une extension de navigateur, plus tard.

### 4.4 Exclusion de titres — faite

Mots ou expressions (3 lettres au moins) dont la présence dans un titre fait
passer le segment en temps privé, comme une application exclue. Réglage dans
« Mesure brute ».

### 4.5 Agenda (plus tard dans l'étape)

Teams pèse 7 %. Lecture de l'agenda (Outlook classique en local, ou un lien
ICS) pour suggérer un projet sur les réunions et les absences. On n'y passe
que si la mesure le justifie après 4.2 et 4.3.

La branche Git du dossier courant est reportée : VS Code ne pèse que 1 %, et
4.2 couvre déjà le travail dans les dépôts.

## Questions à trancher

1. Ordre : 4.2 avant 4.3 ? Il est justifié par la part de Claude, mais
   reste à confirmer sur des journées validées.
2. Sites avec début de chemin : la correspondance se fait au moment de la
   capture. Un site déclaré plus tard ne reconnaît donc pas le passé, seul
   le domaine reste. Acceptable ?
3. Conservation des titres bruts après validation (question ouverte de la
   décision 003) : à trancher avant 4.3, qui ajoute une donnée.
