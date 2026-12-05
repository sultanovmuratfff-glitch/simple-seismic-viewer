---
hide:
  - navigation
  - toc
---

<div class="ssv-hero" markdown>

![Simple Seismic Viewer](assets/logo-badge.png){ width="84" }

# Simple Seismic Viewer

<p class="ssv-tagline">
Abra, explore e compare <strong>levantamentos sísmicos 2D, 3D e 4D</strong> em segundos — no seu notebook, no seu cluster HPC ou no armazenamento em nuvem.
</p>

<div class="ssv-hero-actions" markdown>
[Baixar e Instalar](get-started/install.md){ .md-button .md-button--primary }
[Seu primeiro levantamento em 5 minutos](get-started/first-survey.md){ .md-button }
</div>

![Exploração de Cubo 3D no Simple Seismic Viewer](assets/3d-cube.png)

</div>

<div class="grid cards" markdown>

-   :material-flash-outline:{ .lg .middle } **Grandes volumes, sem espera**

    ---

    Abra levantamentos de 100 GB+ imediatamente. Apenas a seção que você está visualizando é lida do disco ou da rede.

    [:octicons-arrow-right-24: Formatos suportados](reference/formats-segy.md)

-   :material-server-network:{ .lg .middle } **Seu cluster e sua nuvem, sem cópias**

    ---

    Navegue por levantamentos diretamente no seu cluster HPC ou no armazenamento em nuvem sem baixar terabytes para o seu notebook.

    [:octicons-arrow-right-24: Visualizar dados em um cluster HPC](workflows/hpc-cluster.md)

-   :material-layers-triple-outline:{ .lg .middle } **Compare, anime e faça QC em segundos**

    ---

    Deslize a cortina entre duas rodadas de processamento, acompanhe iterações de FWI/RTM evoluindo em 4D e inspecione a forma de onda e o espectro de qualquer traço.

    [:octicons-arrow-right-24: Comparar duas rodadas](workflows/compare-runs.md)

</div>

## Feito para

- **Geofísicos de processamento** conferindo migrações, testes de atenuação de ruído e geometria de levantamentos diretamente no cluster.
- **Pesquisadores de imageamento e FWI** acompanhando atualizações de velocidade e campos de onda evoluindo ao longo das iterações em 4D.
- **Intérpretes** realizando QC rápido de entregas SEG-Y antes de carregá-las em uma suíte completa de interpretação.
- **Estudantes e educadores** explorando levantamentos sísmicos abertos no macOS, Windows ou Linux.

## Compatível com

- **Formatos sísmicos:** SEG-Y, Zarr e MDIO — veja [Formatos e bytes de cabeçalho SEG-Y](reference/formats-segy.md)
- **Armazenamento local e compartilhado:** discos de notebook, SSDs externos e sistemas de arquivos de cluster (Lustre, NFS)
- **Clusters remotos:** acesso direto via SSH / SFTP — veja [Visualizar dados em um cluster HPC](workflows/hpc-cluster.md)
- **Armazenamento em nuvem:** Amazon S3, Yandex Cloud, Google Cloud Storage e HTTPS — veja [Abrir dados do armazenamento em nuvem](workflows/cloud-storage.md)
