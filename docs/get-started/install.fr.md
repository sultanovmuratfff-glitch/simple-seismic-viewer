# Installer Simple Seismic Viewer

Simple Seismic Viewer est distribué sous la forme d'une application autonome unique pour **macOS**, **Windows** et **Linux** — aucun environnement Python, aucune base de données et aucune installation côté serveur sur votre cluster ne sont requis.

Téléchargez la dernière archive pour votre système d'exploitation depuis la [page Releases](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases).

=== "macOS"

    1. Téléchargez l'image disque `.dmg` correspondant à votre Mac :
       - **Apple Silicon (M1 / M2 / M3 / M4) :** `SimpleSeismicViewer-<version>-macos-arm64.dmg`
       - **Mac Intel :** `SimpleSeismicViewer-<version>-macos-x86_64.dmg`
       - **Universel :** `SimpleSeismicViewer-<version>-macos-universal.dmg`
    2. Double-cliquez sur le `.dmg` et glissez **Simple Seismic Viewer.app** dans **Applications**.
    3. Lancez **Simple Seismic Viewer** depuis Applications ou Spotlight.

    !!! note "Avertissement macOS Gatekeeper au premier lancement"
        Les versions distribuées n'étant pas encore notariées par Apple, macOS peut afficher *« Simple Seismic Viewer ne peut pas être ouvert car le développeur ne peut pas être vérifié »*.

        Pour l'ouvrir une première fois (macOS mémorise ensuite votre choix) :

        - **Option A (Finder) :** Faites un clic droit sur **Simple Seismic Viewer.app** dans **Applications** → **Ouvrir** → cliquez sur **Ouvrir** dans la boîte de dialogue.
        - **Option B (Terminal) :**
          ```bash
          xattr -cr "/Applications/Simple Seismic Viewer.app"
          ```

=== "Windows"

    1. Téléchargez `SimpleSeismicViewer-<version>-windows-x86_64.zip` depuis **Releases**.
    2. Faites un clic droit sur le fichier `.zip` → **Extraire tout...** et choisissez un dossier (par exemple `C:\Tools\SimpleSeismicViewer`).
    3. Double-cliquez sur `simple-seismic-viewer.exe` pour démarrer.

    !!! tip "Windows SmartScreen"
        Si Windows Defender SmartScreen demande une confirmation au premier lancement, cliquez sur **Informations complémentaires** → **Exécuter quand même**.

=== "Linux"

    1. Téléchargez `SimpleSeismicViewer-<version>-linux-x86_64.tar.gz` (ou `linux-arm64.tar.gz` pour les stations ARM).
    2. Extrayez et lancez :
       ```bash
       tar -xzf SimpleSeismicViewer-*-linux-*.tar.gz
       ./simple-seismic-viewer
       ```
    3. Déplacez éventuellement le binaire dans votre `PATH` :
       ```bash
       mv simple-seismic-viewer ~/.local/bin/
       ```

## Prérequis

- **Système d'exploitation :** macOS 12+, Windows 10/11 (64 bits), ou tout bureau Linux moderne (X11 ou Wayland avec OpenGL 3.3+).
- **Mémoire :** 4 Go de RAM suffisent largement — même pour des études de plus de 100 Go, car seules les coupes visualisées sont chargées.
- **Pour l'accès à un cluster HPC :** OpenSSH standard (`ssh`) installé sur votre machine (déjà intégré à macOS, Windows 10/11 et Linux).

## Étape suivante

Prêt à ouvrir votre premier cube ? Suivez [Votre première étude en 5 minutes](first-survey.md).

!!! info "Compiler depuis les sources"
    Si vous préférez compiler l'application vous-même, consultez [Compiler depuis les sources](../developers/build-from-source.md).
