# Décision 001 — Stack : Tauri 2 + Rust + React/TypeScript

État : proposition du 15 décembre 2026, **à confirmer après un prototype
technique de 2 à 3 jours** (§6). Ce document suit la
[stratégie](../product/STRATEGY.md).

## 1. Besoins qui décident

| Besoin | Pourquoi | Poids |
|---|---|---|
| Agent de capture **léger et toujours actif** | Il tourne toute la journée ; un outil gourmand est désinstallé | Critique |
| **Itérer vite sur l'UX** | Timeline, attribution et daily report vont beaucoup changer | Critique |
| **Windows puis macOS** | Une bonne partie des devs et freelances est sur Mac | Élevé |
| Capture locale par OS | Fenêtre active, titre, inactivité, verrouillage, veille | Critique |
| Local-first, SQLite | Promesse de confidentialité | Critique |
| Installeur, mises à jour auto, signature, démarrage avec l'OS, icône dans la barre | Indispensable pour vendre | Élevé |
| Une **web app** plus tard (vue équipe) | Offre Team | Moyen, plus tard |
| Développement par une seule personne aidée par l'IA | Écosystème connu, outils mûrs | Élevé |

## 2. Ce qui existe

| Partie | Lignes | Devenir |
|---|---|---|
| `src/windows` (widget, dashboard, Win32/Direct2D) | ~6 200 | **Abandonné** : c'est l'interface qu'on refait |
| `src/core` (temps, calendrier, activité) | ~730 | Logique à **porter** ; les règles et tests servent de spécification |
| `src/storage` (SQLite V3) | ~910 | Schéma à **reprendre** et faire évoluer (projets, segments) |
| `src/tests` | ~3 400 | Les cas de test deviennent la spécification du nouveau cœur |
| Prototype React (Design Studio) | Petit | Tokens et compositions réutilisables ; le code est à reconstruire |

Conclusion : le code réellement conservable est petit (~1 600 lignes de
logique). **Le coût d'un changement de langage est faible** ; la valeur réelle
de l'existant est dans les règles, les cas limites et les tests documentés.

## 3. Options comparées

Notes de 1 (mauvais) à 5 (excellent).

| Option | Légèreté | Vitesse UX | macOS | Réutilise React | Distribution | Risque | Verdict |
|---|---|---|---|---|---|---|---|
| **A. Tout natif C++/Win32 (actuel)** | 5 | 1 | 1 | 1 | 2 | Faible | ❌ L'UX coûte trop cher à faire évoluer, pas de Mac |
| **B. Agent C++ + interface WebView2 (React)** | 4 | 4 | 2 | 5 | 2 | Moyen | ⚠️ Possible, mais tout le « plumbing » (pont JS, installeur, mises à jour, Mac) est à faire soi-même |
| **C. Tauri 2 : cœur Rust + interface React/TypeScript** | 4 | 5 | 4 | 5 | 5 | Moyen (apprendre Rust) | ✅ **Recommandée** |
| **D. Electron (Node + React)** | 2 | 5 | 5 | 5 | 5 | Faible | ❌ 150–400 Mo en permanence pour un tracker : contraire à la promesse |
| **E. .NET (WinUI 3 / Avalonia)** | 3 | 3 | 3 (Avalonia) | 1 | 4 | Faible | ⚠️ Correct, mais pas de React, et la web app équipe serait un second monde |
| **F. Flutter desktop** | 3 | 4 | 4 | 1 | 3 | Moyen | ❌ Capture système moins naturelle, pas de réutilisation web |

## 4. Recommandation : Tauri 2 + Rust + React/TypeScript

### Architecture

```mermaid
flowchart LR
  subgraph PC[Poste utilisateur]
    CAP[Capture par OS<br/>Windows puis macOS] --> CORE[Cœur Rust<br/>sessions, segments, règles]
    GIT[Dépôts Git locaux] --> CORE
    CORE --> DB[(SQLite local)]
    CORE <--> UI[Interface React/TS<br/>fenêtre Tauri]
  end
  CORE -. Team, plus tard .-> API[API cloud]
  API --> PG[(PostgreSQL UE)]
  WEB[Web app équipe<br/>React/TS] --> API
  CAL[Calendriers Outlook/Google] -.-> CORE
```

### Pourquoi

1. **Légèreté réelle** : la capture tourne dans le processus Rust (quelques Mo).
   Quand la fenêtre est fermée, la vue web peut être **détruite** : seule l'icône
   de la barre et le cœur Rust restent actifs. La vue web (WebView2) ne coûte
   de la mémoire que lorsque l'utilisateur regarde le dashboard.
2. **UX rapide** : React/TypeScript, rechargement à chaud, bibliothèques de
   graphiques. Le prototype et ses tokens sont réutilisés.
3. **Une seule base de code Windows + macOS** : seule la couche de capture
   diffère par OS (environ quelques centaines de lignes chacune).
4. **Distribution incluse** : installeurs MSI/NSIS et DMG, mises à jour signées,
   démarrage automatique, instance unique, icône de barre (plugins officiels).
5. **Même langage d'interface pour la web app équipe** : les composants React
   (timeline, rapports) sont partagés.
6. **Rust est adapté au cœur** : fiable, rapide, sans plantage mémoire ; les
   erreurs sont attrapées à la compilation, ce qui aide quand on code avec une IA.

### Risques et parades

| Risque | Parade |
|---|---|
| Apprendre Rust | Le cœur est petit et bien spécifié ; l'IA écrit bien du Rust ; on garde les tests C++ comme référence |
| Réécrire un cœur éprouvé (bugs réintroduits) | Porter **les cas de test d'abord**, puis le code ; comparer les résultats sur une même base SQLite |
| Mémoire de WebView2 plus élevée qu'annoncé | Mesurée pendant le prototype (§6) ; fenêtre détruite à la fermeture |
| Capture du titre de fenêtre sur macOS (autorisations) | Plus tard ; la permission « Enregistrement de l'écran/Accessibilité » sera expliquée à l'utilisateur |

### Plan B

Si le prototype échoue (mémoire, capture, ou Rust trop pénible) : **option B**,
agent C++ existant + interface WebView2 en React, Windows seulement.

## 5. Choix détaillés

| Domaine | Choix proposé |
|---|---|
| Interface | React + TypeScript + Vite ; CSS avec tokens (repris du Design Studio) ; graphiques : Recharts ou visx |
| Cœur | Rust ; `rusqlite` (SQLite embarqué) ; `windows` (crate officielle Microsoft) pour les API Win32 |
| Capture Windows | Fenêtre au premier plan + titre + exécutable ; dernière entrée (inactivité) ; verrouillage/veille ; échantillonnage dans le cœur, **indépendant de la fenêtre** (corrige le bug actuel par construction) |
| Git | Lecture locale des commits des dépôts choisis par l'utilisateur (`git2` ou appel `git`) |
| IA (daily report) | Facultative : modèle local ou fournisseur choisi par l'utilisateur, désactivée par défaut |
| Tests | Rust (`cargo test`) pour le cœur ; Vitest + Playwright pour l'interface |
| Distribution | Plugins officiels Tauri : updater, autostart, single-instance ; signature de code Windows (certificat OV/EV ou Azure Trusted Signing) |
| Paiement / licences | Paddle ou Lemon Squeezy (merchant of record) |
| Cloud (Team, étape 11) | API en TypeScript (Node, Hono ou NestJS) ou service géré (Supabase) ; PostgreSQL hébergé en UE ; ne synchroniser que le **validé** |

## 6. Prototype de validation (2 à 3 jours)

À faire avant de confirmer :

1. Application Tauri vide avec icône dans la barre et fenêtre React.
2. Capture Windows en Rust : application, titre, inactivité, toutes les
   secondes, **fenêtre fermée**.
3. Écriture dans SQLite et affichage d'une timeline brute de la journée.
4. Mesures :
   - mémoire (working set privé) fenêtre fermée pendant 10 minutes ;
   - mémoire fenêtre ouverte ;
   - CPU moyen ;
   - taille de l'installeur.

**Critères de succès** :
- fenêtre fermée : < 30 Mo et < 1 % de CPU ;
- fenêtre ouverte : < 150 Mo ;
- aucun trou dans la capture sur 1 heure avec verrouillage et veille.

## 7. Ancien projet

Fait le 15 décembre 2026 :

- Code C++ figé à l'étiquette Git `v0-cpp-final`, puis **retiré du dépôt**
  (avec son workflow de build automatique). Ancien cadrage V1 : étiquette
  `cadrage-v1-archive`.
- Chronox v0 **désinstallé du poste** : processus arrêté, application,
  raccourci du menu Démarrer, préférences du registre et données locales
  supprimés ; aucun démarrage automatique ne subsistait.
- Base personnelle sauvegardée (empreinte SHA-256 vérifiée) dans
  `WorkShop\Chronox-archives-privees\v0-database\`, avec le script de retrait
  `remove-chronox-v0.ps1`.
- Règles de mesure : [MEASUREMENT_RULES.md](../spec/MEASUREMENT_RULES.md) ;
  import de l'historique : [V0_IMPORT.md](../spec/V0_IMPORT.md).
- Le nouveau projet vivra dans `app/`. Le plan B (§4) repartirait du code de
  l'étiquette `v0-cpp-final`.
