# Écran du soir (étape 3)

Spec du déroulé validé le 16 décembre 2026 à partir d'une maquette cliquable
(données d'exemple, hors dépôt). Cadre : [décision 003](../decisions/003-boucle-du-soir-d-abord.md).

## Déroulé

1. **Résumé** : temps actif, part attribuée, nombre d'éléments à classer.
   Deux actions : « Accepter les suggestions » et « Valider la journée ».
2. **Frise de la journée** : couleur du projet, absence (hachures claires),
   temps privé (hachures grises), actif à classer (pointillés).
3. **À classer**, seulement ce qui reste ambigu, en deux groupes :
   - plages actives sans projet, avec un indice court (applications
     principales), jamais une liste de titres ;
   - absences de 10 min ou plus : un projet (réunion, appel) ou « Pause ».

   Chaque élément montre au plus une suggestion et sa raison. Un clic
   attribue ; l'élément se replie en une ligne avec « Changer ».
   « + Nouveau projet » crée le projet sur place et l'attribue.
4. **Par projet** : totaux recalculés à chaque clic, puis non attribué,
   pauses et temps privé (jamais détaillé).
5. **Validation** possible même s'il reste des éléments : ils restent
   « Non attribué ». Elle affiche la feuille de temps (durée et heures
   décimales). « Rouvrir la journée » permet de corriger.

## Règles

- Le temps reconnu par un projet déclaré est attribué d'office et n'apparaît
  pas dans la liste ; il reste modifiable depuis la frise (plus tard).
- **Plage** : suite de segments actifs non reconnus. Une interruption de
  moins de 5 min, ou moins de 5 min de temps reconnu ou privé, ne coupe pas
  la plage. Une plage de moins de 2 min rejoint la plus proche, à 30 min
  au plus.
- **Absence** : intervalle d'au moins 10 min sans présence (inactif devant
  l'écran, ou rien de mesuré : verrouillage, écran éteint, veille).
- Un choix porte sur l'intervalle de l'élément ; il suit la plage si elle
  s'allonge dans la journée.
- **Suggestions**, par ordre :
  1. temps reconnu autour de la plage (15 min avant, pendant, 15 min après) :
     un projet en a au moins les deux tiers ;
  2. fichiers modifiés dans les dossiers déclarés d'un projet pendant la
     plage : au moins 2 minutes d'activité, et deux tiers de l'activité ;
  3. règle apprise : l'application principale de la plage (au moins la
     moitié du temps) a été classée au moins 3 fois en 14 jours, toujours
     sur le même projet ;
  4. pour une absence de 45 min ou plus centrée entre 11 h et 14 h : « Pause ».

  Un appel (micro ou caméra) compte comme présence : il apparaît dans une
  plage active, avec « appel » dans l'indice.
- **Reconnaissance d'un projet** (étape 3) : mots-clés déclarés (3 lettres
  ou plus, le nom du projet par défaut) retrouvés dans le titre de fenêtre,
  sans casse, comparés en mémoire ; le plus long l'emporte. Les dossiers et domaines
  viennent à l'étape 4.
- Une absence attribuée à un projet compte dans ce projet, pas dans le temps
  actif.

## Temps hors ordinateur

« Ajouter du temps » (projet, début, fin), sans note. Refusé s'il chevauche
du temps mesuré (actif ou privé) ou du temps déjà ajouté. Sur une absence,
il en couvre la partie concernée ; le reste n'est listé que s'il fait encore
10 min ou plus. Il compte dans son projet et apparaît hachuré de sa couleur
sur la frise.

## Part non attribuée par source

Décision 003, point 4. L'écran « Mesure brute » montre, sur les 7 derniers
jours validés, le temps actif par application et la part reconnue par les
mots-clés, la plus mal reconnue en tête. Elle fixe le premier chantier de
l'étape 4. Calcul à la volée, rien de nouveau stocké.

## Suite de l'étape 3

Essai réel : classer de vraies journées et noter le temps passé. Ajuster
les seuils (5 min, 2 min, 10 min, deux tiers) d'après ce qui gêne, sans les
multiplier.

Critère de sortie : une vraie journée attribuée en moins de 2 minutes.

## Hors périmètre de l'étape 3

Daily report (étape 5), découpage d'un bloc en deux, modification des jours
passés au-delà de la consultation.
