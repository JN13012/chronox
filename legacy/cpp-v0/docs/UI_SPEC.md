# Chronox — référence de l’interface actuelle

Référence au code `e458471`, examinée le 13 novembre 2026. Les règles de mesure
appartiennent à [SPEC](SPEC.md), [TEMPORAL_ENGINE](TEMPORAL_ENGINE.md) et
[ACTIVITY_ENGINE](ACTIVITY_ENGINE.md). Cette référence distingue l’interface
implémentée, le prototype [Titanium E2.2](E2_2_TITANIUM_PROTOTYPE.md) en revue
et les propositions futures de la [roadmap](ROADMAP.md).

## Architecture et fenêtres

Win32, WIC, Direct2D et DirectWrite constituent l’architecture actuelle.
Le widget compose des PNG statiques avec du texte natif ; le dashboard utilise
des panneaux et graphiques Direct2D/DirectWrite et des contrôles Win32.
Aucun rendu 3D permanent ni framework web n’est utilisé. Thème, typographie,
rectangles et sélection de texte disposent de modules partagés dans `src/windows`.

Widget, dashboard et suivi partagent le même processus. Le dashboard est créé
à la demande puis réutilisé. Fermer sa fenêtre la masque ; Quitter Chronox
arrête le suivi et clôt les contributions. Le rafraîchissement des données et
sa limite avec vues masquées sont décrits une seule fois dans
[SPEC — cadence](SPEC.md#cadence-et-limite-dintégration).

## Widget et zone de notification

- Canevas widget de 250 × 250 DIP, silhouette visible proche de 220 px à 100 % ;
  languette rétractée de 34 × 76 DIP. Position initiale en bas à droite de la
  zone de travail du moniteur principal ; déplacement par glisser-déposer.
- Trois vues : aujourd’hui, semaine et mois. Cumuls de session, durée continue
  et état du suivi ; aucune durée clavier/souris dans `WidgetSnapshot`.
- Flèches et indicateurs de page, page sélectionnée mémorisée dans HKCU.
  Clic sur le compteur différé selon le délai système de double-clic ;
  clic/double-clic du compteur donnent accès au dashboard. La languette replie
  ou déploie le widget.
- Clic gauche ou activation clavier de l’icône de notification : ouverture ou
  réactivation immédiate du dashboard, sans basculer la visibilité du widget.
  Les notifications multiples d’un double-clic sont absorbées.
- Menu contextuel : dashboard, afficher/masquer le widget, premier plan,
  démarrage Windows et Quitter Chronox. Le premier plan est temporaire ;
  ni position ni repli ne sont persistés. L’icône est réenregistrée après
  redémarrage de l’Explorateur.

Le mode agrandi à 350 px, les anneaux horaires et les objectifs dessinés dans
les concepts ne sont pas implémentés. Le widget n’expose pas encore tous les
états d’activité V3 ; son état de suivi ne prouve pas une interaction humaine.

## Dashboard de production

Fenêtre native redimensionnable, client initial de 1050 × 700 DIP, minimum
demandé de 640 × 420 DIP ajusté à l’écran. Navigation : Vue générale, Historique,
Paramètres. Le rail latéral s’adapte progressivement à la largeur ; en compact,
il emploie les libellés abrégés Vue/Histo./Param. Le contenu peut défiler.
Le cadre DWM est thémé lorsque le système le permet, avec repli natif.

| Page | Comportement actuel |
|---|---|
| Vue générale | Panneau Aujourd’hui avec durée exacte et frise ; histogramme hebdomadaire de session ; trois cartes semaine/mois/année ; sessions de la semaine avec défilement propre. État d’activité dans l’en-tête. |
| Historique | Jour/semaine/mois/année, précédent/suivant, calendrier et retour à aujourd’hui ; filtre Du/Au inclusif en dates locales ; résumés session/activité, graphiques et pages de 50 contributions. |
| Paramètres | Activation de la détection clavier/souris et seuil 1/5/10/15/30 minutes via contrôles Win32, avec explications et parcours clavier. Ce n’est pas une page absente ou un simple placeholder. |

Les cartes de Vue générale affichent les sessions ; leurs détails indiquent les
jours avec session et la moyenne mensuelle. Le libellé actuel « jours travaillés »
signifie jours locaux avec session positive, comme expliqué par F1 ; il ne
certifie pas le travail déclaré. L’activité détaillée reste consultable dans
Historique. Les quatre cartes répétant systématiquement session et activité
décrivent d’anciennes itérations, conservées dans les archives.

Les frises utilisent les segments civils réellement enregistrés ; les barres
hebdomadaires représentent la session, avec sept durées consultables. Aucune
série d’activité n’est synthétisée à partir d’un total. Les formats usuels de
Vue générale sont cumulatifs `h:mm:ss` ; les secondes et heures au-delà de 24 h
sont conservées. Les valeurs sont mesurées avec DirectWrite pour adapter leur
présentation. Une petite fenêtre utilise le défilement plutôt qu’une réduction
arbitraire des grands chiffres.

Le filtre historique va du minuit local de début au minuit suivant la date de
fin. Les contributions sont découpées à ces bornes. La navigation standard sort
du filtre ; Réinitialiser revient à la période courante. Les pages de sessions
sont recalculées sur les données courantes : une nouvelle contribution peut
modifier leur contenu pendant la consultation.

## Commandes de lecture et clavier

| Commande | Action |
|---|---|
| Tab/Maj+Tab, flèches, Entrée/Espace | Navigation et contrôles ; dans Paramètres, sortie possible vers la navigation, y compris délai désactivé. |
| F1 | Définitions des indicateurs et limites. |
| F2 en Vue générale | Sept durées hebdomadaires exactes. |
| F4 | Ouvrir Historique. |
| F6 en Vue générale | Focus du défilement de la liste de sessions. |
| Maj+F6 | Focus de la scrollbar de page lorsqu’elle est visible. |
| Molette, PageUp/PageDown, Home/End | Défilement selon la zone/focus ; Home dans Historique conserve son rôle de retour à la date courante. |
| Ctrl+PageUp/PageDown dans Historique | Changer la page de sessions. |
| Clic/glissement sur texte de lecture | Sélection DirectWrite, maintenue pendant le défilement. |
| Ctrl+A, Ctrl+C/Ctrl+Inser, Échap | Sélectionner les textes dessinés, copier en Unicode sur demande, effacer la sélection. Les contrôles Win32 gardent leur propre sélection. |
| F3 / menu contextuel | Copier les contributions chargées, une ligne ou sa durée selon la commande ; 50 maximum par page Historique. |

La sélection est invalidée au changement de page, au redimensionnement ou si
son texte change. Les commandes navigables gardent leur action au clic.
Sélection de texte et support clavier ne valent pas certification lecteur d’écran.

## Ressources et direction artistique

| Ressource | Usage et statut |
|---|---|
| [chronox-widget-reference.png](../assets/references/chronox-widget-reference.png) et autres concepts de `assets/references/` | Références artistiques ; horaires, objectifs, pourcentages et anneaux dessinés ne sont pas des fonctions promises. |
| [chronox-shell.png](../assets/ui/chronox-shell.png) | Coque PNG RGBA 1254 × 1254, décodée et mise en cache à l’échelle utile. SHA-256 `D644CF982EE0DC820F840C4FAD03CE2AC5899A69C3C0B964E38235044771C58D`. |
| [chronox-dial-background.png](../assets/ui/chronox-dial-background.png) | Fond Chronos PNG RGBA 1254 × 1254, centré à 80 % sous la coque. SHA-256 `7A73E864785C59ADBE419830DA783407935A760CF819AB95FD3307A552A66A5C`. |
| `assets/icons/chronox.ico` | Icône native officielle du dépôt ; provenance et droits à clarifier comme pour les autres ressources. |

Ces ressources artistiques restent à qualifier pour une distribution commerciale :
provenance/droits, alpha et halos sur plusieurs fonds, taille, DPI et lisibilité.
Aucune retouche artistique n’est réalisée par cette consolidation. Deux copies
de référence ont seulement reçu des masques de confidentialité : l’ancienne
[screenshot.png](../assets/references/screenshot.png) et la
[référence dashboard française](../assets/references/chronox-dashboard-reference-fr.png).
Elles ne sont pas des captures de validation de l’interface actuelle.

Titanium est compilé uniquement dans `chronox_dashboard_titanium_review`, sur
Vue générale ; le binaire normal et les autres pages n’adoptent pas ce prototype.
La [comparaison E2.2](e22/comparison.html) utilise des fixtures identiques.
L’approbation artistique finale reste ouverte ; ne pas généraliser son thème.

## Revue reproductible et limites

Depuis la racine du dépôt, sur un banc isolé sans moteur, base ou préférences
réels, après compilation de sa cible :

```powershell
cmake --build build --config Release --target chronox_dashboard_review chronox_dashboard_titanium_review
.\scripts\review-dashboard.ps1 -Page Overview -Width 1050 -Height 700 -State reference
.\scripts\review-dashboard.ps1 -Page History -Width 720 -Height 520 -State uncertain
.\scripts\review-titanium.ps1 -Width 720 -Height 520
```

Fermer uniquement la fixture avant de reconstruire. Répéter les trois pages à
1050 × 700 et 720 × 520, aux seuils de disposition et avec valeurs longues ;
exercer `missing`, `zero`, `uncertain`, `disabled`, sélection/copie, filtrage,
navigation et défilement. Les dimensions sont clientes en DIP, hors cadre.
Les captures de preuves publiques doivent utiliser des fixtures, jamais le
profil personnel. Les [rapports historiques](archive/) conservent les résultats
obtenus aux étapes concernées, sans constituer une nouvelle certification.

À qualifier séparément : DPI physiques 150/200 %, multi-écrans, contraste élevé,
lecteur d’écran complet, gestes réels non exercés et endurance. Une capture à
96 DPI, un contraste calculé ou un test de 100 cycles ne remplace pas ces essais.
Les protocoles de ressources sont dans [PERFORMANCE](PERFORMANCE.md).
