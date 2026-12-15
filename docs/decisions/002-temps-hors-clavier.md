# Décision 002 — Absences, veille et temps hors clavier

État : décidée le 15 décembre 2026. Modifie les
[règles de mesure](../spec/MEASUREMENT_RULES.md) §3, §4 et ajoute §9.

## Constat (test du prototype, 15 décembre 2026)

Absence réelle de 13:13 à 13:53 (40 min), sans verrouiller. Le prototype a
compté :

| Partie | Compté | Correct |
|---|---|---|
| 5 premières minutes (seuil) | Actif | Non |
| 5,4 min suivantes | Inactif | Oui |
| 14,5 min de veille moderne, écran éteint | Inactif | Non |
| 13,7 min d'applications suspendues | Rien | Oui |

En veille moderne, Windows laisse tourner les applications un moment, écran
éteint : l'horloge d'éveil avance et la lecture de l'état de session ne voit
rien.

## Décision

1. **Arrêt immédiat** sur verrouillage, écran éteint, veille moderne ou
   classique, par notification Windows.
2. **Le seuil d'inactivité décide, il ne mesure pas** : le temps actif s'arrête
   à la dernière entrée ; la partie du seuil déjà comptée devient inactive.
   Remplace la règle v0 « dernière entrée + seuil ».
3. **Présence sans clavier** : micro ou caméra utilisés = présent (visio,
   appel). Plus tard : application qui maintient l'écran allumé, seuil plus
   long pour la lecture.
4. **Bloc « Absence »** classé par l'utilisateur (notification au retour ou
   validation du soir), avec suggestions (agenda, micro). Le temps hors
   ordinateur est **déclaré**, jamais mélangé au mesuré. Les pauses restent
   privées.

Avec ces règles, le test ci-dessus donne 0 minute active et un bloc
d'absence de 40 minutes, à garder comme pause ou à attribuer.

## Pourquoi

- Une feuille de temps n'est crédible que si la machine ne devine pas : elle
  repère et propose, la personne confirme (pratique de Toggl, Timing).
- Le seuil ajouté au temps actif gonflait chaque absence de 5 minutes.
- Les signaux retenus sont des états (oui/non), jamais des contenus.

## Répartition

| Étape | Contenu |
|---|---|
| 2 | Points 1, 2 et micro/caméra du point 3 |
| 3 | Bloc « Absence », notification, classement, règles ; seuil de lecture |
| 4 | Agenda Outlook/Google |
