# Registro de alterações (Changelog)

Todas as alterações notáveis voltadas ao usuário, lançamentos e correções são acompanhados em [CHANGELOG.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/CHANGELOG.md) seguindo [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) e [Versionamento Semântico](https://semver.org/).

## Destaques recentes (Não lançado)

- **Leitura Inteligente de SEG-Y:** Detecção automática de Big-endian / Little-endian, decodificação completa dos formatos de amostra Rev 1 e Rev 2, Cabeçalhos Textuais Estendidos, posições configuráveis de bytes de cabeçalho com pré-visualização ao vivo, banner de detecção automática de geometria com um clique e persistência por arquivo / por pasta.
- **Modernização de UI/UX e Rebranding:** Renomeado para **Simple Seismic Viewer** com sistema unificado de ícones Phosphor, ícone personalizado de aplicativo *Stratified Subsurface Slice*, estados vazios limpos e documentação MkDocs Material em linha única.
- **SSH/SFTP em HPC e Armazenamento em Nuvem:** Central unificada de Conexões Remotas no estilo VS Code com `~/.ssh/config` (`ProxyJump`, `ControlMaster`, 2FA), S3 / Yandex Cloud / GCS / HTTPS, armazenamento de segredos no Chaveiro do sistema operacional e streaming de Zarr v2/v3 + MDIO v0/v1 (incluindo ZFP).
- **Animação 4D e Mesclagem de Múltiplas Camadas:** Controle deslizante de iterações 4D com monitoramento **Ao vivo** de pastas, mesclagem Cortina deslizante / Wiggle sobre Cor / Tabuleiro de xadrez / Alfa e volumes de Diferença / Norma calculados na hora.
