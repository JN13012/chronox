# Chronox — Roadmap

État : 15 décembre 2026. Ordre des étapes et critères de sortie, sans dates.
Pourquoi cet ordre : voir la [stratégie](STRATEGY.md) et la
[décision 003](../decisions/003-boucle-du-soir-d-abord.md). Choix techniques :
voir la [décision 001](../decisions/001-stack-tauri-rust.md).

| # | Étape | Contenu | Critère de sortie | État |
|---|---|---|---|---|
| 0 | **Valider le marché** (en parallèle de 1 à 5) | Analyse des avis concurrents, volumes de recherche, landing page + petite campagne, questionnaire asynchrone ; vérification du nom | Seuils de la [stratégie §8](STRATEGY.md#8-hypothèse-et-vérification-sans-entretiens) atteints | Analyse préliminaire faite |
| 1 | **Prototype technique** (2–3 jours) | Tauri + icône de barre + capture Rust (application, titre, inactivité) + SQLite + timeline brute | Fenêtre fermée < 30 Mo et < 1 % CPU ; ouverte < 150 Mo ; 1 h sans trou | En cours (`app/`). Mesuré le 15/12 : fermée 4,6 Mo et 0,001 % CPU ; ouverte 115 Mo en moyenne, 138 Mo au maximum ; installeur 2,2 Mo ; 29 min sans trou. Reste : 1 h avec verrouillage et veille |
| 2 | **Capture essentielle** | Arrêt immédiat (verrouillage, écran éteint, veille moderne) ; inactivité retirée depuis la dernière entrée ; présence micro/caméra ; démarrage avec Windows ; exclusions et mode privé | Une journée complète capturée sans trou | Code fait. Reste : une journée complète vérifiée |
| 3 | **Boucle du soir** (écran central, [décision 003](../decisions/003-boucle-du-soir-d-abord.md)) | Projets déclarés une fois (nom, dossiers, sites ou dépôts) ; blocs regroupés → attribution en un clic ou en masse ; règles apprises des choix ; bloc « Absence » classé en un clic (pause, réunion, appel, lecture, projet) ; saisie manuelle ; feuille de temps du jour ; part non attribuée mesurée par source | Attribuer une vraie journée en moins de 2 minutes | Codée, en essai réel ([spec](../spec/EVENING_REVIEW.md)) |
| 4 | **Capture enrichie** (selon la part non attribuée) | Par ordre probable : domaine du navigateur (jamais l'URL) ; agenda Outlook/Google/Teams ; appartenance à un dossier de projet déclaré et branche Git ; exclusion de titres | La majorité des blocs proposés avec le bon projet | En cours ([spec](../spec/ENRICHED_CAPTURE.md)) : dossiers et sites déclarés, activité des dossiers, exclusion de titres, domaine du navigateur faits ; titres supprimés 30 jours après validation. Reste : agenda, si la mesure le justifie |
| 5 | **Daily report automatique** | Brouillon du soir : feuille de temps validée + commits Git + réunions ; édition, validation, copie vers Slack/Teams/e-mail | Écrire son daily report en moins de 2 minutes | Premier brouillon codé, en essai : feuille validée, tes commits (dépôts des dossiers déclarés, ton `user.email`), appels ; édition, enregistrement, copie. Format à ajuster sur retour |
| 6 | **Fiabilité et historique** | Portage des [règles de mesure](../spec/MEASUREMENT_RULES.md) restantes (époques d'horloge, quarantaine de l'entrée) et des tests v0 ; import de la base v0 | Tests v0 portés et verts ; historique v0 importé sur copie, totaux identiques | Règles et tests v0 du moteur portés (époques, quarantaine, lectures lentes, séquence longue). Import v0 vérifié sur copie (43 jours identiques à la µs) puis fait dans la vraie base le 17/12 (703 segments, schéma 10, intégrité OK). Reste : nettoyage des restes v0 |
| 7 | **Clients, taux et exports** | Facturable / non facturable, taux horaire, arrondis ; relevé PDF, CSV/Excel, CRA mensuel ; [roadmaps de projet](../spec/PROJECT_ROADMAPS.md) (étapes, dates prévues, échéance, prévu / réel) | Un freelance facture un vrai client avec | — |
| 8 | **Identité visuelle et finition UX** | Design system, thème, accessibilité, onboarding | Tests utilisateurs positifs | Commencée le 17/12 ([décision 004](../decisions/004-direction-visuelle.md)) : thème sombre, menu latéral, classement plage par plage, Historique et Rythme sur vraies données. Reste : logo SVG, onboarding, réglages, tests utilisateurs |
| 9 | **Distribution et bêta privée** | Installeur signé, mises à jour auto, licences, 20–50 bêta-testeurs dont une équipe pilote | Rétention à 4 semaines > 40 % | — |
| 10 | **Lancement Solo payant** | Paddle/Lemon Squeezy, site, contenu SEO | Premiers clients payants | — |
| 11 | **Team** | Cloud facultatif (UE), rapports et feuilles validés partagés, vue manager du validé, intégrations Jira/Linear/GitHub/Slack/Teams, indicateurs d'équipe | Première équipe payante | — |
| 12 | **Extensions** | macOS, autres métiers, exports vers facturation et paie, IA facultative, langues | Selon la demande | — |
| 13 | **Plus tard** | Entreprises moyennes puis grands comptes (SSO, ISO 27001/SOC 2), objectifs et trophées | — | — |

L'interface est construite en React dès l'étape 1 : les écrans évoluent à
chaque étape, l'étape 8 finalise l'identité visuelle.

## Règles

- Une étape n'est terminée que lorsque son critère de sortie est vérifié.
- Les données de l'utilisateur ne sont jamais perdues : migrations testées sur
  copie, import de l'historique v0.
- Pas de fonction affichée sans données réelles (pas de statistiques simulées).
- Tenir ce tableau à jour (colonne « État ») plutôt que d'ajouter des documents.
