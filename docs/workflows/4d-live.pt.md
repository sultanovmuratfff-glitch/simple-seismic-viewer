# Acompanhar iterações FWI / RTM ao vivo (4D)

Ao executar **Inversão de Forma de Onda Completa (FWI)**, iterações de **RTM** ou monitoramento **4D time-lapse** de reservatórios, é comum ter dezenas de cubos 3D (`vp_iter_000.sgy`, `vp_iter_001.sgy`, ...) em uma pasta local ou no cluster. O Simple Seismic Viewer transforma esses volumes em uma animação 4D fluida — e pode monitorar a pasta ao vivo enquanto o cluster grava novas iterações.

![Animação Sísmica 4D de 60 Iterações em Visualização de Recorte 3D](../assets/4d-animation.gif)

## 1. Montar uma série de animação 4D

1. Abra a pasta local ou remota que contém seus cubos de iteração (por exemplo, via [SSH no seu cluster HPC](hpc-cluster.md)).
2. Escolha **Ferramentas → Animação 4D...** para abrir o construtor de **Animação 4D**.
3. Dê um nome à série (como `Atualizações de Velocidade FWI`), filtre/selecione seus cubos de iteração em ordem e clique em **Salvar**.
4. A série aparece em **Animações 4D** em **Objetos do projeto**. Arraste-a para qualquer janela de visualização 2D ou 3D.

!!! tip "Nomenclatura consistente economiza tempo"
    Nomes de arquivo preenchidos com zeros à esquerda, como `vp_iter_000.sgy`, `vp_iter_001.sgy`, ..., `vp_iter_059.sgy`, são ordenados automaticamente na ordem numérica exata.

## 2. Percorrer, reproduzir e travar a escala de cores

Assim que uma série 4D é carregada em uma janela de visualização, o **Controle de reprodução 4D** aparece na parte inferior do painel:

- Clique em **Reproduzir / Pausar** ou arraste o controle deslizante de quadros para avançar pelas iterações em 2D ou 3D (incluindo o modo **Recorte 3D**).
- Ajuste **FPS** e ative **Repetir** conforme necessário.
- Ative **Recorte travado** (**Clip Locked**) para que a escala de cores permaneça fixa em todos os quadros — isso garante que você veja a evolução real de velocidade ou amplitude em vez do reescalonamento automático por quadro.
- Coloque duas janelas lado a lado (`Layout: 1 × 2`), ative **Link** e assista a uma Inline 2D e um Recorte 3D animarem em sincronia.

## 3. Acompanhar um job em execução no cluster no modo Ao vivo

1. Ative **Ao vivo** (**Live**) no controle de reprodução 4D.
2. A cada poucos segundos, o Simple Seismic Viewer verifica a pasta (local ou remota SSH/Nuvem) em busca de arquivos recém-gravados ou atualizados correspondentes à sua série e anexa automaticamente novas iterações conforme elas chegam.
3. Como apenas a seção visível de cada quadro é lida, você pode monitorar uma execução FWI de vários terabytes a partir do seu notebook sem desacelerar o cluster.

## Se algo der errado

- **O brilho dos quadros salta de uma iteração para outra:** Ative **Recorte travado** no controle 4D ou defina um intervalo **Manual** `[Mín, Máx]` em **Objetos da janela**.
- **Novas iterações não aparecem no modo Ao vivo:** Certifique-se de que o job do cluster terminou de gravar e fechar o arquivo (arquivos parciais ainda em escrita podem ter cabeçalhos incompletos até serem gravados no disco). Clique no ícone de atualizar em **Objetos do projeto** para forçar uma nova varredura imediata.
