# Chronox

Chronox est une application native Windows 10/11 en C++20. Elle conserve
localement le temps de session et l’activité clavier/souris dans SQLite, avec
un widget, un dashboard et un historique. Aucun compte, serveur ou cloud n’est
requis. L’interface actuelle est française ; l’internationalisation et les
offres professionnelles décrites dans la vision restent des objectifs futurs.

## Fonctionnement V3

- **Session** : temps comptabilisé lorsque Windows est éveillé et déverrouillé,
  pendant l’exécution de Chronox. Les durées sont monotones ; les dates et
  périodes suivent le calendrier local.
- **Clavier/souris** : mesure distincte, bornée par la session, incluant le délai
  d’inactivité : 5 minutes par défaut, réglable à 1/5/10/15/30 minutes. Désactivée,
  la détection fait suivre prospectivement le temps de session à ce compteur.
- **Historique** : navigation jour/semaine/mois/année, filtre par dates et sessions
  paginées ; activité non mesurée, zéro mesuré et incertitude restent distincts.
- **Confidentialité** : aucune touche, position de souris, application, capture
  ou contenu de fenêtre collecté. Les intervalles d’activité restent néanmoins
  des données personnelles. Aucun travail déclaré ou temps facturable n’est
  actuellement enregistré ; session et activité ne prouvent pas du travail.

**Limite d’intégration relevée dans le code :** le moniteur possède un timer à
1 Hz, mais son callback ne réalise pas de nouvelle observation d’horloge/entrée.
Les fournisseurs des vues et les événements déclenchent ces observations.
Une collecte à 1 Hz et des checkpoints espacés d’au plus une minute ne sont donc
pas garantis quand les vues ne sollicitent plus de données. Voir la
[SPEC](docs/SPEC.md#cadence-et-limite-dintégration) ; ce constat statique n’est
ni une correction de code ni une nouvelle qualification matérielle.

## Utiliser l’interface

Un clic gauche ou une activation clavier de l’icône de notification ouvre ou
réactive immédiatement le dashboard. Le menu contextuel donne aussi accès au
widget, au premier plan temporaire, au démarrage Windows et à Quitter Chronox.
Un clic sur le compteur du widget ouvre le dashboard ; la languette replie ou
déploie le widget. Ses vues couvrent aujourd’hui, cette semaine et ce mois.

Le dashboard comprend Vue générale, Historique et Paramètres. Ces derniers
permettent déjà de régler la détection d’inactivité. Fermer le dashboard le
masque ; masquer le widget n’arrête pas le processus. Utiliser **Quitter Chronox**
pour un arrêt normal. Le widget affiche la session ; les détails d’activité se
consultent dans le dashboard. La référence des gestes est [UI_SPEC](docs/UI_SPEC.md).

## Construire et vérifier

Prérequis : CMake 3.24+, Visual Studio 2022/MSVC, SDK Windows et cible x64.

```powershell
cmake -S . -B build -A x64
cmake --build build --config Release
ctest --test-dir build -C Release --output-on-failure
```

CMake télécharge SQLite 3.54.1 depuis sqlite.org avec vérification SHA-256 ;
la première configuration nécessite Internet. SQLite est liée statiquement.
Le noyau et le stockage sont testables hors Windows ; l’application graphique
et le moniteur nécessitent Windows. Les commandes ci-dessus ne constituent pas
une validation des transitions matérielles ou de l’esthétique.

Le binaire se trouve dans `build/src/Release/chronox.exe`, accompagné de
`assets/ui`. Le runtime Microsoft Visual C++ Redistributable 2015–2022 x64 peut
être nécessaire sur le poste cible. Le workflow Windows publie, après réussite,
un artefact `chronox-windows-x64` ; ce n’est pas un installateur commercial.

## Données et installation locale

Au lancement, Chronox ouvre `%LOCALAPPDATA%\Chronox\chronox.db` en mode Activity.
Une base ancienne reconnue peut être migrée vers V3 : **sauvegarder avant un
changement de version**. L’API `SessionDatabase::backupTo` fournit une sauvegarde
cohérente vers une destination neuve ; aucune planification automatique ni
interface de sauvegarde complète n’est annoncée. Une récupération après arrêt
inattendu retient uniquement le dernier checkpoint durable, sans ajouter le
temps hors processus. Une erreur d’intégrité est signalée sans remplacement
ou réparation automatique de la base.

Le script [install-local.ps1](scripts/install-local.ps1) installe le binaire et
ses PNG au chemin stable `%LOCALAPPDATA%\Programs\Chronox\chronox.exe`, avec un
raccourci du menu Démarrer, vérification SHA-256 et protection du binaire utilisé.
Il ne ferme pas Chronox et ne modifie ni sa base ni ses préférences. Exemple,
après qualification du candidat et décision d’installation :

```powershell
.\scripts\install-local.ps1 -Build
```

`-Launch` propose ensuite un lancement ; une instance existante empêche un
second suivi dans la même session Windows. Le démarrage avec Windows est une
option explicite, désactivée par défaut, qui nécessite l’installation stable.
Il utilise HKCU, sans élévation, et démarre discrètement avec le widget masqué.
L’activation ne copie pas une nouvelle version de l’application.

[uninstall-local.ps1](scripts/uninstall-local.ps1) conserve la base, les
sauvegardes et les préférences ; il demande confirmation pour les opérations
prévues. [clean-build.ps1](scripts/clean-build.ps1) cible les builds CMake
identifiés et protège ceux utilisés par un processus. Ces scripts proposent
`-WhatIf` ; le nettoyage n’est pas une procédure de sauvegarde.

## Documentation

| Référence | Responsabilité |
|---|---|
| [Vision produit](docs/PRODUCT_VISION.md) | Offres Personal/Pro/Teams, confidentialité et décisions ouvertes. |
| [Roadmap](docs/ROADMAP.md) | Jalons, dépendances et critères, sans dates promises. |
| [Spécification V3](docs/SPEC.md) | Comportement, stockage, intégration et limites actuelles. |
| [Moteur temporel](docs/TEMPORAL_ENGINE.md) / [activité](docs/ACTIVITY_ENGINE.md) | Règles de mesure et persistance. |
| [Interface](docs/UI_SPEC.md) | Écrans, commandes, ressources et qualification visuelle. |
| [Performances](docs/PERFORMANCE.md) | Protocoles actuels et portée des mesures disponibles. |
| [Archives](docs/archive/) | Rapports datés et preuves historiques, distincts de l’état courant. |
| [Revue Titanium E2.2](docs/E2_2_TITANIUM_PROTOTYPE.md) | Prototype isolé encore en revue, sans adoption générale. |

## Droits et publication des preuves

Aucune licence du projet n’est déclarée dans le dépôt ; aucune n’est choisie
par cette documentation. Avant distribution commerciale, clarifier les droits
sur le code, les illustrations de `assets/references` et `assets/ui`, les icônes
et les composants distribués. Les références artistiques et ressources
provisoires ne sont pas déclarées libres d’utilisation commerciale.

Les copies publiques des preuves masquent les chemins personnels, identifiants
de processus et horaires réels identifiés. Deux images de référence portent
des masques opaques ; les captures E2.1/E2.2 utilisent des fixtures et restent
inchangées. Les originaux sont conservés dans une archive privée hors dépôt.
Ces éléments peuvent subsister dans les anciens commits : aucune réécriture
de l’historique Git n’a été réalisée.
