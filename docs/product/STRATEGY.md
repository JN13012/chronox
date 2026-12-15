# Chronox — Stratégie produit et commerciale

État : 15 décembre 2026. Remplace l'ancienne vision
([legacy/cpp-v0/docs/PRODUCT_VISION.md](../../legacy/cpp-v0/docs/PRODUCT_VISION.md))
et le cadrage ([legacy/cadrage-v1/](../../legacy/cadrage-v1/)).

## 1. Constat en une phrase

Le MVP mesure **combien de temps l'ordinateur est utilisé**, pas **sur quoi on
a travaillé**. Or c'est la seconde information qui a une valeur commerciale
(facturation, reporting). Tant que Chronox ne sait pas répondre à « sur quel
client/projet ai-je passé ces 3 h ? », il ne se vend pas.

## 2. Le marché

| Segment | Acteurs | Prix indicatif | Lecture pour Chronox |
|---|---|---|---|
| Timer manuel + projets + factures | Clockify, Toggl Track, Harvest | Gratuit (Clockify illimité) à ~9–17 €/utilisateur/mois | **Marché commoditisé.** Impossible de gagner sur « un timer avec des projets ». |
| Surveillance d'employés | Hubstaff, Time Doctor, DeskTime | ~5–20 €/utilisateur/mois | Captures d'écran, scores de productivité : risque RGPD/CNIL et image négative. **À éviter.** |
| Suivi automatique → feuille de temps | Timely, Memtime, Rize, Timing (macOS seulement) | ~9–22 €/utilisateur/mois | **Le bon segment.** Valeur : on ne lance plus de timer, on valide un brouillon. |
| Développeurs | WakaTime (plugins IDE) | Freemium | Niche réelle mais étroite ; bon canal d'acquisition. |

Points clés :

- Le marché du *time tracking* pèse quelques milliards de dollars avec une
  croissance de ~10–14 %/an (estimations divergentes selon les cabinets).
- **Timing est la référence du suivi automatique local… et n'existe que sur
  macOS.** Sur Windows, l'offre locale et respectueuse de la vie privée est
  faible (Memtime ~18 €/mois, interface datée). C'est une ouverture concrète.
- Le principal concurrent n'est pas Toggl : c'est **l'oubli et le tableur**.
  Les freelances reconstruisent leurs heures de mémoire en fin de semaine et
  perdent des heures facturables.
- Réglementaire, à vérifier avec un juriste :
  - **Belgique** : obligation d'enregistrement du temps de travail visée au
    1er janvier 2027 (pas encore votée) → besoin B2B à venir.
  - **France** : facturation électronique obligatoire (réception dès
    septembre 2026, émission PME/micro en septembre 2027) via plateformes
    agréées → **ne pas construire un module de facturation**, s'intégrer.

## 3. Positionnement recommandé

> **Chronox — votre daily report et votre feuille de temps se remplissent
> tout seuls.**
> Chronox enregistre en local ce sur quoi vous travaillez. Chaque soir, vous
> relisez un brouillon (rapport du jour + temps par projet) et vous le validez
> en 1 à 2 minutes. Rien n'est partagé sans votre accord.

**Un produit, de 1 à 100 personnes** (révisé le 15 décembre 2026) : le même
moteur sert le freelance (une équipe d'une personne) et l'équipe. Seules les
sorties diffèrent :

| Segment | Besoin principal | Sortie clé | Priorité |
|---|---|---|---|
| **Équipes de dev 10–100** (éditeurs, agences, ESN) | Daily report du soir pénible et vague ; CRA mensuel des consultants | Daily report pré-rempli (Git, tickets, réunions), feuille de temps validée | **Cible de lancement** (vécu du fondateur) |
| **Freelances** (dev, design, conseil) | Heures oubliées, relevé à reconstituer pour facturer | Relevé d'activité / export facturation | Offre solo, même produit |
| **Autres métiers du savoir sur PC** (agences marketing, architectes, comptables, avocats, consultants) | Temps facturable par client/dossier | Feuille de temps par client | Après traction ; intégrations calendrier et applications métier |
| Métiers de terrain (BTP, santé, commerce) | Pointage, présence | — | **Hors cible** : pas de travail sur PC, autre produit (mobile, badge) |

**Message** : une landing page par segment (peu coûteux), mais un seul message
principal au lancement : les équipes de dev, où les intégrations Git/Jira
rendent le daily report automatique le plus convaincant.

**Signal terrain** : dans une entreprise de dev de 40 personnes, le daily report
du soir était vécu comme une corvée et une perte de temps. Les outils de
standup asynchrone (Geekbot, Standuply, Steady ex-Status Hero) posent les
questions mais **ne remplissent rien** : le dev doit toujours se souvenir de sa
journée. Les outils automatiques (Timely) exigent un nettoyage avant usage et
sont jugés intrusifs par une partie des utilisateurs.

**Promesse mesurable** : « 10 minutes de reporting par jour → 1 minute. »
Sur 40 devs, c'est environ 100 heures récupérées par mois. Pour un freelance :
« récupérez les heures que vous oubliez de facturer ».

**Différenciateurs défendables** :

1. **Automatique** : capture application/fenêtre/fichier/dépôt Git, sans timer.
2. **Local-first et privé** : rien ne sort du PC sans validation. Argument fort
   en Europe face à Timely/Rize (cloud).
3. **Natif et léger** : le C++ actuel est un vrai atout pour l'agent de capture.
4. **Validation humaine** : brouillon → correction → validation → export. C'est
   déjà la philosophie de vos documents ; elle devient l'argument de confiance.

**Ce que Chronox n'est pas** : un outil de surveillance d'employés, un
logiciel de comptabilité, un gestionnaire de projets, une app de motivation.

### Offres (hypothèse à tester)

| Offre | Pour qui | Contenu | Prix test |
|---|---|---|---|
| Free | Usage perso, découverte | Capture auto, timeline 7 jours, 3 projets | 0 € |
| Solo | Freelance | Historique illimité, clients/taux, règles, exports PDF/CSV, daily reports | 8–12 €/mois |
| Team | Équipes 2–100 | Daily reports et feuilles de temps validés partagés, intégrations Git/Jira/Slack/Teams, budgets projet, indicateurs d'équipe, cloud facultatif | 8–15 €/utilisateur/mois |

## 4. Ce que je challenge dans la vision actuelle

| Point | Problème | Recommandation |
|---|---|---|
| « Mesurer le temps travaillé des employés » | Formulé ainsi, c'est de la surveillance : rejet des salariés, risque RGPD, et concurrence avec Hubstaff. | « Aider chacun à produire sa feuille de temps », le manager ne voit que le **validé**. |
| Roadmap V1 = trophées, records, 4 ambiances, planète | Personne ne paie pour ça ; c'est le segment « productivité perso » (RescueTime), où l'on paie peu. Projets en V1.2, rapports en V2, facturation en V3 : **l'ordre est inversé**. | Projets + capture contextuelle + export d'abord. Gamification en dernier, facultative. |
| 4 positionnements (Personal, Developer, Professional, Work Intelligence) | Trop large : aucun message clair. | Un seul ICP au lancement ; élargir après traction. |
| Capture actuelle = session + clavier/souris | Ne dit pas *sur quoi* on travaille. | Ajouter la capture locale application + titre de fenêtre (déjà prévue en V1.2 → à avancer en priorité 1), avec exclusions et mode privé. |
| Limite de cadence (README) | Les observations à 1 Hz ne sont pas garanties quand les vues sont masquées : c'est un **bug du cœur de produit**. | À corriger avant toute autre fonction. |
| Factures, devis, paiements (V3) | Réforme de la facturation électronique, numérotation, TVA : très lourd et hors cœur. | Relevé d'activité PDF + exports et intégrations (Pennylane, Indy, Abby, Freebe, QuickBooks…). |
| Process documentaire (phases 00–09, ratifications, archives de déploiement) | Beaucoup de rigueur pour **zéro utilisateur**. Le risque n° 1 n'est pas technique, c'est de construire sans validation. | Validation sans entretiens (§8) et bêta avant de rédiger davantage de spécifications. |
| Daily reports | Ce n'est pas une fonction secondaire : c'est la douleur la plus concrète observée (vécu du fondateur). | **Sortie principale pour les équipes** : brouillon auto à partir des blocs attribués, des commits, des tickets et des réunions. |
| Classement de performance et licenciement | Voir §11 : risque légal élevé, mesure trompeuse, rejet des salariés. | Indicateurs d'équipe et de projet, vue individuelle réservée à la personne et à l'entretien avec son manager ; aucun score ni classement automatique. |

## 5. Ce qui a été oublié

- **Validation du marché** : analyse des avis, landing page + liste d'attente,
  vérification de la volonté de payer.
- **macOS** : une grande part des freelances tech est sur Mac. Pas tout de suite,
  mais l'architecture doit le permettre (le cœur C++ portable aide).
- **Calendrier** (Outlook/Google) : les réunions sont du temps facturable
  invisible pour la capture clavier/souris.
- **Saisie de temps hors ordinateur** (déplacement, téléphone) et oubli du timer.
- **Distribution** : installeur (MSIX/Inno), signature de code (sinon alerte
  SmartScreen), mises à jour automatiques, rapports de plantage.
- **Monétisation** : licences et paiement via un *merchant of record*
  (Paddle, Lemon Squeezy) qui gère la TVA européenne.
- **Juridique** : marque « Chronox » (recherche INPI/EUIPO ; nom probablement
  déjà utilisé), droits sur les visuels générés, CGU, politique de
  confidentialité, licence du code.
- **Onboarding** : la première journée doit déjà produire une timeline utile.
- **Télémétrie produit facultative** pour savoir ce qui est utilisé.

## 6. Stack

Décidée dans [001 — Tauri 2 + Rust + React](../decisions/001-stack-tauri-rust.md),
sous réserve du prototype de validation.

## 7. Ordre de priorité

Voir la [roadmap](ROADMAP.md).

## 8. Hypothèse et vérification sans entretiens

| Question | Réponse actuelle | Statut |
|---|---|---|
| Pour qui ? | Équipes de dev de 10 à 100 personnes au lancement ; freelances avec le même produit ; le fondateur lui-même (premier utilisateur) | Hypothèse, appuyée par un vécu direct |
| Quel problème ? | Équipes : le daily report du soir est une corvée vague et chronophage. Freelances : heures oubliées, relevé reconstitué de mémoire | Hypothèse ; premiers avis concurrents cohérents |
| Comment le vérifier ? | Méthodes ci-dessous, avec seuils de décision fixés **avant** de mesurer | À lancer |

**Méthodes, sans appeler personne :**

1. **Avis concurrents** (G2, Capterra, Trustpilot, Product Hunt, Reddit
   r/freelance, r/consulting, r/webdev) sur Toggl, Clockify, Timely, Memtime,
   Rize, Timing. Relever 100–200 plaintes et les classer. On cherche
   « oublie le timer », « Windows », « vie privée/cloud », « prix ».
2. **Volumes de recherche** (Google Trends, Keyword Planner, Ubersuggest) :
   « automatic time tracking windows », « timing app windows », « memtime
   alternative », « logiciel suivi temps freelance ».
3. **Landing page + petite campagne** (50–150 € Reddit/LinkedIn/Google Ads) :
   promesse, captures du prototype, bouton « Rejoindre la bêta » et une page
   de prix (« fake door »).
4. **Questionnaire asynchrone** (Tally, 5 questions) posté dans des
   communautés freelances/dev, et proposé après inscription.
5. **Construire en public** : un post par semaine (LinkedIn, Reddit,
   Indie Hackers) ; les commentaires sont des retours gratuits.
6. **Dogfooding** : utiliser Chronox soi-même tous les jours.

**Seuils de décision proposés :**

- La plainte « oubli du timer / reconstitution » figure dans le top 3 des
  plaintes relevées.
- Landing page : ≥ 10 % d'inscription parmi les visiteurs ciblés et ≥ 100
  inscrits ; ≥ 3 % de clics sur « Pro » dans la page de prix.
- Si ces seuils ne sont pas atteints : tester un autre message ou une autre
  cible (développeurs seuls, agences) avant de coder les modules Pro.

## 9. Usage personnel

Chronox mesure déjà le temps de session par jour, semaine, mois et année.
Avec la capture contextuelle et l'attribution, le temps passé sur les projets
personnels se sépare du temps professionnel (« Perso », « Client A »…).
L'usage personnel devient l'offre **Free** et la porte d'entrée du produit,
sans en être la cible payante principale.

## 10. Décisions

Prises le 15 décembre 2026 :

- Cible : de 1 à 100 personnes ; lancement sur les équipes de dev et le daily
  report ; freelances avec le même produit.
- Gamification et univers spatial repoussés après la bêta.
- Pas de surveillance cachée ni de classement automatique des employés.

- Stack : Tauri 2 + Rust + React/TypeScript, à confirmer par le prototype
  ([décision 001](../decisions/001-stack-tauri-rust.md)).
- Ancien projet C++ archivé dans `legacy/` (étiquette Git `v0-cpp-final`).

Encore ouverte : langues et marchés exacts du lancement (voir §12).

## 11. Performance : ce que Chronox peut faire, et ne doit pas faire

**Techniquement possible** via les intégrations Jira/Linear/GitHub/GitLab :
tickets terminés, délai de cycle, respect des échéances, estimation vs réel,
tickets rouverts (indice de qualité), charge et heures supplémentaires.

**Pourquoi ne pas en faire un classement ou un outil de licenciement :**

- **Mesure trompeuse** : les tickets n'ont pas la même taille ; un senior qui
  aide les autres ferme moins de tickets ; les chiffres se manipulent dès
  qu'ils deviennent des objectifs (loi de Goodhart).
- **Risque légal** :
  - **UE, AI Act** : l'évaluation des performances, la surveillance des
    travailleurs et les décisions de promotion ou de licenciement sont des
    usages **à haut risque** (annexe III). Obligations repoussées au
    2 décembre 2027 selon l'accord « Digital Omnibus », adoption formelle à
    vérifier.
  - **RGPD, art. 22** : pas de décision produisant des effets juridiques
    fondée uniquement sur un traitement automatisé.
  - **France** : information des salariés et consultation du CSE.
  - **États-Unis** : lois locales sur les outils de décision automatisée en
    emploi (ex. New York) et lois de certains États sur l'information des
    salariés surveillés.
- **Commercial** : un outil perçu comme un mouchard est refusé par les
  salariés et casse l'argument de confiance.

**Ce que Chronox propose à la place :**

| Fonction | Qui voit quoi |
|---|---|
| Indicateurs **d'équipe et de projet** : livraison, respect des délais, précision des estimations, budget consommé | Manager, sur les données validées |
| **Alertes de surcharge** : heures supplémentaires répétées, travail tard ou le week-end | La personne et son manager (prévention du burnout, argument RH vendeur) |
| **Bilan individuel factuel** : ce que la personne a livré sur la période, sans score | La personne ; partagé par elle pour l'entretien annuel ou la décision de prime |
| Heures validées pour la **paie et les heures sup** | Personne → manager → RH/paie (export) |

Les décisions (prime, recadrage, licenciement) restent **humaines**, prises
avec le contexte. Chronox fournit des faits vérifiables, jamais un verdict.

## 12. International

**Techniquement** : oui, partout. L'application est locale ; il suffit de gérer
langues, fuseaux horaires, formats de date et monnaies.

**Juridiquement** : la difficulté vient du cloud (Team) et du suivi des salariés,
pas de l'usage personnel.

| Zone | Points d'attention principaux |
|---|---|
| UE / EEE | RGPD, AI Act, droit du travail national (CSE, enregistrement du temps) |
| Royaume-Uni, Suisse | UK GDPR, nLPD : proches du RGPD |
| Amérique du Nord | Lois des États (CCPA Californie…), Loi 25 au Québec, information des salariés surveillés |
| Amérique du Sud | LGPD (Brésil), lois argentine et colombienne |
| Asie | PIPL (Chine, données localisées), DPDP (Inde), PDPA (Singapour, Thaïlande), APPI (Japon) |
| Moyen-Orient | PDPL (Arabie saoudite, Émirats) |
| Afrique | Lois nationales (Maroc, Sénégal, Nigeria, Kenya, Afrique du Sud POPIA…) |

**Approche recommandée** :

1. **Solo et usage perso** : vendable dans le monde entier dès le départ
   (données locales, *merchant of record* pour la TVA et les taxes).
2. **Team** : commencer par l'UE et l'Amérique du Nord, avec un hébergement UE ;
   l'employeur est responsable du traitement, Chronox sous-traitant (contrat
   de sous-traitance, DPA).
3. **Langues** : français et anglais au lancement ; espagnol et portugais
   ensuite (Amérique latine) ; arabe plus tard (écriture de droite à gauche).
4. **Zones à localisation obligatoire** (Chine notamment) : seulement avec un
   partenaire local, beaucoup plus tard.

Analyse juridique par marché avant de vendre Team dans un pays.
