# Audit des performances et protocole Windows

## Moteur temporel V2 — validation locale du 9 novembre 2026

Le banc natif isolé compare les sources d6db29d à V2, avec SQLite 3.54.1 et
bases temporaires. À 1 Hz, deux passages de 30 s par variante : CPU pondéré
0,154 % d'un cœur pour la référence, 0,103 % pour V2 sans diagnostic et
0,488 % avec diagnostic ; mémoire privée maximale du banc 1,059 / 1,055 /
1,004 Mio respectivement. Ces faibles différences par défaut sont sensibles
au bruit ; elles ne prouvent pas un gain CPU/RAM du produit. Le budget proposé
de +0,1 point CPU / +2 Mio est respecté dans ce banc uniquement.

Le coût p95 du noyau seul est 0,1 µs pour la référence et 0,3 µs pour V2.
Sur 100 000 lignes anciennes, les quatre rapports ont une médiane de 99,2–133,7 ms
contre 0,946–1,089 ms après choix explicite des index et parcours des jours actifs.
Le rendu, le démarrage et la migration utilisateur ne sont pas mesurés. Aucun
déploiement n'a été effectué ; matériel de veille/reprise NON TESTÉ.
Méthode, limites et preuves : [TEMPORAL_ENGINE_RESULTS.md](archive/TEMPORAL_ENGINE_RESULTS.md).

## Mesures antérieures

Les relevés P1/WSL et leur environnement sont conservés dans
[PERFORMANCE_BASELINE.md](archive/PERFORMANCE_BASELINE.md).

## Audit statique du comportement

- **Repos CPU :** la boucle de messages Windows attend dans `GetMessageW`; il
  n’y a pas de boucle de polling. Le moniteur de session garde son timer d’une
  minute. Le widget actualise ses valeurs à la seconde seulement s’il est
  visible, déployé et que le suivi compte ; le timer s’arrête lorsqu’il est
  rétracté ou en pause. Les courts échantillons Windows sont indiqués plus
  haut.
- **Écritures SQLite :** une transition ouvre ou ferme un intervalle dans une
  transaction. Tant qu’un intervalle est actif, le timer sauvegarde son point
  de contrôle au plus une fois par minute. SQLite est en journal DELETE avec
  `synchronous=FULL`. Quand le compteur est inactif, le point de contrôle ne
  modifie pas la base.
- **Mémoire et allocations :** les images sont réduites à la taille du widget
  avant la mise en cache Direct2D ; le processus n’alloue pas un bitmap de
  1254 × 1254 pixels par couche. Les compteurs Release observés sont indiqués
  plus haut. Aucun profil de tas, test de fuite Win32 ou essai de stabilité
  prolongé n’a été réalisé.
- **Threads et handles :** le code n’ajoute pas de thread applicatif dédié ;
  les API et bibliothèques Windows créent cependant des threads internes.
  Les compteurs réels du processus Release sont indiqués plus haut. Aucun
  suivi de dérive des handles ou threads sur plusieurs heures n’a été fait.
- **Verrouillage, veille et réveil :** le noyau automatisé couvre les
  transitions et le réveil d’une session verrouillée. Les notifications Win32
  réelles, l’écriture pendant la demande de veille et le comportement matériel
  n’ont pas été exercés sur ce PC.
- **Exécutable et runtime :** les tailles des binaires Release sont indiquées
  plus haut. `dumpbin /dependents` a confirmé les imports Win32, WTS, Shell,
  OLE, Direct2D et DirectWrite, ainsi que `MSVCP140.dll`, `VCRUNTIME140.dll`,
  `VCRUNTIME140_1.dll` et l’API-set CRT. SQLite est compilé statiquement.
  Un PC cible où le runtime MSVC manque peut nécessiter Microsoft Visual C++
  Redistributable 2015–2022 x64. WIC est activé via COM. La présence des outils
  WPR et Application Verifier n’équivaut pas à un profil : aucun scénario de
  diagnostic prolongé n’a été exécuté.

## Protocole reproductible sur Windows

Pour compléter les mesures P1, exécuter les relevés sur plusieurs heures, dans
les états déployé, rétracté, masqué et en pause, sur le même PC et build
Release. Noter la version Windows, le CPU, le nombre de processeurs logiques,
le commit, la taille et la date de l’exécutable. Ne pas mélanger Debug et
Release.

1. Construire et tester le binaire Release :

   ```powershell
   cmake -S . -B build -A x64
   cmake --build build --config Release --parallel
   ctest --test-dir build -C Release --output-on-failure
   Get-Item .\build\src\Release\chronox.exe | Select-Object Length,LastWriteTime
   ```

2. Pour le repos, lancer Chronox, attendre cinq minutes sans interaction, puis
   relever une fois par seconde les compteurs du processus. Dans une seconde
   fenêtre PowerShell, utiliser le script suivant et répéter la capture pendant
   au moins cinq transitions de verrouillage/déverrouillage :

   ```powershell
   $p = Get-Process chronox
   $cpu = $p.CPU
   $sampleTime = [DateTime]::UtcNow
   1..300 | ForEach-Object {
       Start-Sleep -Seconds 1
       $p = Get-Process -Id $p.Id -ErrorAction Stop
       $now = [DateTime]::UtcNow
       $seconds = ($now - $sampleTime).TotalSeconds
       $cpuPercent = 100 * ($p.CPU - $cpu) / $seconds
       [pscustomobject]@{
           Utc = $now.ToString('o')
           CpuOneCorePercent = [math]::Round($cpuPercent, 4)
           CpuMachinePercent = [math]::Round(
               $cpuPercent / [Environment]::ProcessorCount, 4)
           PrivateBytes = $p.PrivateMemorySize64
           WorkingSetBytes = $p.WorkingSet64
           Handles = $p.HandleCount
           Threads = $p.Threads.Count
       }
       $cpu = $p.CPU
       $sampleTime = $now
   } | Export-Csv .\chronox-process.csv -NoTypeInformation
   ```

   Les pourcentages CPU sont calculés à partir du temps CPU cumulé, normalisé
   sur un cœur puis sur le nombre de processeurs logiques.
3. Pour les allocations, les fuites et les E/S, effectuer une trace d’au moins
   15 minutes avec Windows Performance Recorder/Analyzer ou un outil équivalent
   sur la build Release. Inclure CPU, heap/processus et activité disque ; relever
   les écritures pendant une période stable, un verrouillage et une veille.
   Enregistrer la base avant et après avec :

   ```powershell
   Get-Item "$env:LOCALAPPDATA\Chronox\chronox.db" | Select-Object Length,LastWriteTime
   ```

4. Répéter les scénarios réels : session déverrouillée, `Win+L`, veille,
   réveil, verrouillage avant veille et arrêt/redémarrage. Vérifier les rapports,
   la dernière période persistée et l’absence de temps compté lorsque Chronox
   était arrêté. Ne déclarer ces scénarios validés qu’après leur exécution.
5. Mesurer la mémoire privée, le pic RAM, les handles et les threads sur la
   même durée, puis contrôler les dépendances du binaire Release avec
   `dumpbin /dependents build\src\Release\chronox.exe` depuis une invite
   développeur Visual Studio. SQLite ne doit pas nécessiter de DLL séparée ;
   vérifier les runtimes Visual C++ indiqués par les imports.

Les étapes Windows ci-dessus restent à exécuter avec un build MSVC Release réel.
