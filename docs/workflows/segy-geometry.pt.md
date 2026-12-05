# Abrir um SEG-Y e corrigir sua geometria

Arquivos SEG-Y gerados por diferentes pacotes de processamento ou exportações de arquivo nem sempre gravam os números de **Inline** e **Crossline** nas posições de byte padrão da Rev 1 (`189` e `193`), e algumas ferramentas gravam arquivos **Little-endian** em vez do padrão **Big-endian**.

O Simple Seismic Viewer trata ambos automaticamente — e oferece controles de pré-visualização ao vivo quando um arquivo precisa de ajuste manual.

![Inspetor de Cabeçalhos e Estrutura](../assets/headers-structure.png)

## 1. Detecção automática (maioria dos arquivos)

Ao abrir uma pasta contendo arquivos SEG-Y:

1. **A ordem de bytes é detectada automaticamente** (Big-endian ou Little-endian), incluindo marcadores SEG-Y Rev 2 e verificações no cabeçalho binário. Arquivos Little-endian exibem um selo `LE` em **Objetos do projeto**.
2. **Os bytes padrão (`189 / 193`) são verificados primeiro.** Se eles formarem uma malha 3D regular, o volume abre imediatamente sem perguntas.
3. **Se os bytes padrão não formarem uma malha 3D**, o visualizador analisa uma amostra dos cabeçalhos de traço para verificar se outro par de bytes forma uma malha 3D consistente.
   - Quando uma correspondência confiável é encontrada, um banner azul aparece no topo do espaço de trabalho:
     > *`survey.sgy: Inline/crossline não encontrados nos bytes padrão (189/193). Malha 3D encontrada nos bytes 9 / 21 (est. 651 × 951).`*
   - Clique em **Usar estes** para reabrir o cubo imediatamente como um volume 3D, **Detalhes...** para inspecionar os valores antes, ou **Manter como está** se o arquivo for genuinamente uma linha 2D.

## 2. Definir bytes de cabeçalho manualmente (com pré-visualização ao vivo)

Se você sabe as posições exatas de byte pelo relatório de processamento ou cabeçalho EBCDIC (ou deseja verificá-las):

1. Clique no conjunto de dados em **Objetos do projeto** e depois clique no ícone **Cabeçalhos / Estrutura** (ícone de tabela) na barra esquerda.
2. Expanda **Geometria e ordem de bytes** abaixo do Cabeçalho textual EBCDIC.
3. Escolha **Ordem de bytes** (`Auto`, `Big-endian` ou `Little-endian`) se necessário.
4. Informe os valores base-1 de **Byte de Inline** e **Byte de Crossline** — ou clique em **Detectar automaticamente** para deixar o visualizador procurar novamente, ou **Padrão (189 / 193)** para restaurar os bytes padrão.
5. Expanda **Avançado (CDP X/Y, escalar, tamanho de inteiro)** se seu arquivo usar `int16` em vez de `int32`, ou armazenar **CDP X / CDP Y** ou **Escalar de coord.** em posições fora do padrão.
6. Confira a **pré-visualização ao vivo** logo abaixo dos campos:
   - Verde: **malha 3D regular** com contagens exatas de inline × crossline.
   - Âmbar: **malha 3D irregular** — o visualizador construirá um pequeno índice de geometria uma única vez e o armazenará em cache no disco.
   - Vermelho: **os valores parecem constantes ou incompatíveis** — ajuste os números de byte antes de aplicar.
7. Opcionalmente, marque **Usar para todos os arquivos SEG-Y nesta pasta** se todos os arquivos da entrega compartilharem o mesmo layout de cabeçalho.
8. Clique em **Aplicar e reabrir**.

## 3. Como as configurações são lembradas

As configurações são salvas automaticamente por pasta com a prioridade **arquivo → pasta → automático**:

- Uma configuração aplicada a um único arquivo é lembrada apenas para aquele arquivo.
- Marcar **Usar para todos os arquivos SEG-Y nesta pasta** aplica a configuração a todos os arquivos SEG-Y daquela pasta que não possuam sua própria substituição por arquivo.
- Não existe substituição global entre pastas não relacionadas, portanto levantamentos SEG-Y padrão em outros projetos nunca são afetados.
- Clique em **Redefinir para auto / padrão** a qualquer momento para limpar as configurações personalizadas de um arquivo.

## 4. Levantamentos irregulares e indexação

Se o seu levantamento 3D tiver traços ausentes, cantos mortos ou geometria de aquisição não retangular:

- Levantamentos pequenos e médios (até 50.000 traços) são indexados automaticamente ao abrir.
- Levantamentos irregulares maiores abrem imediatamente no modo **fallback 2D** para que você nunca fique esperando em uma rede lenta ou link de cluster. Para construir o índice 3D exato sob demanda, abra **Ferramentas → Cache e armazenamento...** e clique em **Gerar .idx** ao lado do volume. O índice é salvo no cache em disco local para que o levantamento abra instantaneamente na próxima vez.

## Se algo der errado

- **A seção parece embaralhada ou diagonal:** Inline e Crossline podem estar invertidos, ou um deles é um campo de 2 bytes (`int16`) em vez de 4 bytes (`int32`). Abra **Geometria e ordem de bytes → Avançado** e inspecione as primeiras 6 linhas na tabela de pré-visualização ao vivo.
- **As amplitudes dos traços parecem ruído aleatório ou picos enormes (`1e+38`):** O arquivo provavelmente é **Little-endian** (ou o código de formato de amostra no cabeçalho binário está errado). Tente alternar **Ordem de bytes** entre **Big-endian** e **Little-endian** em **Geometria e ordem de bytes**.
- **Meu levantamento tem múltiplos afastamentos (offsets) por bin Inline/Crossline (pré-empilhamento / 5D):** Abra **Filtros de cabeçalho** em **Objetos da janela** (ou em **Cabeçalhos / Estrutura**) para filtrar por `Afastamento` (`Offset`), `CDP` ou qualquer byte personalizado, ou mude o tratamento de duplicatas para **Empilhamento médio**.
