# Performances — protocole et portée des preuves

Référence au code `e458471`, examinée le 13 novembre 2026. Aucune nouvelle
mesure, compilation ou exécution de tests n’est revendiquée ici. Les rapports
historiques gardent leurs dates, chiffres, environnements et limites ; leurs
résultats ne constituent pas un profil de la version actuelle en production.

## Preuves disponibles

| Référence | Ce qu’elle mesure ; limite |
|---|---|
| [Baseline P1/P1.2 et WSL](archive/PERFORMANCE_BASELINE.md) | Anciens échantillons de processus, stockage et requêtes ; Windows/WSL séparés. Ces mesures uniques ne sont pas répétées ici. |
| [Moteur V2](archive/TEMPORAL_ENGINE_RESULTS.md) | Banc natif moteur/SQLite sans UI, sur données synthétiques ; coût du diagnostic séparé. |
| [Activité P1.3.4](archive/P1.3.4_ACTIVITY_RESULTS.md) | Probes isolés V2/V3 et cycles de fenêtre de test ; pas de qualification prolongée du produit complet. |
| [Phases UI 1–2](archive/UI_PHASES_1_2_RESULTS.md), [référence française](archive/UI_DASHBOARD_REFERENCE.md) | Fixtures de présentation ; limites de captures alors consignées et dépassement mémoire de l’itération française conservé. |
| [E2.1](archive/E2_1_NATIVE_FINISH_REVIEW.md), [E2.2 en revue](E2_2_TITANIUM_PROTOTYPE.md) | Captures, essais ciblés et relevés courts de fixtures ; ni moteur installé, ni validation artistique générale, ni endurance. |

Un compteur CPU à zéro signifie qu’aucun incrément utile n’a été résolu pendant
l’échantillon. Une variation courte ne prouve pas un gain ; des handles stables
sur 100 cycles ne certifient pas l’absence de fuite sur plusieurs heures.
Les résultats FAIL, NON TESTÉ et NON CONCLUANT des étapes restent visibles.

## Comportement statique actuel à vérifier en mesure

- La boucle Win32 attend dans `GetMessageW`, avec un timer central à 1 Hz.
  **Ce timer ne réalise pas lui-même de nouvelle observation** dans le callback
  de `main.cpp`. Le widget et le dashboard sollicitent leurs fournisseurs de
  données selon leur visibilité ; voir [SPEC — cadence](SPEC.md#cadence-et-limite-dintégration).
  Ne pas déduire du seul timer une collecte permanente ou un checkpoint chaque minute.
- Le widget visible/déployé actualise à la seconde lorsque la session compte ;
  le dashboard visible possède un rafraîchissement de 15 secondes. Rendu,
  récupération des données et checkpoint sont des opérations distinctes.
- Les transactions durables incluent transitions et checkpoints ; SQLite utilise
  un journal DELETE et `synchronous=FULL`. Navigation ou repaint ne signifient
  pas une écriture par pixel ou par ligne ; mesurer les E/S réelles séparément.
- Les PNG sont décodés et mis en cache à la taille utile. Pas de rendu 3D
  permanent ni de thread applicatif supplémentaire pour le diagnostic ;
  les bibliothèques Windows peuvent créer leurs propres threads.
- SQLite est liée statiquement ; les imports et le runtime MSVC doivent être
  vérifiés sur le binaire réellement distribué, sans reprendre une ancienne taille.

## Protocole reproductible

Choisir avant l’acquisition : commit, hash du binaire, configuration Release,
Windows/SDK/runtime, CPU et processeurs logiques, DPI, dimensions clientes,
jeu de données, état de chauffe, durée et répétitions. Comparer la même fixture
et le même parcours ; ne pas confondre fixture, probe moteur et application.

1. Construire et exécuter les tests isolés sans utiliser la base personnelle :

   ```powershell
   cmake -S . -B build -A x64
   cmake --build build --config Release
   ctest --test-dir build -C Release --output-on-failure
   ```

2. Pour le rendu, utiliser les bancs et états de [UI_SPEC](UI_SPEC.md#revue-reproductible-et-limites).
   Échauffer les mêmes pages avant les relevés ; effectuer les comparaisons sans
   compilation/CTest simultanés, répéter les acquisitions et consigner le bruit.
3. Relever temps CPU cumulé et durée monotone d’observation. CPU « un cœur » =
   `100 × delta CPU / durée`, CPU machine = cette valeur divisée par le nombre
   de processeurs logiques. Relever mémoire privée/working set, handles,
   GDI/USER, threads et E/S, avec valeurs de début/fin et pics identifiés.
4. Mesurer séparément repos visible, widget rétracté/masqué, dashboard
   ouvert/masqué, activité/inactivité, transitions et navigation. Sur un profil
   isolé autorisé, vérifier directement la progression des observations et
   checkpoints dans chaque combinaison de visibilité : un écran figé seul
   ne démontre ni arrêt du moteur ni durabilité.
5. Exercer les cycles ouvrir/masquer/redimensionner, puis une session prolongée
   de plusieurs heures. Examiner tendances de mémoire/handles et E/S. WPR/WPA
   ou un outil équivalent peuvent compléter ; leur présence n’est pas une trace.
6. Qualifier séparément verrouillage, veille/reprise, hibernation et redémarrage
   réels dans une session dédiée. Préserver l’instance et les données courantes ;
   ne pas provoquer de transition matérielle ou de migration comme effet de
   bord d’un audit documentaire. Les simulations ne valident pas le matériel.
7. Contrôler les dépendances du candidat avec `dumpbin /dependents` et qualifier
   installation/mise à jour/restauration séparément des coûts du moteur.

Les probes et répétitions de migration décrits dans [ACTIVITY_ENGINE](ACTIVITY_ENGINE.md#validation-reproductible-isolée)
utilisent leurs propres copies ; leur destination doit être neuve. Une base
de grande taille doit être synthétique ou anonymisée. Conserver les traces
réelles privées ; publier seulement des résultats minimaux et des fixtures.

## Critères et limites d’acceptation

Définir le budget et le protocole avant la comparaison. Les marges des anciens
rapports étaient propres à leurs bancs ; elles ne constituent pas un SLA
commercial. Refuser une croissance répétée inexpliquée des ressources ou une
perte/double contribution ; documenter les écarts et leurs conditions sans
assouplir silencieusement les invariants.

L’endurance du produit complet, les scénarios matériels et la cadence avec
vues masquées restent à qualifier sur le candidat concerné. Les seuils définitifs,
la matrice des PC/Windows et le support relèvent du jalon Personal de la
[roadmap](ROADMAP.md). Aucun ancien résultat ne vaut acceptation automatique.
