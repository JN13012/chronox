# Chronox — Roadmap

État : 15 décembre 2026. Ordre des étapes et critères de sortie, sans dates.
Pourquoi cet ordre : voir la [stratégie](STRATEGY.md). Choix techniques : voir
la [décision 001](../decisions/001-stack-tauri-rust.md).

| # | Étape | Contenu | Critère de sortie | État |
|---|---|---|---|---|
| 0 | **Valider le marché** (en parallèle de 1 à 4) | Analyse des avis concurrents, volumes de recherche, landing page + petite campagne, questionnaire asynchrone ; vérification du nom | Seuils de la [stratégie §8](STRATEGY.md#8-hypothèse-et-vérification-sans-entretiens) atteints | Analyse préliminaire faite |
| 1 | **Prototype technique** (2–3 jours) | Tauri + icône de barre + capture Rust (application, titre, inactivité) + SQLite + timeline brute | Fenêtre fermée < 30 Mo et < 1 % CPU ; ouverte < 150 Mo ; 1 h sans trou | En cours (`app/`). Mesuré le 15/12 : fermée 4,6 Mo et 0,001 % CPU ; ouverte 115 Mo en moyenne, 138 Mo au maximum ; installeur 2,2 Mo ; 29 min sans trou. Reste : 1 h avec verrouillage et veille |
| 2 | **Cœur de capture** | Portage des [règles de mesure](../spec/MEASUREMENT_RULES.md) et de leurs tests ; arrêt immédiat (verrouillage, écran éteint, veille moderne) ; inactivité retirée depuis la dernière entrée ; présence micro/caméra ; capture du contexte ; exclusions et mode privé ; import de la base v0 | Une journée complète capturée sans trou ; tests v0 portés et verts | En cours : arrêt immédiat (écran éteint, veille), inactivité depuis la dernière entrée, présence micro/caméra, démarrage avec Windows (option, désactivée par défaut), exclusions d'applications et mode privé faits. Reste : époques d'horloge, quarantaine de l'entrée, tests v0, contexte Git, exclusion de titres, import v0 |
| 3 | **Timeline de la journée** (écran central) | Blocs regroupés → attribution projet/client en masse ; règles (« VS Code + dossier X → Projet X ») ; saisie manuelle ; bloc « Absence », notification au retour, classement en un clic (pause, réunion, appel, lecture, projet) | Attribuer une journée en moins de 2 minutes | — |
| 4 | **Daily report automatique** | Brouillon du soir : timeline + commits Git + réunions (agenda Outlook/Google) ; édition, validation, copie vers Slack/Teams/e-mail | Écrire son daily report en moins de 2 minutes | — |
| 5 | **Clients, taux et exports** | Facturable / non facturable, taux horaire, arrondis ; relevé PDF, CSV/Excel, CRA mensuel ; [roadmaps de projet](../spec/PROJECT_ROADMAPS.md) (étapes, dates prévues, échéance, prévu / réel) | Un freelance facture un vrai client avec | — |
| 6 | **Identité visuelle et finition UX** | Design system, thème, accessibilité, onboarding | Tests utilisateurs positifs | — |
| 7 | **Distribution et bêta privée** | Installeur signé, mises à jour auto, licences, 20–50 bêta-testeurs dont une équipe pilote | Rétention à 4 semaines > 40 % | — |
| 8 | **Lancement Solo payant** | Paddle/Lemon Squeezy, site, contenu SEO | Premiers clients payants | — |
| 9 | **Team** | Cloud facultatif (UE), rapports et feuilles validés partagés, vue manager du validé, intégrations Jira/Linear/GitHub/Slack/Teams, indicateurs d'équipe | Première équipe payante | — |
| 10 | **Extensions** | macOS, autres métiers, exports vers facturation et paie, IA facultative, langues | Selon la demande | — |
| 11 | **Plus tard** | Entreprises moyennes puis grands comptes (SSO, ISO 27001/SOC 2), objectifs et trophées | — | — |

L'interface est construite en React dès l'étape 1 : les écrans évoluent à
chaque étape, l'étape 6 finalise l'identité visuelle.

## Règles

- Une étape n'est terminée que lorsque son critère de sortie est vérifié.
- Les données de l'utilisateur ne sont jamais perdues : migrations testées sur
  copie, import de l'historique v0.
- Pas de fonction affichée sans données réelles (pas de statistiques simulées).
- Tenir ce tableau à jour (colonne « État ») plutôt que d'ajouter des documents.
