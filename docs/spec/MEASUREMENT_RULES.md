# Chronox — Règles de mesure

Spécification du cœur de capture, indépendante du langage. Elle reprend les
règles éprouvées de la version C++ (étiquette Git `v0-cpp-final`,
dossier `docs/`) et ajoute la capture du contexte. Le nouveau cœur doit
respecter chaque règle marquée **[v0]** ; les cas de test de
`src/tests/` à cette étiquette servent de référence
(`git show v0-cpp-final:src/tests/activity_tracker_tests.cpp`).

## 1. Quatre notions à ne jamais confondre

| Notion | Sens | Source |
|---|---|---|
| **Temps de session** | PC éveillé et session déverrouillée, Chronox en marche | Mesuré **[v0]** |
| **Temps actif** | Sous-ensemble de la session avec une entrée clavier/souris récente (seuil d'inactivité inclus) | Mesuré **[v0]** |
| **Temps attribué** | Portion du temps affectée à un projet/tâche, automatiquement (règle) ou à la main | Déclaré/validé (nouveau) |
| **Temps facturable** | Portion du temps attribué retenue pour facturation, après validation | Validé (nouveau) |

Aucune notion ne se déduit automatiquement de la suivante : une session n'est
pas du travail, du temps actif n'est pas facturable sans validation.

## 2. Horloges et durées [v0]

- Les **durées** viennent d'une horloge **monotone** qui ne compte que le temps
  éveillé. L'heure civile (UTC) sert uniquement à dater, jamais à mesurer.
- Un changement d'heure système ouvre une nouvelle **époque** : les dates
  passées ne sont pas réécrites et aucune durée ne devient négative.
- Les périodes (jour, semaine lundi–dimanche, mois, année) suivent le
  **calendrier local**. Les jours de changement d'heure font 23 ou 25 heures.
- Passer minuit ne coupe pas une session ; les rapports découpent par
  intersection avec les bornes de la période.
- Un total se calcule à partir des durées enregistrées, jamais à partir de la
  largeur d'un graphique.

## 3. Transitions [v0]

- Verrouillage, veille (classique ou **veille moderne**), **écran éteint** et
  arrêt de Chronox **arrêtent** la mesure immédiatement, à la notification de
  Windows, sans attendre que les applications soient suspendues
  ([décision 002](../decisions/002-temps-hors-clavier.md)). Le temps hors
  exécution n'est jamais compté.
- La reprise ou le déverrouillage relancent la mesure ; la reprise seule n'est
  pas une interaction clavier/souris.
- Les notifications répétées ne créent pas de double départ ni de durée en plus.
- L'état initial (verrouillé ou non) est lu au démarrage ; s'il est illisible,
  c'est une erreur, pas une supposition.

## 4. Inactivité [v0]

- Seuil par défaut : **5 minutes** ; choix 1, 5, 10, 15, 30 minutes ;
  désactivable (le temps actif suit alors la session, mode affiché).
- Le seuil sert à **décider** qu'il y a absence, pas à la mesurer : une fois le
  seuil atteint, le temps actif s'arrête **à la dernière entrée** et la partie
  déjà comptée est reclassée en inactif (décision 002 ; en v0 : dernière
  entrée + seuil). Un retard de lecture n'allonge pas cette échéance.
- Micro ou caméra en cours d'utilisation (visio, appel) = **présence** : le
  seuil ne s'applique pas. Seul l'état « utilisé / non utilisé » est lu.
- Après une inactivité, la reprise commence à l'entrée observée ; aucun temps
  passé n'est ajouté.
- Un changement de réglage s'applique pour la suite, sans réécrire le passé.
- Seule la date de la dernière entrée est lue : aucune touche, position de
  souris ni clic.

## 5. Incertitude [v0]

- Si les horloges divergent (au-delà de la tolérance) ou si une lecture est
  anormalement lente, la portion douteuse est **exclue** et l'état
  « Mesure incertaine » est affiché jusqu'à une reprise ou un déverrouillage.
- L'inconnu n'est **jamais estimé**. « Non mesuré », « zéro mesuré » et
  « couverture partielle » restent trois états distincts dans les rapports.

## 6. Échantillonnage (correction du défaut v0)

- Le cœur observe horloges, entrée et contexte **toutes les secondes, de
  lui-même**, que l'interface soit ouverte ou non.
- En v0, l'observation dépendait des fenêtres affichées : avec les vues
  masquées, des minutes pouvaient manquer. Ce défaut ne doit pas être reproduit.
- Test d'acceptation : 1 heure fenêtre fermée, avec verrouillage et veille,
  sans trou ni double comptage.

## 7. Persistance et récupération [v0]

- Base SQLite locale. Un point de sauvegarde (checkpoint) **au plus toutes
  les 60 secondes**, plus à chaque transition (verrouillage, veille, arrêt,
  changement de contexte important).
- Le checkpoint met à jour le segment ouvert ; il n'ajoute pas une ligne par
  seconde.
- Après un plantage, les segments ouverts sont fermés au dernier checkpoint ;
  rien n'est prolongé jusqu'au redémarrage. Perte maximale : 60 secondes.
- Une écriture échouée est réessayée sans doublon.
- Contrôle d'intégrité à l'ouverture ; une base incohérente est signalée,
  jamais réparée ou supprimée en silence.
- Migrations dans une transaction, testées sur copie ; version inconnue
  refusée. L'historique v0 (`chronox.db` schéma 3) doit pouvoir être importé.

## 8. Capture du contexte (nouveau)

| Donnée | Capturée | Remarque |
|---|---|---|
| Application au premier plan (exécutable, nom) | Oui | Base de l'attribution |
| Titre de la fenêtre | Oui, désactivable ; supprimé 30 jours après la validation du jour (le projet reconnu est figé) | Souvent le fichier, le projet, l'onglet |
| Domaine de la page (navigateurs) | Oui, lu quand le titre change | Jamais l'URL : elle est réduite en mémoire puis jetée |
| Dépôt Git / dossier courant | Si identifiable | Pour les IDE et terminaux |
| Activité des dossiers déclarés d'un projet | Oui : la minute et le projet | Jamais le nom, le chemin ni le contenu d'un fichier |
| Commits Git des dépôts choisis | Oui, lecture locale | Pour le daily report |
| Réunions du calendrier | Si connecté par l'utilisateur | Temps sans clavier |
| Touches, contenu, captures d'écran, URL complète | **Jamais** | Promesse produit |

- Un **segment de contexte** commence quand l'application ou le titre change et
  reste borné par le temps de session (et marqué actif/inactif).
- Des changements très courts (moins de quelques secondes) sont fusionnés pour
  l'affichage, pas pour la mesure.
- **Exclusions** décidées avant la collecte : applications ou titres exclus,
  **mode privé** (pause de la capture du contexte, la session reste mesurée
  si l'utilisateur le souhaite).
- Mise en œuvre (prototype) : une application exclue ou le mode privé
  (15 min, 1 h ou jusqu'au lendemain, depuis la fenêtre ou l'icône) donnent
  du **temps privé** : la durée et l'activité restent comptées, l'application
  et le titre ne sont jamais écrits. Le filtre s'applique avant le découpage
  en segments. Un titre qui contient un mot exclu (3 lettres au moins, sans
  casse) donne aussi du temps privé.
- Toutes les données restent sur le PC. Rien n'est envoyé sans validation
  explicite de l'utilisateur.

## 9. Temps hors clavier (nouveau, décision 002)

Chronox repère, suggère ; l'utilisateur confirme. Il ne devine jamais seul.

| Situation | Signal local lu | Jamais lu |
|---|---|---|
| Visio, appel sur l'ordinateur | Micro ou caméra utilisés, et par quelle application | Son, image, participants |
| Rendez-vous planifié | Agenda Outlook/Google si connecté : heure et titre | Contenu des invitations |
| Lecture à l'écran | Application de lecture au premier plan (seuil plus long, réglable) | Texte lu |
| Vidéo, présentation | Application qui maintient l'écran allumé | Contenu |
| Appel téléphonique, papier, réunion physique | Aucun | — |

- Toute absence qui n'est pas une présence devient un **bloc « Absence »**
  (début = dernière entrée, fin = retour), affiché comme un seul bloc.
- Classement : notification discrète au retour après plus de 10 minutes
  (Pause, Réunion, Appel, Lecture, projet), ou à la validation du soir avec
  une suggestion (agenda, signal micro). Règles réutilisables possibles.
- Comptage : réunion, appel, lecture et travail hors ordinateur sont du temps
  de travail **déclaré** (ou suggéré puis confirmé), jamais mélangé au temps
  mesuré ; une pause reste visible pour la personne seule ; le non classé
  reste « non classé ».
- Les pauses ne sont jamais partagées individuellement ; seul le validé
  remonte en offre Team.

## 10. Attribution (nouveau)

- Un segment est attribué à **au plus un** projet/tâche : pas de double
  comptage. Le non-attribué est un état normal, affiché.
- Origine conservée : manuelle, règle (avec l'identifiant de la règle) ou
  suggestion confirmée.
- Corriger une attribution ne modifie jamais les mesures brutes ; chaque
  correction est tracée.
- Le travail hors ordinateur se saisit manuellement et reste marqué comme
  déclaré.

## 11. Valeurs et détails Windows [v0]

Valeurs éprouvées en v0, à reprendre telles quelles sauf décision contraire.

| Sujet | Règle |
|---|---|
| Horloges Windows | Durée : compteur d'éveil non biaisé (`QueryUnbiasedInterruptTimePrecise`) encadré par `QueryPerformanceCounter` ; date : UTC système. Unité interne : microseconde |
| Divergence d'horloges | Ambiguïté si `|Δ QPC − Δ éveil| > max(2 ms, somme des incertitudes de lecture)` |
| Lecture lente | Toute lecture d'horloge ou d'entrée de plus de **100 ms** est rejetée |
| Correction de l'heure | Résidu UTC accumulé > **50 ms** → nouvelle époque ; `WM_TIMECHANGE` déclenche une observation |
| Verrouillage | Notifications de session (`WTSRegisterSessionNotification`) ; état initial lu au démarrage (`WTSQuerySessionInformation`) |
| Veille | `WM_POWERBROADCAST` : `PBT_APMSUSPEND` arrête ; `PBT_APMRESUME*` relance et relit l'état de session |
| Écran et veille moderne | `RegisterPowerSettingNotification(GUID_CONSOLE_DISPLAY_STATE)` : écran éteint (0) arrête, allumé (1) ou atténué (2) relance |
| Micro / caméra | `HKCU\\...\\CapabilityAccessManager\\ConsentStore\\{microphone,webcam}` : `LastUsedTimeStop = 0` = en cours d'utilisation |
| Dernière entrée | `GetLastInputInfo` (DWORD en millisecondes) + `GetTickCount64`. Le DWORD est étendu en 64 bits par rapport à l'uptime ; valeur inchangée = aucune nouvelle entrée (même après un tour du compteur) ; régression, valeur future ou incohérente = rejetée et mise en quarantaine jusqu'à une valeur différente et valide |
| Uptime et veille | L'uptime compte la veille, pas le compteur d'éveil : divergence > **150 ms** → intervalle exclu, activité bloquée jusqu'à reprise/déverrouillage explicite |
| Limites de l'API | Seule la session Windows courante ; l'horodatage peut régresser (ex. `SendInput`) ; ne prouve pas l'origine physique d'une entrée |
| Une seule instance | Un seul processus de capture par session Windows (v0 : mutex `Local\\Chronox.SessionMonitor`) |
| Réglages | Seuil d'inactivité et activation stockés avec les préférences de l'application (en v0 : registre HKCU) |

Format et import de l'historique v0 : voir [V0_IMPORT.md](V0_IMPORT.md).
