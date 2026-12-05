# Configurações: cache, armazenamento e rede

Abra **Cache e armazenamento** pelo ícone de engrenagem na parte inferior da barra esquerda, via **Ferramentas → Cache e armazenamento...** ou clicando no indicador de cache no canto inferior direito da barra de status.

## Cache de memória e disco

As seções visualizadas recentemente são mantidas em memória e em disco para que voltar atrás ou reabrir um levantamento seja instantâneo e evite transferências de rede redundantes.

| Configuração | Padrão | Faixa | O que controla |
| :--- | :---: | :---: | :--- |
| **Limite de RAM (RAM Cache Budget)** | `1 GB` | `64 MB – 8 GB` | Memória reservada para seções 2D visualizadas recentemente. Aumente se você percorrer grandes séries 4D ou muitas janelas vinculadas. |
| **Limite de disco (Disk Cache Budget)** | `10 GB` | `até 100 GB` | Espaço em disco local usado para índices de geometria de levantamentos irregulares (`.idx`) e blocos remotos em cache. |
| **Limpar RAM / Limpar disco** | — | — | Libera seções e índices em cache imediatamente sem tocar nos seus arquivos sísmicos. |

## Modo de acesso ao armazenamento local

Em **Backend de E/S local**, você pode escolher como os arquivos locais são lidos:

- **`Auto`** *(recomendado)* — Escolhe automaticamente acesso direto rápido à memória em SSDs locais e leituras em blocos amigáveis à rede em sistemas de arquivos compartilhados de cluster (Lustre / NFS).
- **`Mmap`** — Melhor para unidades NVMe / SSD locais rápidas.
- **`Pread`** — Alterne para este modo se a navegação parecer lenta em uma unidade de rede compartilhada (Lustre, GPFS ou NFS).

## Gerenciamento de índices de geometria (`.idx`)

Para grandes levantamentos SEG-Y irregulares (mais de 50.000 traços com bins ausentes ou geometria não retangular), a janela **Cache e armazenamento** lista cada volume carregado ao lado do seu status de geometria:

- Clique em **Gerar .idx** para varrer os cabeçalhos de traço uma vez e salvar um índice de geometria compacto no cache em disco local.
- Você pode acompanhar o progresso e cancelar a indexação a qualquer momento sem travar a interface.
- Depois de gerado, reabrir o mesmo levantamento (mesmo via SSH ou S3) usa o índice em cache imediatamente.

## Onde as configurações e arquivos de cache são armazenados

=== "macOS"

    - **Espaços de trabalho e configurações de cabeçalho SEG-Y:** `~/Library/Application Support/SimpleSeismicViewer/config_v2.txt`
    - **Perfis remotos salvos (metadados não secretos):** `~/Library/Application Support/SimpleSeismicViewer/profiles.json`
    - **Segredos (chaves S3/GCS):** **Chaveiro (Keychain)** do macOS
    - **Cache em disco e índices `.idx`:** `~/Library/Caches/SimpleSeismicViewer/`

=== "Windows"

    - **Espaços de trabalho e configurações de cabeçalho SEG-Y:** `%APPDATA%\SimpleSeismicViewer\config_v2.txt`
    - **Perfis remotos salvos (metadados não secretos):** `%APPDATA%\SimpleSeismicViewer\profiles.json`
    - **Segredos (chaves S3/GCS):** **Gerenciador de Credenciais do Windows**
    - **Cache em disco e índices `.idx`:** `%LOCALAPPDATA%\SimpleSeismicViewer\cache\`

=== "Linux"

    - **Espaços de trabalho e configurações de cabeçalho SEG-Y:** `~/.config/SimpleSeismicViewer/config_v2.txt`
    - **Perfis remotos salvos (metadados não secretos):** `~/.config/SimpleSeismicViewer/profiles.json`
    - **Segredos (chaves S3/GCS):** **Linux Secret Service** (GNOME Keyring / KWallet)
    - **Cache em disco e índices `.idx`:** `~/.cache/SimpleSeismicViewer/`
