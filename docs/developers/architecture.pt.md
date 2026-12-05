# Arquitetura: como grandes volumes continuam rápidos

O Simple Seismic Viewer é escrito em Rust (`edition = 2021`) usando `eframe` / `egui` para renderização em modo imediato e `tokio` para E/S assíncrona não bloqueante em segundo plano. Cada conjunto de dados — seja um cubo local de 50 MB ou um levantamento de 200 GB em Lustre ou S3 — passa pelo mesmo pipeline fora da memória (*out-of-core*).

## Fluxo de dados

```mermaid
flowchart LR
    subgraph Storage["ByteStore / ObjectStore"]
        L["LocalMmapStore / LocalPreadStore"]
        S["SftpByteStore (OpenSSH)"]
        C["ObjectStoreByteStore (S3 / GCS / HTTP)"]
    end

    subgraph Sources["VolumeSource"]
        SG["SegyOutOfCoreSource\n(endian + mapeamento de bytes + sonda O(1) / .idx)"]
        ZR["ZarrMdioSource\n(Zarr v2/v3, MDIO v0/v1, ZFP/Blosc/Zstd)"]
        DV["LazyDerivedSource\n(Bruta A-B, Abs, L1, L2, RMS)"]
    end

    subgraph Sched["Agendamento assíncrono e cache em dois níveis"]
        Q["SliceScheduler\n(CancelToken por slot)"]
        R["Cache LRU em RAM\n(Slice2D decodificada)"]
        D["Cache LRU em disco\n(índices .idx + blocos remotos)"]
    end

    subgraph UI["Interface egui em modo imediato"]
        V2["Janela 2D + Traço 1D / FFT"]
        V3["Cubo 3D e Recorte 3D"]
        HD["Cabeçalhos / Estrutura + Pré-visualização ao vivo"]
    end

    Storage --> Sources
    Sources --> Q
    Q <--> R
    Sources <--> D
    Q --> UI
```

## Principais decisões de projeto

### 1. `ByteStore` unificado e leituras por intervalo coalescidas
Toda a E/S de SEG-Y passa pela trait `ByteStore` (`src/storage.rs`):
- **`LocalMmapStore`**: Acesso mapeado em memória com cópia zero (*zero-copy*) para SSDs locais.
- **`LocalPreadStore`**: `pread` posicional com coalescência automática de intervalos (`read_ranges_coalesced`, unindo lacunas próximas de até 64 KB em blocos de ≤ 4 MB) para Lustre/NFS onde tempestades de *page faults* do `mmap` prejudicam a taxa de transferência.
- **`ObjectStoreByteStore`** (`src/cloud.rs`): Construído sobre o Apache `object_store` com suporte a S3/Yandex/MinIO, GCS e HTTP(S), além de `NetworkTelemetry` em tempo real.
- **`SftpByteStore`** (`src/sftp.rs`): Invoca o binário `ssh -s sftp` do sistema do usuário via `openssh-sftp-client`, herdando `~/.ssh/config`, `ProxyJump`, `ControlMaster`, Kerberos e 2FA sem reimplementar o SSH.

### 2. Motor SEG-Y fora da memória (`src/segy_ooc.rs`, `src/segy_detect.rs`)
- **Detecção de endianness e rev2:** Verifica a constante SEG-Y rev2 (`0x01020304`/`0x04030201` no deslocamento binário 96..100), depois pontua campos do cabeçalho binário, divisibilidade do tamanho do arquivo (incluindo Cabeçalhos Textuais Estendidos nos bytes 3505–3506) e consistência do primeiro traço.
- **Sondagem de malha regular em O(1):** Faz busca binária da primeira transição de inline/crossline e verifica ~28 pontos de sondagem distribuídos pelo cubo antes de declarar `RegularInlineMajor` ou `RegularXlineMajor`.
- **Descoberta automática de bytes de cabeçalho:** Quando os bytes padrão `189 / 193` não produzem uma malha 3D, `detect_geometry_bytes` analisa uma combinação compacta de cabeçalhos de traço consecutivos e espaçados para pontuar pares candidatos `(inline, crossline)`, eliminando duplicações de sub-slices `int32`/`int16` e penalizando deslocamentos de coordenadas UTM.
- **Cache `.idx` compacto (`VPIDX001`):** Levantamentos irregulares armazenam em cache sua tabela de consulta `(inline, crossline) -> trace_idx` em disco, indexada por `(uri, file_len, mtime, endian + tag de mapeamento)` para que mapeamentos de bytes personalizados nunca colidam com índices padrão.

### 3. Zarr e MDIO nativos para nuvem (`src/zarr_ooc.rs`)
- Construído sobre `zarrs` + `zarrs_object_store` com codecs Blosc, Zstd, Gzip e ZFP.
- Abertura orientada primeiro por metadados `statsV1` evita varrer blocos ao abrir.
- Streaming paralelo de 48 vias por blocos com pré-visualização progressiva em passos de bloco nos eixos Inline, Crossline e Seção de tempo.

### 4. `SliceScheduler` não bloqueante e cache LRU em dois níveis (`src/cache.rs`)
- Cada slot de visualização `(win_id, vol_id, plane_tag)` mantém um `CancelToken`. Avançar rapidamente para uma nova seção cancela imediatamente requisições obsoletas em andamento para que a interface permaneça a 60 FPS mesmo em links de alta latência.
- Buffers `Slice2D` decodificados ficam em um cache LRU em RAM com limite de bytes; blocos remotos e índices `.idx` persistem em um cache LRU em disco limitado.

### 5. Segurança e integração com o sistema operacional
- Segredos são armazenados via `keyring` (macOS Keychain, Gerenciador de Credenciais do Windows, Linux Secret Service).
- Barra de menus nativa do macOS (`muda`) e `NSWindow.allowsAutomaticWindowTabbing = false` via `objc2-app-kit`.
