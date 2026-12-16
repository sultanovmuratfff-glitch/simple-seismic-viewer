<p align="center">
  <img src="assets/logo-badge.png" alt="Logo do Simple Seismic Viewer" width="88" />
</p>

<h1 align="center">Simple Seismic Viewer</h1>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.isv.md">Меджусловјанскы</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <strong>Português (BR)</strong> · <a href="README.fr.md">Français</a> · <a href="README.id.md">Bahasa Indonesia</a>
</p>

<p align="center">
  Abra, explore e compare <strong>levantamentos sísmicos 2D, 3D e 4D</strong> em segundos — no seu notebook, no seu cluster HPC ou no armazenamento em nuvem.
</p>

<p align="center">
  <a href="https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases"><img src="https://img.shields.io/badge/download-Releases-0052a4.svg" alt="Releases" /></a>
  <a href="docs/index.pt.md"><img src="https://img.shields.io/badge/docs-Guia%20do%20Usu%C3%A1rio-0052a4.svg" alt="Documentação" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg" alt="Plataformas" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="Licença MIT" /></a>
</p>

<p align="center">
  <img src="docs/assets/3d-cube.png" alt="Exploração Sísmica 3D no Simple Seismic Viewer" width="920" />
</p>

## Por que o Simple Seismic Viewer

Conferir um cubo sísmico não deveria significar:

- **Copiar terabytes do cluster** apenas para inspecionar algumas inlines ou verificar a geometria dos cabeçalhos.
- **Lutar contra sessões lentas de VNC / X11** por VPN para ver um teste de migração.
- **Abrir uma suíte pesada de interpretação** (ou escrever um script Python descartável) apenas para comparar duas rodadas de processamento.

O Simple Seismic Viewer é um único aplicativo desktop leve que abre levantamentos de 100 GB+ instantaneamente — lendo apenas as seções que você está visualizando, sem modificar seus arquivos originais.

## Destaques

- **Abra levantamentos massivos imediatamente:** Navegue por pastas **SEG-Y**, **Zarr** e **MDIO** na hora. A detecção automática de Big/Little-endian e a detecção automática de bytes de geometria com um clique lidam de forma limpa com entregas SEG-Y fora do padrão.
- **Trabalhe diretamente em clusters HPC e armazenamento em nuvem:** Conecte-se via **SSH** (usando seu `~/.ssh/config` normal, hosts bastion e 2FA) ou abra buckets **Amazon S3**, **Yandex Cloud**, **Google Cloud Storage** e **HTTPS** com armazenamento de credenciais no Chaveiro do sistema operacional.

<p align="center">
  <img src="docs/assets/remote-palette.png" alt="Central de Conexões Remotas" width="880" />
</p>

- **Compare duas rodadas de processamento:** Vincule janelas lado a lado, mescle camadas com uma **Cortina deslizante** arrastável, **Wiggle sobre Cor**, **Alfa** ou **Tabuleiro de xadrez**, ou calcule volumes instantâneos de **Diferença (`A − B`)** e **Norma** em tempo real.

<p align="center">
  <img src="docs/assets/compare-runs.png" alt="Espaço de Trabalho de Comparação Vinculada Lado a Lado" width="880" />
</p>

- **Acompanhe a evolução 4D e jobs ao vivo no cluster:** Transforme uma sequência de cubos 3D (atualizações de velocidade FWI, iterações de RTM ou safras 4D) em uma **Animação 4D** fluida com escala de cores travada e monitoramento **Ao vivo** da pasta.

<p align="center">
  <img src="docs/assets/4d-animation.gif" alt="Animação Sísmica 4D de 60 Iterações em Visualização de Recorte 3D" width="880" />
</p>

- **Controle de qualidade (QC) sísmico rápido e inspeção de cabeçalhos:** Clique em qualquer traço para ver sua **forma de onda 1D**, **espectro FFT**, **AGC** e filtro **passa-banda Ormsby**; meça distâncias e tempos de trânsito com a **Régua**; inspecione cabeçalhos EBCDIC/Binário/Traço e ajuste **Geometria e ordem de bytes** com pré-visualização ao vivo.

<p align="center">
  <img src="docs/assets/headers-structure.png" alt="Inspetor de Cabeçalhos e Geometria" width="880" />
</p>

- **15 espaços de trabalho persistentes por pasta:** Organize grades `N × M` personalizadas salvas automaticamente para cada pasta de projeto local ou remota.

## Experimente em 5 minutos

1. **Baixe** o pacote para **macOS** (`.dmg`), **Windows** (`.zip`) ou **Linux** (`.tar.gz`) em [Releases](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases) — veja [Instalação](docs/get-started/install.pt.md).
2. **Abra uma pasta de projeto:** Pressione `Cmd+O` / `Ctrl+O` para uma pasta local, `Cmd+Shift+O` / `Ctrl+Shift+O` para um cluster SSH ou bucket em nuvem, ou arraste uma pasta para a janela.
3. **Arraste um levantamento para uma janela de visualização** e navegue por Inlines, Crosslines, Seções de tempo ou alterne para **3D**.

Siga o passo a passo [Seu primeiro levantamento em 5 minutos](docs/get-started/first-survey.pt.md).

## Compatível com

- **Formatos sísmicos:** SEG-Y (Big e Little-endian, bytes de cabeçalho personalizados), Zarr e MDIO — [detalhes](docs/reference/formats-segy.pt.md)
- **Armazenamento local e compartilhado:** discos de notebook, SSDs externos, Lustre / NFS
- **Clusters remotos:** SSH / SFTP direto — [guia](docs/workflows/hpc-cluster.pt.md)
- **Armazenamento em nuvem:** Amazon S3, Yandex Cloud, Google Cloud Storage, HTTPS — [guia](docs/workflows/cloud-storage.pt.md)

## Documentação

- [Primeiros passos](docs/get-started/install.pt.md) — Instalação, guia de 5 minutos e tour pela interface
- [Fluxos de trabalho](docs/workflows/segy-geometry.pt.md) — Correção de bytes de cabeçalho SEG-Y, SSH em HPC, Nuvem, Comparação de rodadas, 4D ao vivo, QC de traços
- [Referência](docs/reference/formats-segy.pt.md) — Formatos, bytes SEG-Y, Configurações, Atalhos de teclado e trackpad, Glossário
- [Ajuda](docs/help/troubleshooting.pt.md) — Solução de problemas e FAQ, Privacidade e segurança de dados

Visualize o site completo de documentação localmente na porta `4400`:

```bash
make docs-serve
# ou: ./scripts/serve-docs.sh
```

## Para desenvolvedores

Construído em Rust (`eframe` / `egui`, `tokio`, `zarrs`, `object_store`, `openssh-sftp-client`). Veja [Arquitetura](docs/developers/architecture.pt.md), [Compilar a partir do código-fonte](docs/developers/build-from-source.pt.md) e [Contribuindo](CONTRIBUTING.md).

## Créditos dos dados e Licença

- Conjuntos de dados sísmicos abertos referenciados em tutoriais e demonstrações: **Netherlands Offshore F3 Block** (dGB Earth Sciences / NLOG, CC BY-SA) e **Volve** (Equinor e antigos parceiros da licença Volve, Equinor Open Data Licence).
- O Simple Seismic Viewer é licenciado sob a [Licença MIT](LICENSE).
