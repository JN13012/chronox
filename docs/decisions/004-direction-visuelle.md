# Décision 004 — Direction visuelle « data cinématique » et classement plage par plage

État : décidée le 17 décembre 2026, appliquée à `app/` le même jour. Avance une
partie de l'étape 8 de la [roadmap](../product/ROADMAP.md).

## Contexte

Les planches de référence (`ref/`, non versionnées) proposent un tableau de bord
sombre, spatial et lumineux. Une maquette a servi à trancher la direction et la
disposition avant le code.

## Décision

1. **Thème sombre unique** : fond nuit avec étoiles, arc de planète et
   montagnes dessinés en CSS et SVG ; cartes en verre ; violet `#7C5CFF`,
   lilas `#C4B5FD`, cyan `#67E8F9` ; ambre `#FBBF24` réservé à « à classer ».
   Polices livrées avec Windows (Bahnschrift pour les titres et chiffres,
   Segoe UI pour le texte) : rien n'est téléchargé, l'app reste hors ligne.
2. **Cinq écrans dans un menu latéral** : Journée, Historique, Rythme,
   Projets, Mesure brute. L'état de la capture reste toujours visible.
3. **Journée** : temps travaillé du jour, de la semaine, du mois et de
   l'année ; carte « Ce soir » avec la part attribuée et la frise ; carte de
   chaleur de l'année en bas.
4. **Classement dans une fenêtre, une plage à la fois**, suggestion en
   premier, touches 1 à 9, « Plus tard », puis résumé et validation. La liste
   complète reste repliée dans « Détail des plages » pour corriger une
   attribution.
5. **Temps travaillé = temps attribué à un projet + temps ajouté à la main.**
   Jamais l'activité brute. Les jours v0 n'ont pas de projet : leur activité
   est montrée à part, en gris.
6. **Pas de records, de séries ni de comparaisons en pourcentage.** Seul un
   signal de charge neutre (semaines au-dessus de 45 h) est affiché.

## Reste pour l'étape 8

Logo définitif en SVG, illustration de fond éventuelle (droits commerciaux
vérifiés), onboarding, réglages regroupés, objectif annuel (avec l'étape 7),
tests utilisateurs.
