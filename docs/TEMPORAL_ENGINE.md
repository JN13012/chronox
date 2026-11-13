# Moteur temporel de session — référence actuelle

Référence au code `e458471`, examinée le 13 novembre 2026. Le moteur introduit
en V2 reste le moteur de session de Chronox V3 ; l’[activité](ACTIVITY_ENGINE.md)
se superpose sans changer ses durées. Les résultats datés sont dans
[archive/TEMPORAL_ENGINE_RESULTS.md](archive/TEMPORAL_ENGINE_RESULTS.md),
le [correctif des cumuls](archive/TEMPORAL_DURATION_FIX_RESULTS.md) et le
[diagnostic initial](archive/TEMPORAL_SYNC_DIAGNOSTIC.md). Ils ne décrivent pas
automatiquement l’état actuel d’une installation ou d’une qualification.

## Horloges et contributions

L’UTC civile est une observation, jamais une durée. La source Windows fournit
des échantillons UTC, QPC et compteur d’éveil non biaisé en microsecondes.
`TemporalEngine` consomme les échantillons injectés et compte l’état éveillé et
déverrouillé. `snapshot()` retourne l’état déjà observé ; il ne lit aucune horloge
et ne fait pas avancer seul les durées. La cadence effective de l’intégration
Windows est décrite dans [SPEC](SPEC.md#cadence-et-limite-dintégration).

Chaque microseconde mesurée appartient à une contribution d’un run. La géométrie
civile d’un span ordinaire avance au rythme de sa durée mesurée. Une correction
UTC prend effet à son observation : le span précédent finit à sa projection
monotone, le suivant commence à l’UTC nouvellement observée. Un résidu UTC
accumulé supérieur à 50 ms ouvre une nouvelle époque ; le seuil ne retarde pas
l’UTC courante. Les anciennes dates ne sont pas réparées rétrospectivement.

Les coordonnées civiles de runs/époques distincts peuvent se recouvrir ; les
chevauchements monotones interdits dans un même run sont rejetés. Les rapports
utilisent la durée enregistrée et son intersection avec les bornes locales,
jamais la largeur dessinée d’une frise. Des contributions closes datées dans
un futur apparent après correction d’horloge restent consultables ; leur date
ne devient pas l’ancre de l’horloge courante.

## Éveil, transitions et incertitude

Les événements explicites de suspension interrompent le suivi. Les transitions
redondantes ne créent pas de double départ. La durée continue et les périodes
calendaires restent indépendantes : franchir minuit ne ferme pas à lui seul
une session continue.

Les échantillons portent l’incertitude de leur encadrement QPC. Une divergence
entre delta QPC et delta éveillé supérieure à `max(2 ms, somme des incertitudes)`
ou une lecture prenant plus de 100 ms marque une ambiguïté. La portion ambiguë
est exclue et l’incertitude reste verrouillée jusqu’à une réconciliation
explicite par reprise ou déverrouillage ; un timer ou une lecture WTS seuls ne
reconstituent pas la preuve d’éveil manquante.

Ces tolérances servent à détecter un doute ; elles ne garantissent pas une
reconstruction physique exacte de toute veille. L’inconnu n’est pas remplacé
par une estimation. Une correction civile peut changer la journée affichée
sans rendre négative la durée totale mesurée. L’état WTS initial inaccessible
est une erreur, pas une hypothèse de session déverrouillée.

## Persistance et modes

La session est conservée dans `temporal_runs` et `measured_spans`, en complément
de l’historique V1 `session_intervals`. Pour une ligne V1 interrompue, la borne
durable reste `COALESCE(ended_at_us, checkpoint_at_us)` ; aucune ancienne durée
monotone n’est inventée. V3 ajoute les tables décrites dans
[ACTIVITY_ENGINE — SQLite V3](ACTIVITY_ENGINE.md#sqlite-v3).

Le programme choisit `StorageMode::Activity`. `Measured` conserve le chemin de
session V2, `Legacy` la compatibilité V1 ; les écritures Legacy sur un schéma
mesuré sont refusées. `ReadOnly` utilise READONLY/query_only pour V1/V2/V3,
sans migration ni récupération et avec refus d’une version inconnue.

Le checkpoint met à jour le span actif au lieu d’ajouter une ligne par tick.
Une écriture échouée conserve les contributions en attente pour un essai
idempotent. Après interruption, la récupération ferme les spans au dernier
checkpoint durable, sans prolonger jusqu’au lancement suivant. Les données en
RAM non sauvegardées peuvent être perdues ; la cadence d’intégration actuelle
ne permet pas de promettre une perte toujours bornée à une minute.
Les procédures préparatoires d’anciennes migrations sont historiques ; elles
n’autorisent aucune opération sur une base réelle.

## Diagnostic local facultatif

`CHRONOX_TIME_DIAGNOSTICS=1`, défini avant un lancement autorisé, active à côté
des données le dossier `time-diagnostics/` : `time-status.json`,
`time-events.jsonl` et sa rotation `time-events.1.jsonl`. Par défaut, aucun
fichier de diagnostic n’est écrit. Aucun timer ou thread supplémentaire n’est
créé pour ce diagnostic ; il dépend des observations reçues.

Deux journaux plafonnés à 256 Kio chacun, 128 frames en mémoire, au plus
16 événements/seconde et une publication de statut/seconde bornent le coût.
Les relevés contiennent UTC interne/Windows, QPC/éveil, qualité de lecture,
époques, compteurs d’incertitude/correction, état du suivi et pertes de journal.
Un statut ancien doit être présenté avec son âge, jamais comme un état live.
Une erreur d’E/S désactive le diagnostic sans interrompre la mesure.

Les compteurs d’incertitude sont aussi persistés sans journal. Ces fichiers et
les sauvegardes révèlent des horaires d’usage : les conserver privés et
anonymiser toute preuve publiée. Aucune commande SQL ou applicative n’est
acceptée par ce canal. La qualification matérielle et les performances complètes
restent distinctes des simulations : voir [PERFORMANCE](PERFORMANCE.md).
