# Glossário

Definições em linguagem clara de termos sísmicos e do visualizador usados ao longo deste guia.

**AGC (Controle Automático de Ganho / Automatic Gain Control)**
:   Normalização de amplitude em janela deslizante que realça reflexões profundas mais fracas para facilitar sua visualização ao lado de chegadas rasas fortes.

**Cabeçalho textual EBCDIC**
:   O bloco de texto legível de 3200 bytes no início de um arquivo SEG-Y, geralmente contendo notas de aquisição, histórico de processamento, projeção e posições de bytes.

**CDP (Ponto Comum em Profundidade / Common Depth Point) / CMP**
:   Um bin de ponto médio na malha de subsuperfície; `CDP X` e `CDP Y` armazenam suas coordenadas em mapa (escaladas pelo escalar de coordenadas no byte 71).

**Corte arbitrário (Arbitrary Cut)**
:   Uma seção vertical oblíqua ou inclinada através de um cubo 3D em qualquer azimute e ângulo de mergulho, sem restrição aos eixos de inline ou crossline.

**Cortina deslizante (Swipe Curtain)**
:   Um modo de mesclagem de camadas com uma divisória arrastável que revela o Dado A de um lado e o Dado B do outro.

**Crossline (Xline)**
:   Uma seção 2D vertical perpendicular à direção principal de aquisição (inline).

**Filtro passa-banda Ormsby**
:   Um filtro de frequências trapezoidal de fase zero definido por quatro frequências de corte (`f1`–`f2`–`f3`–`f4` Hz) para isolar uma faixa de frequências durante o QC de traços.

**FWI (Inversão de Forma de Onda Completa / Full Waveform Inversion)**
:   Um método iterativo de imageamento sísmico que atualiza um modelo de velocidade em subsuperfície ao longo de dezenas de iterações — frequentemente inspecionado como uma **Animação 4D**.

**Índice de geometria (`.idx`)**
:   Uma pequena tabela de consulta em cache criada uma vez para levantamentos SEG-Y 3D irregulares (levantamentos com traços ausentes ou contornos não retangulares) para que aberturas e cortes subsequentes sejam instantâneos.

**Inline**
:   Uma seção 2D vertical paralela à direção principal de aquisição.

**MDIO / Zarr**
:   Formatos modernos de armazenamento sísmico em blocos, nativos para nuvem, que permitem fatiamento rápido nos três eixos (Inline, Crossline e Seção de tempo) sobre S3, GCS, HTTP ou SSH.

**Ordem de bytes (Big-endian / Little-endian)**
:   A ordem na qual números de múltiplos bytes são armazenados em um arquivo SEG-Y. Arquivos SEG-Y tradicionais são **Big-endian**, enquanto o Seismic Unix e algumas exportações de PC gravam **Little-endian**. O Simple Seismic Viewer detecta isso automaticamente.

**Recorte por percentil assimétrico / simétrico (`Assim. %` / `Sim. %`)**
:   Seleção automática da faixa da escala de cores. Use **Sim. %** (centralizado em zero) para amplitudes de reflexão sísmica e **Assim. %** para propriedades estritamente positivas como velocidade ($V_p$) ou impedância.

**Seção de tempo (Seção Z / Time Slice)**
:   Uma fatia horizontal em planta através de um cubo sísmico 3D em um tempo duplo de trânsito (ms) ou profundidade constante.

**Volume Derivado**
:   Um volume virtual calculado na hora a partir de dois volumes carregados (como `Bruta (A - B)`, `Abs |A - B|` ou `RMS por traço`) sem gravar um novo arquivo em disco.
