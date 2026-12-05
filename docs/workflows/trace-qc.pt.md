# QC rápido de traços: espectro, AGC, passa-banda e cabeçalhos

O Simple Seismic Viewer inclui ferramentas rápidas e não destrutivas de controle de qualidade (QC) para que você verifique o conteúdo de frequências, teste filtros, meça tempos de trânsito e distâncias e inspecione cabeçalhos de traço sem sair do visualizador.

## 1. Inspecionar um traço 1D e seu espectro de frequências

1. Em qualquer janela de visualização **2D**, **clique em um traço**.
2. Um painel **Traço 1D** abre ao lado da seção mostrando:
   - A forma de onda 1D bruta (amplitude vs tempo).
   - O **Espectro de amplitude FFT** e o **Espectro de fase** (em Hz).
3. Pressione ++esc++ (ou clique no botão fechar) para limpar o traço selecionado.

## 2. Testar filtros AGC e passa-banda Ormsby na hora

Os filtros são executados em memória nos dados exibidos — seus arquivos originais nunca são modificados:

- **AGC em seção 2D:** Abra **Objetos da janela** e ative **AGC** (com comprimento de janela configurável em ms) para equilibrar refletores profundos mais fracos em relação a chegadas rasas fortes.
- **DSP de traço 1D:** Dentro da janela **Traço 1D**, ative **AGC RMS**, aplique um **Filtro passa-banda Ormsby de fase zero (`f1`–`f2`–`f3`–`f4` Hz)** ou teste **reamostragem**, observando imediatamente como a forma de onda e o espectro FFT respondem.

## 3. Medir distâncias e tempos de trânsito com a Régua

1. Pressione ++r++ (ou clique em **Régua** em **Objetos da janela**) em uma janela de visualização 2D ativa.
2. Clique em dois pontos na seção sísmica para medir:
   - Distância horizontal em traços / coordenadas ($\Delta x$, em metros ou pés usando as coordenadas `CDP X / CDP Y` escaladas quando presentes).
   - Diferença vertical de tempo / profundidade ($\Delta t$ em ms).
   - Inclinação / velocidade aparente.
3. Pressione ++r++ novamente para sair do modo régua.

## 4. Plotar curvas de cabeçalho de traço acima da seção

1. Clique no ícone **Gráfico de cabeçalho** na barra da janela de visualização.
2. Em **Objetos da janela**, escolha qual cabeçalho de traço plotar no topo da seção 2D:
   - `Afastamento` (`Offset`), `CDP X`, `CDP Y`, `Elevação`, `Inline / Xline` ou `Seq. do traço`.

Isso facilita detectar afastamentos ausentes, saltos de coordenadas ou anomalias de estática diretamente acima da imagem sísmica.

## 5. Navegar por cabeçalhos EBCDIC, Binário e de Traço

Clique no ícone **Cabeçalhos / Estrutura** (ícone de tabela) na barra esquerda para abrir o inspetor completo:

![Inspetor de Cabeçalhos e Estrutura](../assets/headers-structure.png)

- **Coluna esquerda:** Cabeçalho textual EBCDIC, configurações de **Geometria e ordem de bytes**, resumo do Cabeçalho binário e **Filtros de cabeçalho** (para filtragem multi-cabeçalho 5D/pré-empilhamento e `Empilhamento médio`).
- **Coluna central:** Tabela paginada de **Cabeçalhos de traço** abrangendo centenas de milhares de traços. Digite o número de um traço em `#` para ir diretamente a qualquer traço.
- **Coluna direita:** Clique em qualquer linha da tabela de Cabeçalhos de traço para carregar e inspecionar os valores exatos de amostra daquele traço sob demanda.
- Arraste as divisórias verticais entre as colunas para redimensioná-las.

## Se algo der errado

- **A régua mostra contagem de traços em vez de metros:** Os cabeçalhos `CDP X / CDP Y` do arquivo podem estar zerados ou em bytes fora do padrão. Verifique **Cabeçalhos / Estrutura → Geometria e ordem de bytes → Avançado** para conferir onde `CDP X`, `CDP Y` e `Escalar de coord.` estão armazenados.
- **O eixo de frequências na FFT parece errado:** Verifique o **Intervalo de amostragem (µs)** no Cabeçalho binário em **Cabeçalhos / Estrutura**.
