# Tour pela interface

O Simple Seismic Viewer é organizado em cinco áreas limpas para que você mantenha múltiplas visualizações, cabeçalhos e conexões remotas sempre à mão sem poluição visual.

![Espaço de Trabalho do Simple Seismic Viewer](../assets/2d-exploration.png)

## 1. Barra de ícones à esquerda

A faixa estreita na extremidade esquerda permite alternar contextos com um clique:

- **Espaços de trabalho `1`–`15`**: Quinze espaços de trabalho independentes, identificados por cores, lembrados automaticamente para cada pasta de projeto. Use o Espaço de trabalho 1 para navegação 3D geral, o Espaço de trabalho 2 para comparações de QC, o Espaço de trabalho 3 para animações 4D e assim por diante.
- **Cabeçalhos / Estrutura** *(ícone de tabela)*: Alterna a área principal para inspecionar cabeçalhos textuais/binários/de traço SEG-Y, corrigir posições de bytes de geometria ou explorar a hierarquia e atributos de Zarr/MDIO.
- **Alternar Objetos do projeto** *(ícone de barra lateral)*: Mostra ou oculta a barra lateral Objetos do projeto (++cmd+backslash++ no macOS, ++ctrl+backslash++ no Windows/Linux ou ++shift+f11++).
- **Configurações** *(ícone de engrenagem na parte inferior)*: Abre as configurações de **Cache e armazenamento / E/S de rede**.

## 2. Barra lateral Objetos do projeto

Lista todos os conjuntos de dados descobertos na pasta local ou remota atual, agrupados em **Animações 4D**, **SEG-Y**, **Zarr / MDIO** e volumes **Derivados**:

- **Clique** em um conjunto de dados para selecioná-lo na visualização **Cabeçalhos / Estrutura**.
- **Arraste** qualquer conjunto de dados ou animação 4D para qualquer janela de visualização para exibi-lo ou sobrepô-lo.
- Pequenos selos ao lado de um nome SEG-Y indicam configurações especiais de leitura (por exemplo, `LE` para Little-endian ou `9/21` para bytes personalizados de inline/crossline).
- Links simbólicos dentro de pastas locais são seguidos automaticamente e marcados com um ícone de link.

## 3. Barra do espaço de trabalho e grade (`Layout: N × M`)

Na parte superior do espaço de trabalho:

- Defina qualquer grade **`N × M`** de janelas de visualização (por exemplo, `1 × 2` para comparação lado a lado ou `2 × 2` para Inline / Crossline / Seção de tempo / 3D).
- Arraste a divisória entre os painéis para redimensioná-los ou clique em **Ajustar** para restaurar proporções iguais.
- Ative **Link** em janelas individuais para sincronizar índices de seção, zoom, deslocamento (pan), orientação da câmera 3D e reprodução de quadros 4D.

## 4. Barra da janela de visualização e Objetos da janela

Cada janela de visualização possui sua própria barra de cabeçalho compacta:

- **Objetos da janela** *(ícone de lista)*: Abre a gaveta de controles do painel onde você ajusta **Ganho**, **Recorte** (`Sim. %`, `Assim. %`, `Manual`), **Escala de cores**, **Cor / Wiggle / Polaridade**, **Mesclagem de camadas**, **Filtros de cabeçalho** e visibilidade dos planos do **Cubo 3D**.
- **Eixo da seção e controles de passo**: Escolha **Inline**, **Crossline**, **Seção Z** ou **Corte arbitrário**, avance/retroceda com `<` / `>` e defina o incremento do passo.
- **Alongamento e `1:1`**: Ajuste o alongamento horizontal (`L:`) e vertical (`A:`) de forma independente, clique em **Redefinir** ou trave a proporção real **`1:1`**.
- **Sobreposições**: Alterne **Barra de cores**, **Linhas Z** (linhas de grade), **Gráfico de cabeçalho** (afastamento/offset, CDP X, elevação etc.) e o modo **`2D` / `3D`**.

## 5. Barra de status inferior

- **Esquerda — Indicador Remoto**: Mostra se você está navegando em uma pasta local ou em um local remoto SSH/Nuvem. Clique a qualquer momento para abrir **Conexões Remotas** (++cmd+shift+o++ / ++ctrl+shift+o++).
- **Meio — Mensagem de status**: Informa a última ação ou qualquer aviso (passe o mouse para ler caminhos ou mensagens longas).
- **Direita — Indicador de Cache e Rede**: Mostra a taxa de transferência de rede em tempo real, transferências ativas e uso do cache em memória/disco. Clique nele para abrir as configurações de **Cache e armazenamento**.
