# Visualiser des données sur un cluster HPC sans copie

Simple Seismic Viewer se connecte directement à votre cluster HPC via **SSH / SFTP** et ne transfère que les coupes que vous regardez. Vous n'avez rien à installer sur le cluster, aucun téraoctet à copier sur votre ordinateur portable, et plus besoin de subir des sessions X11 / VNC lentes.

![Centre de connexions distantes](../assets/remote-palette.png)

## 1. Vérifier que SSH fonctionne dans votre terminal

Simple Seismic Viewer utilise la configuration `ssh` habituelle de votre système (`~/.ssh/config`, clés SSH, hôtes bastions/rebonds, Kerberos et 2FA). **Si `ssh mycluster` fonctionne dans votre terminal, cela fonctionne dans Simple Seismic Viewer.**

Si votre cluster se trouve derrière un hôte bastion / rebond, ajoutez un bloc comme celui-ci dans `~/.ssh/config` :

```sshconfig
Host bastion
    HostName bastion.company.com
    User yourname
    IdentityFile ~/.ssh/id_ed25519

Host mycluster
    HostName login01.internal.cluster
    User yourname
    ProxyJump bastion
    ControlMaster auto
    ControlPath ~/.ssh/cm-%r@%h:%p
    ControlPersist 10m
```

!!! tip "Pourquoi `ControlMaster` facilite la 2FA"
    Avec `ControlMaster auto` et `ControlPersist 10m`, vous vous authentifiez une seule fois (y compris avec jetons matériels ou 2FA Duo/OTP) dans votre terminal, et Simple Seismic Viewer réutilise cette connexion SSH active sans redemander la 2FA.

## 2. Se connecter depuis Simple Seismic Viewer

1. Ouvrez les **Connexions distantes** :
   - **macOS :** ++cmd+shift+o++ ou **Fichier → Se connecter à distance...**
   - **Windows / Linux :** ++ctrl+shift+o++ ou **Fichier → Se connecter à distance...**
   - Ou cliquez sur la pastille **Distant** dans le coin inférieur gauche de la barre d'état.
2. Choisissez **SSH / HPC**, puis au choix :
   - Sélectionnez un hôte détecté automatiquement dans votre `~/.ssh/config`, **ou**
   - Collez une commande SSH telle que `ssh user@cluster:/lustre/surveys/fwi_run -J bastion` et cliquez sur **Analyser**.
3. Cliquez sur **Parcourir les dossiers...** pour naviguer dans les répertoires de votre cluster (par exemple `/lustre/projects/north_sea/`) et cliquez sur **Ouvrir** sur le dossier contenant vos données SEG-Y, Zarr ou MDIO.
4. Cliquez éventuellement sur **Enregistrer le profil** pour vous reconnecter en deux clics la prochaine fois (naviguez parmi les profils enregistrés avec ++up++ / ++down++ et appuyez sur ++enter++).

## 3. Ce qui transite sur le réseau

- L'ouverture d'un cube SEG-Y régulier de 100 Go ne transfère que **quelques kilo-octets** (l'en-tête du fichier plus environ 28 petites lectures d'en-tête pour déterminer la géométrie de la grille).
- Le passage à une nouvelle **Inline** ne transfère que cette unique coupe 2D (typiquement **0,5 à 4 Mo**).
- Les coupes déjà consultées restent dans votre cache mémoire et disque local, si bien que revenir en arrière est instantané et ne consomme aucun trafic réseau.
- Lorsque vous faites défiler rapidement les coupes, les requêtes en cours pour les coupes sautées sont annulées automatiquement afin que l'interface reste fluide.

## En cas de problème

- **SSH redemande sans cesse un mot de passe ou une validation 2FA :** Démarrez d'abord une session multiplexée dans votre terminal (`ssh -MNf mycluster` avec `ControlMaster auto` dans `~/.ssh/config`), ou ajoutez votre clé à `ssh-agent` (`ssh-add ~/.ssh/id_ed25519`).
- **« Permission denied » ou dossier vide :** Vérifiez que le chemin distant existe et que vous disposez des droits de lecture (`ls -la /lustre/your/path` via `ssh mycluster`).
- **Un grand SEG-Y irrégulier s'ouvre en repli 2D :** En SSH, la visionneuse évite volontairement d'analyser des millions d'en-têtes de traces à l'ouverture. Cliquez sur **Outils → Cache et stockage... → Construire .idx** si vous souhaitez construire l'index 3D une fois pour toutes (il sera mis en cache localement).
- **Les coupes temps sont plus lentes que les Inlines en SSH :** Dans un fichier SEG-Y standard organisé par inline, une Inline correspond à une lecture contiguë, tandis qu'une coupe temps lit un échantillon dans chaque trace. Pour un tranchage temps rapide sur le réseau, le stockage par blocs **Zarr** ou **MDIO** est nettement plus rapide.
