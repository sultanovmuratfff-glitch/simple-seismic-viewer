# View data on an HPC cluster without copying

Simple Seismic Viewer connects directly to your HPC cluster over **SSH / SFTP** and streams only the slices you look at. You do not need to install anything on the cluster, copy terabytes to your laptop, or deal with laggy X11 / VNC sessions.

![Remote Connections Hub](../assets/remote-palette.png)

## 1. Check that SSH works in your terminal

Simple Seismic Viewer uses your system's normal `ssh` setup (`~/.ssh/config`, SSH keys, jump/bastion hosts, Kerberos, and 2FA). **If `ssh mycluster` works in your terminal, it works in Simple Seismic Viewer.**

If your cluster sits behind a bastion / jump host, add a block like this to `~/.ssh/config`:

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

!!! tip "Why `ControlMaster` helps with 2FA"
    With `ControlMaster auto` and `ControlPersist 10m`, you authenticate once (including hardware tokens or Duo/OTP 2FA) in your terminal, and Simple Seismic Viewer reuses that active SSH connection without asking for 2FA again.

## 2. Connect from Simple Seismic Viewer

1. Open **Remote Connections**:
   - **macOS:** ++cmd+shift+o++ or **File → Connect to Remote...**
   - **Windows / Linux:** ++ctrl+shift+o++ or **File → Connect to Remote...**
   - Or click the **Remote** pill in the bottom-left corner of the status bar.
2. Pick **SSH / HPC**, then either:
   - Select any host discovered automatically from your `~/.ssh/config`, **or**
   - Paste an SSH command such as `ssh user@cluster:/lustre/surveys/fwi_run -J bastion` and click **Parse**.
3. Click **Browse Folders...** to navigate your cluster directories (for example `/lustre/projects/north_sea/`) and click **Open** on the folder containing your SEG-Y, Zarr, or MDIO data.
4. Optionally click **Save Profile** so you can reconnect in two clicks next time (navigate saved profiles with ++up++ / ++down++ and press ++enter++).

## 3. What travels over the network

- Opening a 100 GB regular SEG-Y cube transfers only **a few kilobytes** (the file header plus ~28 small header probes to determine grid geometry).
- Stepping to a new **Inline** transfers only that single 2D slice (typically **0.5–4 MB**).
- Slices you have already viewed stay in your local memory and disk cache, so stepping back is instant and uses zero network traffic.
- When you pan or scrub quickly through slices, in-flight requests for skipped slices are cancelled automatically so the interface stays responsive.

## If something goes wrong

- **SSH keeps asking for a password or 2FA prompt:** Start a multiplexed session in your terminal first (`ssh -MNf mycluster` with `ControlMaster auto` in `~/.ssh/config`), or add your key to `ssh-agent` (`ssh-add ~/.ssh/id_ed25519`).
- **"Permission denied" or empty folder:** Verify the remote path exists and you have read permission (`ls -la /lustre/your/path` over `ssh mycluster`).
- **Large irregular SEG-Y opens as 2D fallback:** Over SSH, the viewer intentionally avoids scanning millions of trace headers on open. Click **Tools → Cache & Storage... → Build .idx** if you want to build the 3D index once (it will be cached locally).
- **Time slices are slower than Inlines over SSH:** In a standard inline-major SEG-Y file, an Inline is one contiguous read while a Time Slice reads one sample from every trace. For fast time-slicing over a network, **Zarr** or **MDIO** chunked storage is much faster.
