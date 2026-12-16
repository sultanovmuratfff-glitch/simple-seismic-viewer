# Instalar o Simple Seismic Viewer

O Simple Seismic Viewer é distribuído como um único aplicativo independente para **macOS**, **Windows** e **Linux** — sem necessidade de ambiente Python, banco de dados ou instalação no servidor do seu cluster.

Baixe o pacote da versão mais recente para o seu sistema operacional na [página de Releases](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases).

=== "macOS"

    1. Baixe a imagem de disco `.dmg` para o seu Mac:
       - **Apple Silicon (M1 / M2 / M3 / M4):** `SimpleSeismicViewer-<version>-macos-arm64.dmg`
       - **Intel Mac:** `SimpleSeismicViewer-<version>-macos-x86_64.dmg`
       - **Universal:** `SimpleSeismicViewer-<version>-macos-universal.dmg`
    2. Dê um duplo clique no arquivo `.dmg` e arraste **Simple Seismic Viewer.app** para **Aplicativos** (**Applications**).
    3. Abra o **Simple Seismic Viewer** em Aplicativos ou pelo Spotlight.

    !!! note "Aviso do macOS Gatekeeper na primeira execução"
        Como os builds de lançamento ainda não são autenticados (notarized) pela Apple, o macOS pode exibir *"Simple Seismic Viewer não pode ser aberto porque o desenvolvedor não pôde ser verificado"*.

        Para abri-lo uma vez (o macOS lembra da sua escolha depois):

        - **Opção A (Finder):** Clique com o botão direito em **Simple Seismic Viewer.app** em **Aplicativos** → **Abrir** → clique em **Abrir** na caixa de diálogo.
        - **Opção B (Terminal):**
          ```bash
          xattr -cr "/Applications/Simple Seismic Viewer.app"
          ```

=== "Windows"

    1. Baixe `SimpleSeismicViewer-<version>-windows-x86_64.zip` em **Releases**.
    2. Clique com o botão direito no arquivo `.zip` → **Extrair Tudo...** e escolha qualquer pasta (por exemplo `C:\Tools\SimpleSeismicViewer`).
    3. Dê um duplo clique em `simple-seismic-viewer.exe` para iniciar.

    !!! tip "Windows SmartScreen"
        Se o Windows Defender SmartScreen pedir confirmação na primeira execução, clique em **Mais informações** → **Executar assim mesmo**.

=== "Linux"

    1. Baixe `SimpleSeismicViewer-<version>-linux-x86_64.tar.gz` (ou `linux-arm64.tar.gz` para estações de trabalho ARM).
    2. Extraia e execute:
       ```bash
       tar -xzf SimpleSeismicViewer-*-linux-*.tar.gz
       ./simple-seismic-viewer
       ```
    3. Opcionalmente, mova o binário para o seu `PATH`:
       ```bash
       mv simple-seismic-viewer ~/.local/bin/
       ```

## Requisitos

- **Sistema operacional:** macOS 12+, Windows 10/11 (64 bits) ou qualquer desktop Linux moderno (X11 ou Wayland com OpenGL 3.3+).
- **Memória:** 4 GB de RAM são mais do que suficientes — mesmo para levantamentos de 100 GB+, pois apenas as seções que você visualiza são carregadas.
- **Para acesso a cluster HPC:** OpenSSH (`ssh`) padrão instalado na sua máquina (já incluído no macOS, Windows 10/11 e Linux).

## Próximo passo

Pronto para abrir seu primeiro cubo? Siga [Seu primeiro levantamento em 5 minutos](first-survey.md).

!!! info "Compilando a partir do código-fonte"
    Se preferir compilar o aplicativo você mesmo, consulte [Compilar a partir do código-fonte](../developers/build-from-source.md).
