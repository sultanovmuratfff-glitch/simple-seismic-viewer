# Comparar duas rodadas de processamento

Seja comparando **PSTM vs PSDM**, verificando **antes e depois da atenuação de ruído** ou inspecionando um **modelo de velocidade sobreposto a uma imagem sísmica**, o Simple Seismic Viewer oferece três maneiras rápidas de comparar conjuntos de dados: painéis vinculados lado a lado, mesclagem de camadas no mesmo painel e volumes de Diferença / Norma calculados na hora.

![Espaço de Trabalho de Comparação Vinculada Lado a Lado](../assets/compare-runs.png)

## Opção 1 — Visualização vinculada lado a lado

1. Na barra superior do espaço de trabalho, defina **`Layout: 1 × 2`**.
2. Arraste a Rodada A (por exemplo `pstm_stack.sgy`) para a Janela `#1`, e a Rodada B (`psdm_stack.sgy`) para a Janela `#2`.
3. Clique no botão **Link** na barra superior direita de ambas as janelas.
4. Agora avançar seções, mover (pan), dar zoom ou orbitar em 3D movimenta ambas as janelas juntas.

## Opção 2 — Sobrepor e deslizar dentro de uma janela

1. Arraste **ambas** as Rodadas A e B para a **mesma** janela de visualização.
2. Abra **Objetos da janela** (o ícone de lista no canto superior esquerdo da janela).
3. Ajuste cada camada de forma independente — por exemplo, aplique uma escala de cores sequencial (**Turbo** ou **Viridis**) com recorte **Assim. %** a um modelo de velocidade, e mantenha a imagem sísmica em **Tons de cinza** ou **Vermelho-Branco-Azul** com recorte **Sim. %**.
4. Escolha um modo de **Mesclagem de camadas**:

| Modo de mesclagem | Melhor para |
| :--- | :--- |
| **Cortina deslizante** | Arrastar uma divisória vertical ou horizontal de um lado para o outro na seção para comparar diretamente antes/depois do processamento. |
| **Wiggle / Cor** | Exibir traços wiggle sísmicos sobre um atributo colorido, modelo de velocidade ou cubo de impedância. |
| **Alfa** | Mesclagem suave por transparência entre dois cubos (excelente para velocidade sobreposta à refletividade). |
| **Tabuleiro de xadrez** | Quadrantes alternados do Dado A e do Dado B para conferir o alinhamento dos refletores em toda a seção. |
| **Intercalado** | Blocos alternados de traços de A e B para identificar deslocamentos sutis de fase ou tempo. |

## Opção 3 — Calcular um volume instantâneo de Diferença ou Norma

Quando mudanças sutis são difíceis de notar a olho nu, calcule um volume virtual de diferença — **nada é gravado em disco**, e cada seção é calculada na hora:

1. Escolha **Ferramentas → Diferença / Norma...**.
2. Selecione **Objeto A** e **Objeto B** (ambos devem ter as mesmas dimensões de malha).
3. Escolha uma métrica:
   - **`Bruta (A - B)`** — diferença de amplitude com sinal (mostra sinal residual e polaridade).
   - **`Abs |A - B|`** — magnitude absoluta da mudança.
   - **`L1 por traço`** / **`L2 por traço`** / **`RMS por traço`** — normas de desajuste (misfit) por traço para QC quantitativo rápido.
4. Dê um nome ao volume derivado e clique em **Calcular e adicionar**. Ele aparece em **Derivado** em **Objetos do projeto** — arraste-o para qualquer janela 2D ou 3D como um conjunto de dados normal.

!!! tip "Trave a escala de cores para comparações justas"
    Em **Objetos da janela**, mude o recorte de `Sim. %` para **`Manual`** e informe o mesmo intervalo `[Mín, Máx]` em ambas as janelas (ou no volume de Diferença) para que alterações de amplitude não sejam mascaradas pelo reescalonamento automático por seção.

## Se algo der errado

- **"Dimension mismatch" ao criar um volume de Diferença:** Ambos os conjuntos de dados devem ter o mesmo número de inlines, crosslines e amostras por traço. Verifique as dimensões de cada conjunto de dados em **Cabeçalhos / Estrutura**.
- **Duas camadas parecem desalinhadas na Cortina deslizante:** Verifique se ambos os arquivos têm a mesma numeração de inline/crossline e o mesmo tempo inicial (`t0`).
