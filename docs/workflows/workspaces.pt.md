# Organizar espaços de trabalho e visualizações vinculadas

Ao fazer QC de um levantamento real, você frequentemente precisa de várias visualizações abertas ao mesmo tempo — uma Inline, uma Crossline, uma Seção de tempo, um Recorte 3D e uma grade de comparação. O Simple Seismic Viewer oferece **15 espaços de trabalho persistentes** para cada pasta de projeto.

## 1. Alternar entre 15 espaços de trabalho independentes

- Clique nos números **`1`–`15`** na barra de ícones à esquerda.
- Cada espaço de trabalho tem sua própria cor indicadora, layout de grade (`N × M`), conjuntos de dados carregados, escalas de cores, recorte e posições de seção.
- Tudo é salvo automaticamente **por pasta** (local ou remota). Quando você reabrir uma pasta na semana seguinte, todos os 15 espaços de trabalho voltarão exatamente como você deixou.

## 2. Montar grades `N × M` personalizadas

1. Na barra superior do espaço de trabalho, defina **`Layout: Linhas × Colunas`** (até `20 × 20`).
2. Arraste as bordas entre os painéis para dar mais espaço a uma visualização — ou ajuste as dimensões exatas em pixels **`Jan: L × A`** para o painel ativo.
3. Se seus painéis forem maiores que a tela, barras de rolagem aparecerão automaticamente para que você possa navegar por um grande mural de visualizações.
4. Clique em **Ajustar** a qualquer momento para redefinir todos os painéis para proporções iguais dentro da janela.

## 3. Vincular janelas de visualização para moverem juntas

Clique no botão **Link** na barra de ferramentas de duas ou mais janelas para sincronizá-las:

- Avançar **Inline**, **Crossline** ou **Seção Z** atualiza todos os painéis vinculados juntos.
- **Deslocamento (pan) e zoom** permanecem travados entre seções 2D vinculadas.
- **Órbita e zoom da câmera 3D** permanecem sincronizados entre cubos 3D vinculados.
- **Reprodução de animação 4D** permanece em sincronia entre painéis vinculados.

!!! tip "Layout de QC recomendado com 4 painéis (`2 × 2`)"
    - Superior esquerdo: **Inline** (2D, Vinculado)
    - Superior direito: **Crossline** (2D, Vinculado)
    - Inferior esquerdo: **Seção Z** (2D, Vinculado)
    - Inferior direito: **Recorte 3D** (3D, Vinculado)

    Salve isso no **Espaço de trabalho 1** e mantenha o **Espaço de trabalho 2** como uma grade de comparação `1 × 2`!
