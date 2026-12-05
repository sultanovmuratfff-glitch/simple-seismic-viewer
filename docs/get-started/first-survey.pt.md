# Seu primeiro levantamento em 5 minutos

Este guia rápido leva você desde abrir uma pasta de dados sísmicos até navegar por seções em 2D, girar um cubo 3D e analisar o espectro de um traço.

## 1. Prepare um levantamento de exemplo

Você pode usar qualquer pasta no seu computador que contenha um ou mais conjuntos de dados `.sgy` / `.segy`, Zarr ou MDIO.

Se você não tiver um levantamento à mão, o levantamento sísmico 3D aberto **Netherlands Offshore F3 Block** (fornecido pela dGB Earth Sciences / NLOG sob licença CC BY-SA) é um conjunto de dados ideal para testes:

- Baixe o volume 3D SEG-Y do F3 em [TerraNubis (F3 Demo)](https://terranubis.com/datainfo/F3-Demo-2023) e coloque-o em uma pasta como `~/Seismic/F3_Netherlands/`.

## 2. Abra a pasta do projeto

O Simple Seismic Viewer trabalha com **pastas de projeto** em vez de arquivos isolados — cada conjunto de dados dentro da pasta aparece na barra lateral **Objetos do projeto**, e seus layouts de espaço de trabalho são salvos automaticamente por pasta.

=== "macOS"
    Pressione ++cmd+o++ ou escolha **Arquivo → Abrir pasta local...** (ou arraste a pasta do Finder para a janela).

=== "Windows"
    Pressione ++ctrl+o++ ou escolha **Arquivo → Abrir pasta local...** (ou arraste a pasta do Explorador de Arquivos para a janela).

=== "Linux"
    Pressione ++ctrl+o++ ou escolha **Arquivo → Abrir pasta local...** (ou arraste a pasta do seu gerenciador de arquivos para a janela).

![Exploração Sísmica 2D](../assets/2d-exploration.png)

## 3. Exiba uma seção 2D e navegue pelas fatias

1. Arraste seu levantamento 3D de **Objetos do projeto** à esquerda para a janela de visualização principal.
2. Use a barra de ferramentas da janela de visualização na parte superior do painel:
   - Alterne entre **Inline**, **Crossline**, **Seção Z** (Time Slice) e **Corte arbitrário**.
   - Clique em `<` / `>` para avançar ou retroceder seções, ou altere o passo ao lado das setas.
   - Ative **1:1** para travar a proporção real ou clique no ícone de paleta para exibir a **Barra de cores**.
3. Arraste sobre a seção para mover (pan) e use a roda do mouse ou o gesto de pinça no trackpad para aplicar zoom.

!!! tip "Seu cubo apareceu embaralhado ou abriu como uma linha 2D?"
    Algumas exportações SEG-Y armazenam números de inline e crossline em bytes de cabeçalho fora do padrão. Se o Simple Seismic Viewer detectar uma malha 3D em outra posição de byte, um banner azul aparecerá no topo do espaço de trabalho — clique em **Usar estes** para corrigir com um clique. Veja [Abrir um SEG-Y e corrigir sua geometria](../workflows/segy-geometry.md).

## 4. Alterne para um cubo 3D interativo

1. Clique no botão **`2D` / `3D`** no canto superior direito da barra da janela de visualização.
2. Arraste para orbitar o cubo 3D e role/faça pinça para aplicar zoom.
3. Abra **Objetos da janela** (o ícone de lista no canto superior esquerdo da janela) para alternar planos individuais de **Inline**, **Crossline** e **Z**, ativar o modo **Recorte 3D** (Cutaway) ou cortar ao longo de um **Plano de corte** arbitrário.

![Visualização de Cubo 3D](../assets/3d-cube.png)

## 5. Inspecione um traço individual e seu espectro

1. Volte para **2D** e clique em qualquer ponto da seção sísmica.
2. Um painel **Traço 1D** será aberto mostrando a forma de onda exata naquela posição ao lado de seu espectro **FFT (Amp. e Fase)**.
3. Experimente ativar **AGC** ou ajustar os cortes do **Filtro passa-banda (`f1`–`f4`)** para testar um filtro na hora.
4. Pressione ++esc++ quando quiser fechar o inspetor de traço 1D.

## Para onde ir agora

- Faça um [Tour pela interface](interface-tour.md) de 2 minutos para saber onde fica cada controle.
- Conecte-se ao seu cluster em [Visualizar dados em um cluster HPC](../workflows/hpc-cluster.md).
- Compare duas rodadas de processamento lado a lado em [Comparar duas rodadas de processamento](../workflows/compare-runs.md).
