# Formatos suportados e bytes de cabeçalho SEG-Y

O Simple Seismic Viewer abre grandes levantamentos sem carregar volumes inteiros na RAM — apenas as seções que você visualiza são lidas do disco ou da rede.

## Formatos sísmicos suportados

| Formato | Extensões / Estrutura | O que é suportado |
| :--- | :--- | :--- |
| **SEG-Y** | `.sgy`, `.segy` | Rev 0, Rev 1 e Rev 2; **Big-endian e Little-endian** (detectado automaticamente ou manual); linhas 2D, cubos 3D regulares, levantamentos 3D irregulares, filtragem multi-cabeçalho pré-empilhamento/5D e `Empilhamento médio`, e Cabeçalhos Textuais Estendidos (Extended Textual File Headers). |
| **Zarr** | Diretório `.zarr/` ou prefixo remoto | Arrays N-D em blocos Zarr **v2** e **v3** com compressão **Blosc**, **Zstd**, **Gzip** e **ZFP** em disco local, SSH/SFTP, S3, GCS e HTTPS. |
| **MDIO** | Diretório `.mdio/` ou prefixo remoto | Repositórios sísmicos nativos **MDIO v0** e **v1** em disco local, SSH/SFTP, S3, GCS e HTTPS. |
| **Volumes Derivados** | Virtual (em memória) | `Bruta (A - B)`, `Abs |A - B|`, `L1 por traço`, `L2 por traço` e `RMS por traço` calculados na hora por seção — nada é gravado em disco. |

## Formatos de amostra SEG-Y

Ambas as ordens de bytes **Big-endian** e **Little-endian** são suportadas para todos os formatos de amostra abaixo:

| Código no cabeçalho binário (bytes 3225–3226) | Formato | Bytes / amostra |
| :---: | :--- | :---: |
| `1` | Ponto flutuante IBM de 32 bits | 4 |
| `2` | Inteiro com sinal de 32 bits | 4 |
| `3` | Inteiro com sinal de 16 bits | 2 |
| `5` | Ponto flutuante IEEE de 32 bits | 4 |
| `6` | Ponto flutuante IEEE de 64 bits (Rev 2) | 8 |
| `8` | Inteiro com sinal de 8 bits | 1 |
| `9` | Inteiro com sinal de 64 bits (Rev 2) | 8 |
| `10` | Inteiro sem sinal de 32 bits (Rev 2) | 4 |
| `11` | Inteiro sem sinal de 16 bits (Rev 2) | 2 |
| `12` | Inteiro sem sinal de 64 bits (Rev 2) | 8 |
| `16` | Inteiro sem sinal de 8 bits (Rev 2) | 1 |

!!! note "Códigos legados não suportados"
    O código `4` (ponto fixo com ganho) e os códigos inteiros de 24 bits (`7`, `15`) não são suportados; o visualizador exibe uma mensagem de erro clara se um arquivo utilizá-los.

## Posições padrão de bytes de cabeçalho de traço SEG-Y

Por padrão, o Simple Seismic Viewer lê as posições padrão de cabeçalho de traço SEG-Y Rev 1 / Rev 2 (números de byte base-1 dentro do cabeçalho de traço de 240 bytes):

| Campo | Bytes padrão (base-1) | Tipo | Usado para | Configurável? |
| :--- | :---: | :---: | :--- | :---: |
| **Número de Inline** | `189–192` | `int32` | Geometria da malha 3D, rótulos dos eixos | Sim (detecção automática ou manual `int32`/`int16`) |
| **Número de Crossline** | `193–196` | `int32` | Geometria da malha 3D, rótulos dos eixos | Sim (detecção automática ou manual `int32`/`int16`) |
| **CDP X** | `181–184` | `int32` | Distâncias da régua, Gráfico de cabeçalho | Sim (em *Avançado*) |
| **CDP Y** | `185–188` | `int32` | Distâncias da régua, Gráfico de cabeçalho | Sim (em *Avançado*) |
| **Escalar de coordenadas** | `71–72` | `int16` | Escalonamento de `CDP X / Y` (`>0` multiplica, `<0` divide) | Sim (em *Avançado*) |
| **CDP** | `21–24` | `int32` | Gathers 2D, Filtros de cabeçalho | Fixo (ou byte de filtro personalizado) |
| **Afastamento (Offset)** | `37–40` | `int32` | Gráfico de cabeçalho, Filtros de cabeçalho | Fixo (ou byte de filtro personalizado) |
| **Tempo de atraso de registro (`t0`)** | `109–110` | `int16` | Início do eixo vertical de tempo (ms) | Fixo |
| **Amostras por traço** | `115–116` | `int16` | Verificação de ordem de bytes (endianness) | Fixo |
| **Intervalo de amostragem (`dt`)** | `117–118` | `int16` | Passo do eixo vertical de tempo (µs) | Fixo |

Para alterar os bytes de Inline, Crossline, CDP X/Y ou Escalar de coordenadas — ou deixar o visualizador detectá-los automaticamente — consulte [Abrir um SEG-Y e corrigir sua geometria](../workflows/segy-geometry.md).

## Cabeçalhos Textuais Estendidos (Extended Textual File Headers)

Arquivos SEG-Y Rev 1 / Rev 2 que declaram `N > 0` registros de Cabeçalho Textual Estendido nos bytes `3505–3506` do cabeçalho binário são deslocados automaticamente em `N × 3200` bytes para que a leitura comece exatamente no primeiro traço.
