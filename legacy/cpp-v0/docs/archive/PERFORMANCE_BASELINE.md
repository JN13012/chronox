# Mesures historiques P1, stockage et P1.2

> Archive extraite de PERFORMANCE.md à la consolidation du 13 novembre 2026.
> Résultats et environnements d’origine conservés ; aucune nouvelle mesure.
> Date explicitement consignée : P1.2, 2 novembre 2026. Les autres acquisitions
> n’étaient pas datées dans le document source. Ces chiffres ne qualifient pas V3.
> Protocole actuel : [PERFORMANCE.md](../PERFORMANCE.md).

## Résultats effectivement mesurés

Le prototype P1 a été configuré, compilé et exécuté sous Windows en MSVC
Release. Les mesures Windows ci-dessous sont de courts échantillons de
processus ; elles ne constituent pas un profil prolongé, un audit de fuites ni
une validation sur d’autres PC. WPR, `dumpbin` et Application Verifier étaient
installés ; `dumpbin` a servi à inspecter les imports du binaire. Les traces WPR
et Application Verifier n’ont pas été exécutées, et WPA n’était pas disponible.

Environnement de la mesure : Windows 11 Famille, build 26300, MSVC 19.44.35229,
Windows SDK 10.0.26100. Le widget et la console ont été lancés avec un
`LOCALAPPDATA` temporaire distinct afin de ne pas toucher à l’historique
personnel. Le binaire P1 final et ses ressources ont été construits dans
`build\src\Release`. Le poste était déverrouillé pendant les échantillons.

### Échantillons du processus Windows Release

CPU « un cœur » = delta du temps CPU du processus divisée par le temps mural,
exprimé en pourcentage d’un processeur logique. Les compteurs du processus ont
été lus une fois par seconde avec `System.Diagnostics.Process`. Les valeurs
mémoire, handles et threads sont les moyennes des relevés.

| État | Échauffement + échantillon | CPU moyen / p95 (un cœur) | Mémoire privée moyenne | Working set moyen | Handles moyens | Threads moyens |
|---|---:|---:|---:|---:|---:|---:|
| Console Release, moteur existant | 5 s + 30 s | 0 / 0 % | 1 653 965 octets | 9 917 235 octets | 120 | 3,6 |
| P1, widget déployé et suivi actif | 10 s + 30 s | 0,1544 / 1,5441 % | 8 043 042 octets | 26 411 418 octets | 243 | 13,9 |
| P1, languette rétractée et suivi actif | 2 s + 30 s après repli | 0 / 0 % | 8 025 156 octets | 25 891 362 octets | 243 | 13,4 |

La fenêtre P1 mesurée était de 250 × 250 pixels à 100 % DPI ; sa coque visible
fait environ 220 px. Après repli, sa fenêtre faisait 34 × 76 px. Le timer de
redessin du widget est arrêté en état rétracté ; le CPU mesuré était inférieur
à la résolution des relevés durant les 30 secondes observées. « 0 % » ne
garantit pas une inactivité permanente.

Les tailles des exécutables Release sur cette configuration étaient de
1 145 344 octets pour la console existante et 1 174 528 octets pour P1 après la
validation finale. Les ressources PNG fournies sont copiées à côté du nouvel
exécutable ; le dossier doit être conservé avec celui-ci. P1 utilisait environ
6,39 MB de mémoire privée, 16,49 MB de working set, 123 handles et 10 threads
de plus que la console dans ces échantillons. Le coût mémoire/handles/threads
des composants Win32, WIC, Direct2D et DirectWrite est donc mesurable et non
nul ; il reste à évaluer avec WPR/WPA et sur plusieurs configurations.

Ces relevés courts ne testent pas plusieurs heures de stabilité, les transitions
de veille ni la croissance mémoire dans le temps. La moyenne CPU de la console
était à 0 % pendant l’échantillon ; la comparaison n’établit pas un coût CPU
représentatif de toutes les scènes ou machines.

### Mesures portables antérieures sous WSL2

Les valeurs suivantes concernent uniquement des tests Linux Release ; elles ne
représentent pas les performances de l’interface ou d’un processus Windows.

Environnement des mesures portables : AMD Ryzen 7 7735HS, machine à 16
processeurs logiques, WSL2 Linux 6.18, GCC 15.2, CMake 4.4.4. La compilation
Release configure SQLite 3.54.1, la version épinglée du projet.

| Mesure | Résultat observé |
|---|---:|
| CTest complet, noyau et persistance, dont le cas de 100 000 intervalles anciens | 0,27 s, 2/2 suites réussies |
| Pic RSS de `chronox_core_tests` Release | 3 984 KiB |
| Durée de `chronox_storage_tests` Release avec 100 000 lignes | 0,17 s |
| Pic RSS de `chronox_storage_tests` Release avec 100 000 lignes | 8 320 KiB |
| Base synthétique de 100 000 intervalles fermés, index inclus | 7 368 704 octets, 1 799 pages de 4 096 octets |

Le RSS mesure le processus de test Linux, y compris son chargement et SQLite,
pas la mémoire privée de Chronox sous Windows. La taille de base a été mesurée
sur un jeu synthétique SQLite avec 100 000 intervalles et les index du schéma ;
elle donne environ 74 octets par intervalle pour ce jeu, et non une garantie de
taille pour toute répartition des données.

### Coût des rapports SQLite

Un benchmark SQL a comparé l’ancienne agrégation à la requête désormais
utilisée. Il a créé 100 000 intervalles fermés, espacés d’une heure à partir de
2015, puis un intervalle ouvert. Les deux requêtes ont été exécutées sur la même
base, avec cache chaud, 101 fois par période ; le tableau indique la médiane et
le 95e percentile des 100 dernières exécutions.

Cette mesure SQL a été exécutée dans WSL avec le module Python et SQLite 3.46.1,
et non avec l’amalgame SQLite 3.54.1 de l’application. La CTest Release avec
SQLite 3.54.1 vérifie séparément le résultat sur 100 000 intervalles anciens.

| Période locale | Ancienne requête, médiane / p95 | Requête indexée, médiane / p95 |
|---|---:|---:|
| Jour | 17,48 / 21,92 ms | 0,027 / 0,043 ms |
| Semaine | 17,37 / 20,57 ms | 0,019 / 0,022 ms |
| Mois | 18,81 / 22,93 ms | 0,027 / 0,039 ms |
| Année | 19,16 / 23,73 ms | 0,911 / 1,424 ms |

Le plan SQLite confirme que les rapports utilisent l’index de fin d’intervalle
pour parcourir les données de la période, et l’index unique partiel pour
l’intervalle ouvert. L’ancienne expression parcourait les intervalles
historiques précédant la fin de période ; les quatre rapports répétés à chaque
minute auraient donc ralenti avec l’historique. La nouvelle requête évite ce
parcours complet. La suite de tests contient un cas de régression avec 100 000
intervalles anciens, sans seuil de temps dépendant de la machine.

### Validation des vues du widget

La validation Release de la version à trois vues a compilé l’application et
les six suites CTest sous MSVC ; elles ont toutes réussi en 1,63 s. La suite
SQLite (0,92 s) inclut les régressions jour/semaine/mois, les jours distincts
avec du temps, le passage à minuit et des rapports face à 100 000 intervalles
historiques. Ces durées sont celles des tests et non une mesure de latence ou
de consommation du widget en fonctionnement.

Le rafraîchissement actif effectue trois lectures SQLite indexées (cumul du
jour, rapport de la semaine et rapport du mois). Le rapport hebdomadaire
calcule aussi les jours distincts en parcourant les intervalles déjà retournés ;
le rapport mensuel garde le même coût borné à sa période. Le rendu reste
Direct2D/DirectWrite et n’ajoute ni bitmap ni thread. Un échantillonnage CPU
interactif de cette version, WPR/WPA et une validation visuelle des trois vues
restent à effectuer manuellement.

## Validation P1.2 — 2 novembre 2026

Environnement : MSVC 19.44.35229, MSBuild 17.14.60, SDK Windows 10.0.26100.0.
Le build Release complet et les tests ont été exécutés dans un répertoire
isolé sous `%TEMP%`, car l’exécutable Release du dépôt était déjà utilisé par
une instance existante. Aucune instance n’a été arrêtée et aucun test n’a
ouvert `%LOCALAPPDATA%\Chronox\chronox.db`.

| Vérification | Résultat |
|---|---|
| Configuration CMake x64 et build complet Release | Réussis |
| CTest Release | 5/5 suites réussies en 1,63 s |
| Suites | noyau, stockage SQLite, présentation widget, moniteur Windows, démarrage Windows |
| Base utilisateur | Non utilisée ; les tests de stockage créent des bases temporaires |
| Registre Run utilisateur | Non modifié ; le test startup utilise et nettoie une clé HKCU isolée |

MSBuild a émis l’avertissement `MSB8029` parce que le répertoire de validation
était sous `%TEMP%` ; la compilation et l’édition de liens ont néanmoins
réussi. Ces tests automatisés ne remplacent pas les scénarios interactifs de
démarrage de session, Task Manager, veille/réveil ni l’essai de stabilité de
24 heures ; ceux-ci restent à exécuter sur Windows.
