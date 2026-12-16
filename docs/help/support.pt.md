# Obter ajuda e relatar um bug

Encontrou um bug, um arquivo SEG-Y que não abre como esperado ou um recurso que gostaria de ver? Abra uma issue no [Rastreador de Issues](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/issues).

## O que incluir em um relato de bug

Quanto mais contexto você fornecer, mais rápido poderemos reproduzir e corrigir o problema:

1. **Sistema operacional e versão** (por exemplo, macOS 15 Apple Silicon, Windows 11, Ubuntu 24.04).
2. **Formato do conjunto de dados e tamanho aproximado** (SEG-Y / Zarr / MDIO, ex.: `12 GB SEG-Y, 3D`).
3. **Onde os dados estão armazenados** (SSD local, Lustre/NFS, SSH/SFTP, S3, Yandex Cloud, GCS ou HTTPS).
4. **Detalhes do cabeçalho (para problemas de SEG-Y):** Uma captura de tela da tela **Cabeçalhos / Estrutura** (mostrando o Cabeçalho binário, **Geometria e ordem de bytes** e as primeiras linhas dos Cabeçalhos de traço) — sem compartilhar amplitudes sísmicas proprietárias.
5. **Passos exatos para reproduzir** e a mensagem exibida na barra de status inferior.

## Problemas de segurança

Se você descobrir uma vulnerabilidade de segurança (por exemplo, relacionada ao tratamento de credenciais ou análise de comandos SSH), siga as instruções em [SECURITY.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/SECURITY.md).
