# Chronox — Spécification des KPI et règles métier

| Métadonnée | Valeur |
|---|---|
| Version | 1.0 |
| Date | 2026-12-14 |
| Phase | 02.8 — Consolidation |
| Statut | Arbitrages 02.1–02.7 validés ; précisions et clôture 02.8 à ratifier |
| Périmètre | V1.0–V1.5 ; règles cibles, non constat de l'implémentation |
| Références | [UX](CHRONOX_UX_SPECIFICATION.md) · [Roadmap](../product/PRODUCT_ROADMAP.md) · [Vision](../product/PRODUCT_VISION.md) |

## 1. Autorité et conventions

Ce document centralise les règles métier utilisées par le dashboard, les analyses, le calendrier, les projets, les objectifs, les records et les exports. Les 65 arbitrages ci-dessous reproduisent les choix explicites de la phase 02. Les règles d'intégrité et de priorité du moteur hybride ont également été approuvées en 02.7. Les précisions normatives proposées dans les sections suivantes sont soumises à la ratification de 02.8 ; les décisions ouvertes sont isolées en §12. En cas de conflit, la décision explicite la plus récente prévaut. La règle d'inactivité est bien la comptabilisation jusqu'au seuil, et non le retrait rétroactif. Les règles automatiques simples sont bien en V1, et non reportées à V2.

Les valeurs chiffrées des maquettes ne sont pas des données réelles. Toute statistique décrit du temps enregistré et non une mesure objective de productivité. Les calculs sont centralisés ; les vues et exports consomment les mêmes résultats. Aucune modification du dépôt ou du moteur n'est autorisée par cette phase seule.

## 2. Registre des 65 arbitrages validés

| ID | Décision |
|---|---|
| T01 | Semaine calendaire lundi–dimanche. |
| T02 | Périodes calendaires et glissantes distinctes. |
| T03 | Fenêtres glissantes 7, 14, 30, 90 et 365 jours, aujourd'hui inclus. |
| T04 | Intervalles personnalisés par dates inclusives dans l'interface. |
| T05 | Horodatages UTC. |
| T06 | Fuseau de référence stable et configurable. |
| T07 | Précision interne cible milliseconde. |
| T08 | Répartition aux frontières sans duplication des sessions. |
| T09 | Comparaison à avancement équivalent. |
| T10 | Distinction zéro, données absentes et dates futures. |
| S01 | Seuil d'inactivité par défaut : 5 minutes. |
| S02 | Comptabilisation jusqu'au seuil d'inactivité. |
| S03 | Interruption : clôture puis nouvelle session. |
| S04 | Travail hors ordinateur : ajout manuel autorisé. |
| S05 | Ajout, modification, division, fusion et restauration avec audit. |
| S06 | Chevauchements : détection et résolution explicite. |
| S07 | Sauvegarde des sessions actives toutes les 30 secondes. |
| S08 | Crash : clôture au dernier point fiable. |
| S09 | KPI principal : temps enregistré automatique et manuel. |
| A01 | Moyenne calendaire et moyenne par jour actif. |
| A02 | Dashboard : moyenne journalière de la semaine. |
| A03 | Journée en cours incluse avec indication provisoire. |
| A04 | Sessions : moyenne, médiane, minimum, maximum et distribution. |
| A05 | Comptage par identifiants uniques intersectant la période. |
| A06 | Comparaison à avancement équivalent par défaut. |
| A07 | Couleurs neutres, sans jugement de performance. |
| A08 | Attribution exclusive, remontée hiérarchique, temps non attribué. |
| A09 | Indicateurs objectifs de régularité sans score global. |
| G01 | Graphique principal : heures journalières + moyenne glissante. |
| G02 | Fenêtre par défaut : 30 jours. |
| G03 | Moyennes glissantes 7 et 30 jours. |
| G04 | Heatmap : échelle horaire fixe. |
| G05 | Projets : barre horizontale segmentée. |
| G06 | Courbe cumulative : Analyses uniquement. |
| G07 | Granularité automatique avec choix manuel. |
| G08 | Animations graphiques subtiles et désactivables. |
| G09 | Actualisation analytique toutes les 30 secondes. |
| O01 | Objectifs journalier, hebdomadaire, mensuel indépendants. |
| O02 | Objectif configurable pour chaque jour de semaine. |
| O03 | Modifications futures par défaut ; immédiates explicites et tracées. |
| O04 | Dépassement : pourcentage réel sans bonus. |
| O05 | Aucun report des heures. |
| O06 | Notifications facultatives et configurables. |
| O07 | Conservation des objectifs et résultats historiques. |
| O08 | Objectifs globaux uniquement en V1. |
| O09 | Trophées : atteinte et régularité, pas de bonus de dépassement. |
| R01 | Six collections thématiques. |
| R02 | Noms anglais, identité spatiale internationale. |
| R03 | Six niveaux visuels. |
| R04 | Trophées et collections sans XP. |
| R05 | Avatar, bannière, titre et vitrine personnalisables. |
| R06 | Jours actifs cumulés sans séries obligatoires. |
| R07 | Déblocage rétroactif selon données disponibles. |
| R08 | Réévaluation et retrait tracé des trophées invalides. |
| R09 | Composant facultatif des prochains trophées sur le dashboard. |
| P01 | Plusieurs espaces de travail locaux facultatifs. |
| P02 | Sous-projets imbriqués et tâches facultatives. |
| P03 | Catalogue de catégories prédéfini et entièrement personnalisable. |
| P04 | Tags multiples facultatifs. |
| P05 | Attribution manuelle pendant et après les sessions. |
| P06 | Sélecteur rapide et raccourci global. |
| P07 | Tâches simples avec statut. |
| P08 | Estimations horaires facultatives par projet et tâche. |
| P09 | Projets planifiés, actifs, suspendus, terminés, archivés. |
| P10 | Attribution hybride V1 : manuelle et règles déterministes avec apprentissage des associations ; extensions, analyse contextuelle avancée et IA en V2. |

## 3. Contrat temporel (T01–T10)

### 3.1 Périodes et précision

- Capture d'un instant de référence `as_of` unique par calcul. Les résultats d'une vue partagent cet instant. Stockage UTC à précision cible milliseconde ; conversion dans le fuseau statistique de référence lors du découpage. Fuseau initial issu du système ; modification explicite, sans changement silencieux lors d'un voyage. L'ambiance graphique peut suivre l'heure locale du système indépendamment.
- Intervalles semi-ouverts `[start, end)` ; seuls les intervalles positifs contribuent. `overlap(a,b) = max(0, min(a.end,b.end) - max(a.start,b.start))`. Additionner en unités entières internes, arrondir uniquement à l'affichage.
- Jour : minuit local jusqu'à `as_of` ou fin du jour historique. Semaine : lundi minuit à lundi suivant. Mois : premier jour à premier jour suivant. Année : 1er janvier à 1er janvier suivant. Toute période actuelle est bornée à `as_of`. Total : historique disponible jusqu'à `as_of`.
- Fenêtre glissante N jours : minuit local de la date courante moins N−1 jours jusqu'à `as_of` (ou à la borne historique sélectionnée). Ce n'est pas N×24 heures. Personnalisée : dates inclusives en UI, converties en début de premier jour et début du jour suivant la dernière date ; données futures jamais comptées.
- Utiliser des dates calendaires, pas des additions constantes de 86 400 secondes. DST : 23 ou 25 h possibles ; conserver les instants UTC distincts pour une heure locale répétée. En saisie manuelle, refuser une heure inexistante ou demander une résolution explicite d'une heure ambiguë. La bibliothèque et les identifiants de fuseaux Windows/IANA restent à auditer.
- Changement du fuseau : répartition calendaire et records recalculés, durée UTC totale inchangée. Historique d'objectif : conserver le contexte de période et fuseau applicable ; comportement exact après changement à ratifier/auditer avant implémentation.

### 3.2 Couverture et états des données

Distinguer `observé`, `partiel`, `indisponible`, `futur`. Un intervalle sans session n'est pas la preuve que le suivi était disponible. Zéro uniquement si la couverture est établie ; absence de données sinon. Les durées connues restent visibles si couverture partielle, avec marqueur. Ne pas inventer la couverture historique à partir des seules sessions. Une journée comprenant une session connue est active même si sa couverture est partielle ; le taux et les moyennes doivent afficher leur couverture. **Précision proposée à ratifier** : exclure les jours entièrement indisponibles des dénominateurs ; inclure les jours partiellement observés avec indication de couverture et résultat provisoire, sans extrapolation. Aujourd'hui inclus comme journée en cours. Les périodes futures ne comptent pas.

## 4. Sessions et durées (S01–S09)

### 4.1 Mesures

| Mesure | Contrat |
|---|---|
| Présence | Temps connecté / ordinateur disponible, seulement si observable ; pas le KPI principal. |
| Activité détectée | Intervalles issus du suivi automatique selon le seuil configuré. |
| Déclaré | Intervalles saisis manuellement, avec provenance. |
| Enregistré | Union sans doublon des intervalles automatiques et manuels valides, après corrections. |
| Attribué | Sous-ensemble du temps enregistré associé à un projet. |
| Non attribué | Complément du temps attribué. |
| Concentration, facturable, approuvé | Notions futures distinctes ; jamais inférées du KPI V1. |

### 4.2 Cycle de suivi

- Attente → activité détectée → session active → clôture. L'interruption crée une nouvelle session lors d'une reprise admissible ; un changement de projet ou de date n'en crée pas.
- Inactivité : seuil configurable, défaut 5 min. Si dernière interaction à 10:00 et aucune nouvelle jusqu'au seuil, clôturer à 10:05, même si la détection technique survient plus tard. Une interaction avant le seuil maintient la session. Si un verrouillage, une pause ou une veille intervient avant 10:05, clôturer à cet événement. Le temps après la clôture n'est pas comptabilisé. Ne jamais retirer rétrospectivement les 5 minutes validées. Limites de configuration à fixer avec UX/technique (1–30 min proposée précédemment).
- Verrouillage, veille, arrêt et pause manuelle : clôture à l'événement fiable. Reprise automatique seulement après retour des conditions d'activité ; une pause manuelle persistante interdit la reprise automatique, même après redémarrage. Reprise manuelle réautorise le suivi. L'interface ne pilote pas le temps par ses propres ticks.
- Crash : checkpoint durable toutes les 30 s pendant une session active ; reprendre l'historique jusqu'au dernier point fiable, sans combler l'intervalle inconnu. Clôture et reprise idempotentes. Horloge monotone adaptée à l'activité pour durée ; UTC pour positionnement ; détecter les corrections d'horloge et ne pas créer de durées négatives ou fictives. Si la réconciliation monotone/UTC est ambiguë, préserver l'évidence et signaler le cas.
- Instance unique pour le suivi local, y compris entre espaces de travail. Transactions atomiques et migrations préservant les données. Ne pas recalculer le passé avec une nouvelle définition du seuil ; conserver les politiques/provenances historiques lorsqu'elles sont disponibles.

### 4.3 Intervalles, segments et corrections

Une session porte une identité stable et des intervalles comptabilisés. **Précision proposée** : pour permettre une fusion de sessions non contiguës, représenter conceptuellement plusieurs intervalles disjoints sous une identité de session ; ne jamais facturer la lacune entre eux. La représentation SQL exacte reste à auditer. Les segments partitionnent le temps compté, y compris le non-attribué ; aucun segment hors intervalle ni chevauchement. Un changement de contexte crée une frontière seulement si l'attribution effective change. Les durées actives provisoires sont bornées à `as_of` et aux événements connus.

Ajout manuel, correction des bornes, division, fusion, réattribution, suppression logique, restauration et annulation journalisés avec identifiants, avant/après, date, nature, provenance et lien vers l'opération annulée. Correction de la durée d'une session active après clôture ; changement d'attribution pendant l'activité permis. Lors d'un chevauchement, afficher les intervalles en conflit, proposer découpage/correction/annulation ; aucune résolution silencieuse. Avant confirmation, ne jamais compter deux fois une même durée. Une restauration est soumise aux mêmes contrôles. Les exports sont issus de l'état valide courant ; journal séparé si export prévu. Un effacement physique de données sensibles, distinct de la suppression logique, reste à définir en politique de confidentialité.

## 5. Agrégations et KPI (A01–A09)

Soit P une période, S l'ensemble des sessions valides, I(s) l'union des intervalles comptés de s. `d(s,P) = durée(I(s) ∩ P)` ; `T(P) = durée(union des I(s) ∩ P)`. Dans l'état réconcilié, les intervalles de sessions distinctes ne se chevauchent pas, donc `T = somme d`. `N(P) = nombre d'identifiants distincts s tels que d(s,P)>0`. Une session traversant minuit ou plusieurs projets peut compter dans plusieurs vues mais une seule fois dans la période globale. Une session active sans durée positive ne compte pas encore (précision proposée). Les segments ne gonflent pas N.

| KPI | Formule / comportement |
|---|---|
| Temps enregistré | T(P), affichage h/min ou h/min/s selon composant. |
| Sessions | N(P), actives incluses si durée positive. |
| Moyenne calendaire | T / nombre de jours observés, incluant repos connu et aujourd'hui provisoire. |
| Moyenne jour actif | T / nombre de dates locales avec durée positive. |
| Jours actifs | Nombre de dates distinctes avec temps enregistré positif. |
| Taux de jours actifs | Jours actifs / jours observés × 100 ; couverture explicitée. |
| Moyenne hebdo normalisée | Moyenne calendaire × 7 ; ne pas assimiler à une vraie semaine complète. |
| Moyenne mensuelle complète | Moyenne des totaux des mois clos et suffisamment observés, échantillon explicite. |
| Moyenne session | Somme des d(s,P) / N(P), uniquement dans la période. |
| Médiane session | Médiane des d(s,P) ; si effectif pair, moyenne des deux centrales. |
| Min / max session | Extrêmes des d(s,P). Pour record de session entière, voir §9. |
| Distribution | Effectifs par classes de durée tronquée à P : [0,15 min), [15,30 min), [30,60 min), [1,2 h), [2,4 h), [4 h,+∞). |
| Régularité | Écart-type population proposé sur les heures journalières observées ; coefficient de variation = écart-type / moyenne si moyenne > 0. |
| Attribution | T_attribué / T × 100 ; T_non_attribué = T − T_attribué. |

Si dénominateur nul, afficher N/A (pas zéro). Durées moyennes, minima et maxima N/A sans session. Les cinq cartes permanentes aujourd'hui/semaine/mois/année/total ignorent les filtres de la zone analytique ; chacune étiquette clairement sa période. Le jour et la semaine dominent ; moyenne calendaire semaine sur le dashboard. Les deux moyennes et la distribution sont accessibles dans Analyses. Une session active, une période en cours ou une couverture incomplète rend les résultats concernés provisoires.

### 5.1 Comparaisons

`delta = courant − référence`; `delta_pct = 100 × delta / référence` si référence > 0. Si référence=0 connue, afficher variation absolue seulement. Si référence indisponible, aucune comparaison. Les durées ne sont pas un score : violet/bleu/neutre pour évolution ; vert pour validation, rouge pour erreurs.

- Jour en cours vs veille à même heure locale ; semaine en cours vs même jour de semaine et même heure ; mois/année en cours vs même avancement calendaire. En cas de date inexistante dans la référence (p. ex. 31 ou 29 février), tronquer les deux fenêtres à une borne commune comparable ; préciser les dates. **Précision proposée** : pour DST, utiliser les mêmes repères civils et signaler les durées réelles différentes ; ne pas prétendre à une égalité d'heures exposées. Les politiques exactes de comparaison ambiguë sont à valider avant code.
- Périodes closes calendaires : comparer leurs totaux et leurs moyennes journalières si longueurs différentes. Fenêtre glissante : bloc de N dates précédentes, tronqué au même avancement du dernier jour. Personnalisée : bloc précédent de même nombre de dates, même convention. Si couverture insuffisante, marquer partiel et ne pas présenter une variation comme exhaustive ; ne pas assimiler absence à zéro.

## 6. Graphiques (G01–G09)

| Surface | Graphique | Donnée / interaction |
|---|---|---|
| Dashboard | Heures par jour + moyenne glissante | 30 jours défaut ; 7/14/30/90 proposés ; ligne 7 j défaut, 30 j disponible. |
| Dashboard | Histogramme semaine | Lundi–dimanche, ligne moyenne calendaire, clic vers jour. |
| Dashboard | Timeline quotidienne | Intervalles et segments, interruptions, provenance et session active ; clic détail. |
| Dashboard | Heatmap annuelle | Une case par date, clic calendrier ; année réelle, semaines nécessaires y compris années bissextiles. |
| Dashboard V1.2 | Répartition projet | Barre segmentée, non attribué visible, filtrage. |
| Analyses | Activité et moyennes glissantes | 7/30 jours ; contrôle de légende ; filtres et zoom. |
| Analyses | Histogrammes / comparaisons | Jour, semaine, mois, granularité adaptée. |
| Analyses | Courbe cumulative | Somme progressive des durées observées, signaler lacunes ; absente du dashboard. |
| Analyses | Distribution sessions et heures quotidiennes | Effectifs dans classes explicites ; afficher N et période. |
| Analyses | Heatmap horaire / moyenne jour de semaine | Agréger minutes par jour de semaine et heure, normaliser par occurrences observées pour comparaison ; DST signalé. |
| Analyses | Projet / catégorie | Agrégats exclusifs sur une même dimension ; catégories indépendantes des projets. |

Moyenne glissante k : moyenne des durées journalières sur k dates calendaires, dont la date courante et les k−1 dates précédentes ; récupérer les dates précédant la fenêtre affichée si nécessaire. **Précision proposée** : calcul sur dates disponibles, afficher n/k et caractère partiel ; N/A si aucune donnée ; journée actuelle provisoire. Ne pas interpoler les valeurs manquantes comme des zéros ; distinguer visuellement lacunes et futur. Heatmap fixe proposée : 0 ; ]0,2 h[ ; [2,6 h[ ; [6,12 h[ ; ≥12 h ; données inconnues en état distinct. Ces seuils numériques ne sont pas explicitement ratifiés. Aucun niveau n'est une note de qualité.

Granularité défaut : jour→heure, semaine/mois→jour, 90 jours→jour ou semaine selon lisibilité, année→mois, total→mois/année ; sélection manuelle compatible. Tooltips : dates, durée, sessions distinctes, état de couverture ; clic avec filtre transmis ; clavier, légende et retour. Chronomètre UI seconde ; analytique 30 s ; corrections et filtres immédiatement. Cache/invalidations ciblés ; ne pas redessiner ni scanner tout l'historique à chaque tick. Animations courtes désactivables. Exports CSV/JSON des données filtrées (contrat exact à fixer, durée exacte et fuseau explicites).

## 7. Objectifs (O01–O09)

Objectifs indépendants et facultatifs : journalier (planning par jour de semaine), hebdomadaire lundi–dimanche, mensuel calendaire. Pas d'objectif annuel ou par projet en V1. Aucune cible imposée. Jour à zéro/désactivé = pas d'objectif ; distinguer de 0 % d'un objectif positif. Une durée positive est nécessaire à tout objectif activé. Temps du jour de repos inclus dans semaine/mois. Aucun report.

`progression = T(P)/cible × 100`; `reste = max(0,cible−T(P))`. Barre saturée à 100 %, pourcentage réel visible, pas de bonus. Résultats provisoires pendant la période ; état final recalculable après correction. Objectifs non atteints présentés neutrement. Conserver versions, dates d'effet, cible, période et résultat ; modification future par défaut, immédiate sur confirmation et trace, sans réécriture silencieuse des périodes closes. L'objectif hebdomadaire ne découle pas automatiquement du planning journalier.

Notifications facultatives ; proposition 50/75 % désactivées par défaut, 100 % activable, pas de notification pour échec ou dépassement. Dédoublonnage par objectif/période/seuil même après redémarrage et correction. Pour trophées liés aux objectifs, utiliser les périodes closes et les cibles applicables ; ne pas récompenser plusieurs fois une même période ou un dépassement. Le traitement des changements immédiats pour l'éligibilité des trophées est à préciser dans le catalogue.

## 8. Projets, catégories et règles hybrides (P01–P10)

### 8.1 Modèle logique et cycle de vie

Espace local → projet → sous-projets imbriqués → tâche facultative. Espace par défaut utilisable sans configuration. Une catégorie principale facultative par segment, tags multiples facultatifs indépendants ; tags non additifs. Catalogue initial proposé : développement, cybersécurité, recherche, formation, documentation, design, tests/validation, réunions, administration, autre ; entièrement modifiable. Projets planifiés/actifs/suspendus/terminés/archivés ; tâches à faire/en cours/terminées. Fin déclarée humainement. Estimations horaires facultatives, non objectives de performance, pas de budget financier V1.

Chaque segment a au plus un projet direct, une tâche cohérente avec ce projet, une catégorie, des tags et une provenance. Un segment sans projet reste compté. Une durée enfant remonte à ses ancêtres exactement une fois ; ne pas additionner parent agrégé et enfants. Interdire cycles, références incohérentes et attribution à un projet archivé. Un déplacement hiérarchique est audité et recalcule les agrégats ; ne pas effacer l'historique. **Précision proposée** : l'espace de travail appartient à l'attribution ; une seule activité temporelle locale globale, avec filtrage par espace. Si pas de contexte choisi, espace par défaut ; aucune duplication inter-espaces. Suppression logique restaurable. Politique de reparentage inter-espaces et références aux estimations à préciser en audit.

KPIs projet : temps par période, sessions distinctes intersectant ses segments, nombre de segments, jours actifs, moyennes, dernière activité, évolution et comparaison, ventilation sous-projets/catégories, estimation vs réel si disponible. Les projets parents agrègent les enfants. Le temps non attribué reste visible et entre dans le total global. Le filtrage par catégorie/tag ne fabrique pas une nouvelle durée.

### 8.2 Attribution hybride V1

- Attribution manuelle pendant/après session, sélecteur rapide et raccourci global. Changement effectif clôture le segment courant et ouvre le suivant sans toucher à la session. Édition rétrospective possible avec journal. Le mode manuel forcé doit être clairement affiché et révocable ; **proposition** : persiste jusqu'au retour explicite au mode automatique, sans appliquer rétroactivement une sélection live.
- Collecte contextuelle facultative, locale et minimale, limitée aux signaux réellement disponibles : identité de l'application active et titre de fenêtre autorisé ; chemin/domaine seulement si accessible sans extension ni collecte intrusive. Ne pas promettre de récupérer le dossier actif de toutes les applications, les URL de tous les navigateurs ou les conversations ChatGPT. Aucun keylogger, capture d'écran, lecture de contenu, LLM ou transfert distant V1.
- **Ordre d'application clarifié** : barrière de confidentialité AVANT tout accès aux signaux contextuels (indépendante de l'attribution) ; le choix manuel explicite prime pour l'attribution ; ensuite règle spécifique puis générale ; sinon non attribué. Même en manuel, une exclusion ne doit jamais être contournée. Une application exclue de la collecte peut continuer le suivi horaire si ce dernier est autorisé ; mode pause/privé total distinct à préciser. Aucun signal interdit enregistré dans le journal.
- Règles : conditions simples autorisées, activation/désactivation, édition, suppression logique, test et prévisualisation. **Proposition d'implémentation** : ordre explicite et spécificité documentée (p. ex. application+titre avant application seule) ; égalité contradictoire → non attribué et conflit à résoudre, jamais choix arbitraire. Ne pas attribuer par continuité supposée si le contexte a disparu. Signaux temporaires perdus → non attribué sauf mode manuel explicite.
- Apprentissage = suggestion de créer une association à partir d'une correction ; consentement explicite avant activation. Pas d'apprentissage opaque. Application future par défaut ; rétroactivité uniquement si les signaux nécessaires ont été conservés légalement et sont disponibles, avec prévisualisation/confirmation, sans écraser une correction manuelle silencieusement. Règle archivée/invalide ou projet archivé : désactivation. Trace de provenance (manuel/règle/non attribué), identifiant/version de règle, instant et raison minimale ; pas de stockage brut superflu.
- V2 : extensions IDE/navigateur, Git approfondi, signaux enrichis, IA et daily/weekly reports avec validation humaine. V3 facturation ; V4 cloud. Aucun de ces modules n'est à développer maintenant.

## 9. Records, jalons, trophées et profil (R01–R09)

Records descriptifs : journée/semaine/mois/année maximales, plus longue session complète (durée comptée hors interruptions) ; proposer records de périodes closes, état provisoire pour une période active, signaler couverture incomplète. Les records sont calculés sur l'historique valide et recalculés après correction. Égalités à départager par date la plus ancienne proposée, ou exposer toutes les occurrences. Jalons cumulés horaires, sessions uniques et jours actifs ; pas de prime au dépassement, pas de série obligatoire. Un trophée = règle déterministe versionnée, avec identifiant, état, preuve mesurée, version, date d'acquisition/révocation et notification dédupliquée. Acquisition rétroactive si preuves suffisantes, sinon non supposée. Réévaluer après correction et restaurer si la condition redevient valide ; éviter les notifications répétitives.

| Collection cible | Sens | Version |
|---|---|---|
| EXPLORER | Temps cumulé | V1 |
| CONSTELLATION | Jours actifs cumulés | V1 |
| NAVIGATOR | Objectifs atteints | V1 |
| PIONEER | Projets achevés déclarés | V1 |
| ARCHITECT | Organisation / attribution | V1 |
| MASTERMIND | Rapports et réalisations étayées | V2 |

Six niveaux visuels : Common, Uncommon, Rare, Epic, Legendary, Mythic (noms proposés ; pas de rareté mesurée). Les titres sont anglais ; descriptions localisables. Pas d'XP, classement mondial ou récompense aléatoire. La collection MASTERMIND relève de la vision à long terme ; pas de trophée V2 attribué sur données V1. Profil local avec avatar, bannière, titre, vitrine de trophées ; composant facultatif des prochains accomplissements. Propositions non définitives : EXPLORER 10/50/100/250/500/1000/2500/5000/10000/25000 h ; Constellation 1/30/365 jours ; Navigator premier objectif, 10 semaines, 12 mois ; Pioneer 1/10 projets ; Architect 1 semaine/30 jours attribués. Catalogue complet, seuils et qualification minimale de jour actif pour trophées (distincte du KPI « jour actif ») à ratifier dans une spécification dédiée avant V1.3. Les jalons de sessions sont descriptifs ; ne pas encourager la fragmentation artificielle. Éviter les records célébrant nuits blanches ou excès horaires.

## 10. Invariants et contrats transversaux

1. Unité de base entière ; jamais de durée négative, ni future, ni double comptage. Frontières semi-ouvertes, somme exacte des partitions sur même période et couverture.
2. Identités stables et références valides. Segment inclus dans les intervalles comptés ; session et segments distincts ; temps non attribué conservé. Pas de cycle projet.
3. Les mutations métier, audit et invalidation des agrégats forment une opération cohérente ; transaction/rollback et reprise idempotente. Une correction n'efface pas la provenance. Les anciennes règles du moteur ne sont pas appliquées rétroactivement sans consentement et preuve.
4. Statistiques calculées sur le même snapshot et mêmes filtres ; pas de divergence entre UI, exports, calendrier et projets. N/A ≠ 0 ≠ futur ; couverture affichée. Les sommes de comptes distincts (sessions/jours) ne sont pas additives.
5. Respect de la confidentialité avant collecte ; contrôle utilisateur et absence de dépendance réseau. Le temps et le nombre de sessions ne prouvent pas la qualité du travail.
6. Traçabilité introduite dès première mutation (V1.2 au plus tard pour attributions, plus tôt si correction) ; V1.4 finalise le workflow, pas les garanties.

## 11. Oracles d'acceptation à transformer en tests

Scénarios spécifiés, non exécutés sur le logiciel. Exemples indépendants avec données synthétiques ; sauf indication, dates en Europe/Paris sans DST dans l'intervalle et couverture connue. Les oracles sur les précisions proposées doivent être ratifiés avant implémentation.

| ID | Cas | Attendu |
|---|---|---|
| C01 | 13 déc. 2026 22:00 → 14 déc. 03:00 | 2 h dimanche, 3 h lundi, 5 h total, une session distincte ; 2 h semaine précédente, 3 h nouvelle. |
| C02 | 31 déc. 2026 23:00 → 1 janv. 2027 02:00 | 1 h ancienne année/mois, 2 h nouvelle, une session globale. |
| C03 | Session fin exacte à minuit | Aucune contribution au jour suivant. |
| C04 | Fenêtre 7 jours au 17 déc. 18:00 | 11 déc. 00:00 → 17 déc. 18:00 ; semaine commence le 14. |
| C05 | Personnalisé du 7 au 13 déc. inclus | 7 déc. 00:00 → 14 déc. 00:00. |
| C06 | Europe/Paris 29 mars 2026 01:30 → 03:30 | 1 h réelle. |
| C07 | Europe/Paris 25 oct. 2026 01:30 → 03:30 | 3 h réelles ; deux occurrences de l'heure 02. |
| C08 | 29 fév. 2028 | Date valide, intégrée aux vues calendaires. |
| C09 | Changer le fuseau de référence | Total UTC inchangé, regroupements recalculés. |
| C10 | 10:00 dernière interaction, aucune activité 10 min | Clôture à 10:05, cinq minutes comptées. |
| C11 | Interaction à 10:04:59 | Pas de clôture à 10:05 sur l'ancien seuil. |
| C12 | Dernière interaction 10:00, verrouillage 10:02 | Clôture 10:02, pas de temps supplémentaire. |
| C13 | Pause manuelle puis relance | Aucun suivi avant reprise explicite et conditions d'activité. |
| C14 | Veille puis réveil après 1 h | Lacune de veille exclue. |
| C15 | Crash à 12:00:25, checkpoint fiable 12:00 | Clôture 12:00, pas d'invention de 25 s. |
| C16 | Rejouer récupération crash | Pas de duplication de session ou durée. |
| C17 | Horloge recule pendant activité | Durée non négative ; anomalie et réconciliation explicites. |
| C18 | Deux instances | Une seule collecte locale. |
| C19 | Auto 09–12, manuel 11–14 | Conflit 1 h, union 5 h ; pas d'enregistrement silencieux de 6 h. |
| C20 | Fusion 09–10 et 11–12 | Une session logique, 2 h comptées ; lacune 10–11 exclue. |
| C21 | Division d'une session 2 h en deux | Total 2 h ; 2 identités actives dans l'historique après correction tracée. |
| C22 | Session supprimée/restaurée | Exclue puis réintégrée si pas de conflit ; audit conservé. |
| C23 | 82h30 sur 7 jours observés actifs | Moyennes 11h47min environ (arrondi UI). |
| C24 | 20 h sur 5 jours observés, 4 actifs | Moyennes 4 h et 5 h ; taux actif 80 %. |
| C25 | Jour observé sans session vs non observé | 0 h vs N/A ; future distincte. |
| C26 | 3 jours dont un inconnu, 8 h et 0 h observés | Moyenne 4 h sur 2 jours, couverture partielle ; pas 2h40. |
| C27 | Aucune session sur période observée | Temps 0 ; N=0 ; moyenne de session N/A. |
| C28 | Durées session 15, 30, 120, 240 min | Médiane 75 min ; chaque frontière dans classe supérieure ; total 405 min. |
| C29 | Une session traverse 2 jours et 2 projets | N=1 global, compte 1 par vue intersectée ; sommes N non additives. |
| C30 | Semaine en cours jeudi 18h, 42 h vs 37 h équivalentes | +5 h, +13,5 % environ, pas comparaison à semaine complète. |
| C31 | Référence 0 connue, courant 5 h | +5 h ; variation relative N/A. |
| C32 | Comparaison à mois précédent plus court | Fenêtres communes explicites, pas de comparaison implicite à avancement différent. |
| C33 | Moyenne 7 j avec un jour inconnu | Pas de zéro inventé ; n/7 et résultat partiel. |
| C34 | Heatmap année bissextile | Toutes les 366 dates exactement une fois ; cases hors année non comptées. |
| C35 | Filtre 30 jours → 90 jours | KPI permanents inchangés ; zone analytique actualisée. |
| C36 | Objectif 6 h, enregistré 7h30 | 125 %, barre pleine, aucun bonus. |
| C37 | Jour de repos avec 2 h enregistrées | Pas d'objectif journalier ; 2 h incluses semaine/mois. |
| C38 | Objectif modifié pour période suivante | Ancienne cible conservée pour l'historique. |
| C39 | Seuil notification atteint, crash/reprise | Pas de notification répétée. |
| C40 | Temps attribué A 3h, B 2h, inconnu 1h | Total 6 h, attribution 83,33 %, non attribué 1h. |
| C41 | Parent 1 h direct, enfant 2 h | Parent agrégé 3 h ; total racine 3 h, pas 5 h. |
| C42 | Segment 1 h avec deux tags | Chaque filtre trouve 1 h ; total reste 1 h. |
| C43 | Changement projet à 11:00, session 10–12 | Deux segments 1 h chacun, une session 2 h. |
| C44 | Règle générale VS Code et spécifique titre Chronox | Spécifique prioritaire, trace de règle. |
| C45 | Deux règles de même priorité contradictoires | Non attribué + conflit ; pas de choix arbitraire. |
| C46 | Manuel forcé + règle contradictoire | Attribution manuelle prioritaire. |
| C47 | Manuel forcé + application exclue | Aucun signal interdit collecté, attribution manuelle autorisée sans collecte. |
| C48 | Correction avec mémorisation refusée | Correction tracée ; aucune nouvelle règle. |
| C49 | Nouvelle règle et ancien historique | Aucun changement rétroactif sans prévisualisation/confirmation. |
| C50 | Projet archivé | Historique intact, règles invalidées et non appliquées. |
| C51 | Déplacement projet sous son descendant | Opération refusée, arbre valide. |
| C52 | Deux espaces de travail actifs | Aucun double comptage local ; segmentation unique. |
| C53 | Correction faisant passer 501 h à 499 h | Jalon 500 h réévalué, retrait tracé ; restauration possible. |
| C54 | Trophée nécessitant rapport V2 sur données V1 | Pas d'acquisition supposée. |
| C55 | Jour de repos intercalé | Progression cumulée des jours actifs conservée. |
| C56 | Export après correction | Même snapshot/filtre/durées que l'UI ; origine et unité explicites. |
| C57 | Migration des sessions historiques | Totaux et identités préservés ou écarts explicitement documentés ; rollback testé. |
| C58 | Modification de données pendant calcul | Vue cohérente sur un snapshot, recalcul lors de l'invalidation. |

## 12. Réserves, décisions ouvertes et étapes suivantes

| ID | Point | Traitement |
|---|---|---|
| Q01 | Code source, stockage, seuil actuel et données historiques non audités | Phase 07 ; inventaire, migration, compatibilité, non-régression. |
| Q02 | Disponibilité de la couverture, présence et signaux Windows | Phase 07 ; pas de reconstruction fictive ; preuve de faisabilité, confidentialité. |
| Q03 | Sémantique précise des jours partiels et comparaison DST/mois courts | Précisions §3/5 à ratifier ; tests avant V1.1. |
| Q04 | Fusion non contiguë, provenance, résolution de changement d'horloge | Contrat logique §4 ; représentation physique et tests phase 07. |
| Q05 | Règles automatiques : syntaxe, spécificité, durée du mode manuel, politique privée/rétention | Précisions §8 à ratifier ; UX phase 03 et audit phase 07 avant V1.2. |
| Q06 | Catalogue exact de trophées, seuils, prestige et qualification jour actif | Catalogue dédié avant V1.3 ; assets phase 05. |
| Q07 | Plages/seuils de configuration, notifications, heatmap et classes graphiques | Propositions §4/6/7 à ratifier et compléter dans Design System. |
| Q08 | Schéma d'export et journal, suppression physique, versionnement fuseau/objectifs | Contrats à préciser avant leur implémentation ; phase 07. |
| Q09 | Performances, DPI, métriques d'acceptation et dépendances | Phases 03/06/07/09 ; aucun benchmark effectué. |

Clôturer 02 après ratification de ce document, des précisions de consolidation et des mises à jour UX/roadmap/vision. La phase 03 définit les compositions des sept destinations, états, variantes de taille et mini-dashboard, en conservant l'identité E+F. Les choix ouverts n'autorisent ni l'élargissement de la V1 ni l'implémentation anticipée des V2–V5. Les tests §11 sont des spécifications, non des résultats de validation du code.
