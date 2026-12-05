# Visualizar dados em um cluster HPC sem copiar

O Simple Seismic Viewer conecta-se diretamente ao seu cluster HPC via **SSH / SFTP** e transmite apenas as seções que você visualiza. Você não precisa instalar nada no cluster, copiar terabytes para o seu notebook nem lidar com sessões lentas de X11 / VNC.

![Central de Conexões Remotas](../assets/remote-palette.png)

## 1. Verifique se o SSH funciona no seu terminal

O Simple Seismic Viewer usa a configuração normal de `ssh` do seu sistema (`~/.ssh/config`, chaves SSH, hosts bastion/jump, Kerberos e 2FA). **Se `ssh mycluster` funciona no seu terminal, funciona no Simple Seismic Viewer.**

Se o seu cluster ficar atrás de um host bastion / jump, adicione um bloco como este ao `~/.ssh/config`:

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

!!! tip "Por que `ControlMaster` ajuda com 2FA"
    Com `ControlMaster auto` e `ControlPersist 10m`, você se autentica uma única vez (incluindo tokens de hardware ou 2FA Duo/OTP) no terminal, e o Simple Seismic Viewer reutiliza essa conexão SSH ativa sem pedir 2FA novamente.

## 2. Conecte-se pelo Simple Seismic Viewer

1. Abra **Conexões Remotas**:
   - **macOS:** ++cmd+shift+o++ ou **Arquivo → Conectar a remoto...**
   - **Windows / Linux:** ++ctrl+shift+o++ ou **Arquivo → Conectar a remoto...**
   - Ou clique no indicador **Remoto** no canto inferior esquerdo da barra de status.
2. Escolha **SSH / HPC** e então:
   - Selecione qualquer host descoberto automaticamente no seu `~/.ssh/config`, **ou**
   - Cole um comando SSH como `ssh user@cluster:/lustre/surveys/fwi_run -J bastion` e clique em **Analisar**.
3. Clique em **Explorar pastas...** para navegar pelos diretórios do cluster (por exemplo `/lustre/projects/north_sea/`) e clique em **Abrir** na pasta que contém seus dados SEG-Y, Zarr ou MDIO.
4. Opcionalmente, clique em **Salvar perfil** para reconectar com dois cliques na próxima vez (navegue pelos perfis salvos com ++up++ / ++down++ e pressione ++enter++).

## 3. O que trafega pela rede

- Abrir um cubo SEG-Y regular de 100 GB transfere apenas **alguns kilobytes** (o cabeçalho do arquivo mais ~28 pequenas sondagens de cabeçalho para determinar a geometria da malha).
- Avançar para uma nova **Inline** transfere apenas essa seção 2D única (normalmente **0,5–4 MB**).
- Seções que você já visualizou permanecem no cache local de memória e disco, portanto voltar atrás é instantâneo e consome zero tráfego de rede.
- Ao arrastar ou percorrer seções rapidamente, as requisições em andamento para seções puladas são canceladas automaticamente para manter a interface responsiva.

## Se algo der errado

- **O SSH continua pedindo senha ou 2FA:** Inicie uma sessão multiplexada no terminal primeiro (`ssh -MNf mycluster` com `ControlMaster auto` no `~/.ssh/config`) ou adicione sua chave ao `ssh-agent` (`ssh-add ~/.ssh/id_ed25519`).
- **"Permission denied" ou pasta vazia:** Verifique se o caminho remoto existe e se você tem permissão de leitura (`ls -la /lustre/seu/caminho` via `ssh mycluster`).
- **Um SEG-Y irregular grande abre como fallback 2D:** Sobre SSH, o visualizador evita intencionalmente varrer milhões de cabeçalhos de traço ao abrir. Clique em **Ferramentas → Cache e armazenamento... → Gerar .idx** se quiser construir o índice 3D uma vez (ele ficará em cache localmente).
- **Seções de tempo (Time slices) são mais lentas que Inlines sobre SSH:** Em um arquivo SEG-Y padrão ordenado por inline, uma Inline é uma leitura contígua, enquanto uma Seção de tempo lê uma amostra de cada traço. Para cortes em tempo rápidos pela rede, armazenamentos em blocos **Zarr** ou **MDIO** são muito mais rápidos.
