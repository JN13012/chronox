# Chronox — spécification du comportement V3

Référence au code `e458471`, examinée le 13 novembre 2026. V3 désigne le socle
session/activité et le stockage ; la version CMake ne constitue pas une version
commerciale. Ce document décrit le comportement implémenté et ses limites.
Les [rapports archivés](archive/) conservent leurs verdicts propres ; aucun test
ou déploiement nouveau n’est revendiqué par cette consolidation.

## Périmètre

Application Windows 10/11 native C++20, un seul processus de suivi par session
Windows, sans service Windows, compte, serveur ou cloud. Elle comprend widget,
notification, dashboard, historique et paramètres de détection d’inactivité.
Les projets, déclarations de travail, heures facturables, exports métier et
équipes restent futurs : voir la [vision](PRODUCT_VISION.md) et la
[roadmap](ROADMAP.md). Les détails des écrans sont dans [UI_SPEC](UI_SPEC.md).

## Mesures et règles

| Mesure | Comportement implémenté |
|---|---|
| Session | Compte lorsque la session Windows est déverrouillée et le PC éveillé, pendant l’exécution de Chronox ; jamais une preuve de travail effectif. |
| Session continue | Repart après une interruption du suivi ; peut traverser minuit sans remise à zéro liée au seul calendrier. |
| Clavier/souris | Sous-ensemble distinct de la session, classé actif selon dernière entrée et seuil ; la grâce est incluse. Désactivation : suit la session pour les contributions futures. |
| Travail déclaré / facturable | Aucune source déclarative ou règle de facturation implémentée ; ne pas les déduire des mesures. |

Les règles détaillées sont centralisées dans le [moteur temporel](TEMPORAL_ENGINE.md)
et le [moteur d’activité](ACTIVITY_ENGINE.md). Les durées sont mesurées par les
compteurs monotones éveillés ; l’UTC civile observée et le calendrier local sont
séparés. Une correction civile ouvre une époque, sans réparer les dates passées.
Les époques peuvent se recouvrir civilement sans doubler les durées monotones.

Le suivi exclut les périodes verrouillées, suspendues ou hors exécution.
Une ambiguïté d’éveil détectée suspend la mesure, conserve les contributions
certaines et expose « Mesure incertaine » ; reprise/déverrouillage explicite
permettent une réconciliation, sans estimation rétroactive de l’inconnu.
Ces règles ne certifient pas la réception de tous les événements matériels.

Au lancement, WTS fournit l’état initial de verrouillage. Une lecture initiale
inaccessible ou invalide provoque une erreur explicite, sans état supposé.
Les notifications redondantes ne créent pas de durées supplémentaires.
`WM_TIMECHANGE` déclenche une observation ; une reprise interroge aussi l’état WTS.

## Cadence et limite d’intégration

Le moniteur installe un timer de 1 000 ms et attend les messages dans
`GetMessageW`. Dans le code examiné, son callback `onTick` lit seulement
`engine->snapshot()` : il n’appelle ni `observe()` ni `sampleWindowsInput()`.
Le snapshot n’avance pas seul les compteurs. Le test d’échéance du checkpoint
utilise également l’échantillon déjà contenu dans ce snapshot.

Les fournisseurs du widget/dashboard appellent `observe()`, ainsi que certains
événements et commandes. Le widget visible/déployé rafraîchit à la seconde
lorsque la session compte ; le dashboard visible a son timer de 15 secondes.
Un rafraîchissement demandé après checkpoint peut aussi solliciter les vues.

Il n’est donc pas exact d’annoncer une observation continue à 1 Hz lorsque les
vues ne demandent plus de données, ni une borne universelle de 60 secondes entre
deux checkpoints durables. La cible de checkpoint reste 60 secondes de
l’échantillon connu, avec écritures supplémentaires aux transitions utiles.
L’impact exact des différentes combinaisons de visibilité doit être qualifié
sur un profil isolé ; le constat est statique et n’est pas un résultat de test.
Aucun correctif n’est inclus dans cette mission documentaire.

## Stockage, intégrité et récupération

Données : `%LOCALAPPDATA%\Chronox\chronox.db`. Le point d’entrée choisit
explicitement `StorageMode::Activity` ; il crée ou fait évoluer une base
reconnue jusqu’au schéma 3. Les migrations successives utilisent des
transactions propres à chaque évolution ; une version future inconnue est refusée.

| Ensemble | Responsabilité |
|---|---|
| `session_intervals` V1 | Historique conservé ; pour une ligne interrompue, lecture limitée au checkpoint durable. |
| `temporal_runs`, `measured_spans` V2 | Sessions mesurées, durées indépendantes et époques civiles. |
| `activity_tracking_runs`, `activity_spans`, `activity_coverage` V3 | Activité, mode/seuil historiques, incertitudes et disponibilité de mesure. |

Les contraintes empêchent contributions négatives, régressions et chevauchements
monotones interdits. L’activité reste incluse dans la session correspondante.
La couverture n’ajoute aucune durée : non mesuré, zéro mesuré et couverture
partielle gardent des significations différentes. Aucun historique d’activité
n’est reconstruit à partir de V1/V2.

`PRAGMA quick_check` précède migration/récupération. Une base incohérente est
signalée sans réparation, remplacement ou suppression automatiques.
Un checkpoint met à jour la contribution ouverte ; les écritures de session,
activité et couverture sont atomiques dans la transaction de persistance.
Les contributions en attente survivent à un échec d’écriture dans le processus
pour un nouvel essai idempotent.

Après interruption, la récupération clôt les indicateurs ouverts à leur dernier
état durable, sans prolonger jusqu’au redémarrage. La queue non sauvegardée en
RAM peut être perdue ; sa borne ne peut pas être annoncée comme toujours
inférieure à une minute compte tenu de la limite d’intégration ci-dessus.
`ReadOnly` ouvre V1/V2/V3 avec READONLY/query_only, sans migration ou récupération.
`Measured` reste le mode session V2 ; `Legacy` sert à la compatibilité V1.

`backupTo` produit une copie cohérente par l’API SQLite, vers une destination
neuve, publiée après réussite. Elle contient les contributions durables, pas
le temps encore en RAM. Aucun planificateur de sauvegardes ni retour arrière
transparent V3→V2 n’est fourni. Ne pas restaurer une ancienne base par-dessus
de nouvelles contributions ; qualifier toute migration sur copie avant usage.

## Historique et préférences

`queryHistory` consulte les contributions par période/ancre ou plage ;
`querySessionPage` borne les lignes chargées et `queryActivity` expose l’activité.
Les bornes sont calendaires locales : lundi–dimanche, mois/année réels, journées
DST de 23 ou 25 heures. Les jours avec session sont ceux dont la durée est
positive ; une moyenne par jour actif ne porte pas sur tous les jours calendaires.
Les dates futures déjà enregistrées restent consultables sans déplacer l’UTC
courante. Une durée ne doit pas être recalculée à partir d’une longueur graphique.

HKCU conserve la page du widget et le couple activation/seuil d’activité.
Position, repli et premier plan du widget ne sont pas persistés dans le code
examiné. Le démarrage Windows est distinct, désactivé par défaut : il référence
l’installation stable et nécessite ses PNG. Son activation ne réalise aucune
installation. Le script local remplace le chemin stable après préparation et
contrôles, et refuse un binaire stable utilisé ; il ne publie pas systématiquement
une nouvelle installation par version. Voir le [README](../README.md).

## Qualification

Les suites automatisées isolées et rapports datés ne certifient ni l’état
actuel d’une installation ni le comportement matériel. Restent à qualifier pour
la distribution : cadence avec vues masquées, checkpoints/récupération, veille
moderne/S3/hibernation, transitions réelles, ouverture de session automatique,
longue durée et accessibilité/DPI physiques. Les protocoles sont dans
[PERFORMANCE](PERFORMANCE.md) et [UI_SPEC](UI_SPEC.md).
