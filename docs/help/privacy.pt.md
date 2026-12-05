# Privacidade e segurança de dados

Dados sísmicos são frequentemente proprietários e confidenciais. O Simple Seismic Viewer foi projetado para manter seus dados seguros e sob seu controle.

## Acesso somente leitura aos seus dados sísmicos

- **Seus arquivos originais nunca são modificados.** O Simple Seismic Viewer abre conjuntos de dados locais, SSH, S3, GCS e HTTP estritamente para leitura.
- Quaisquer alterações de exibição — escalas de cores, recorte, AGC, filtros passa-banda, volumes derivados de Diferença/Norma e até mesmo **Aplicar alterações de cabeçalho** em *Cabeçalhos / Estrutura* — existem apenas em memória durante a sua sessão e nunca são gravadas de volta nos seus arquivos `.sgy`, Zarr ou MDIO.

## Sem telemetria, sem intermediários em nuvem

- O Simple Seismic Viewer possui **zero analytics, zero telemetria e zero comunicação em segundo plano**.
- Todas as conexões remotas (SSH/SFTP, S3, Yandex Cloud, GCS, HTTPS) vão **diretamente** da sua máquina para o seu cluster ou bucket de armazenamento — nada passa por proxy de serviços de terceiros.

## Como as credenciais são armazenadas

- **SSH:** Usa o cliente `ssh` padrão do seu sistema, `~/.ssh/config` e `ssh-agent`. O Simple Seismic Viewer nunca copia nem armazena suas chaves privadas SSH.
- **S3 / Yandex Cloud / GCS:** Metadados de conexão (URI do bucket, região, endpoint, nome do perfil) são salvos em `profiles.json`. **Chaves secretas e tokens nunca são gravados em arquivos de texto puro** — eles são armazenados no cofre nativo do seu sistema operacional:
  - **macOS:** Chaveiro (macOS Keychain)
  - **Windows:** Gerenciador de Credenciais do Windows
  - **Linux:** Secret Service (GNOME Keyring / KWallet)

## O que é armazenado no cache local

- O **cache em disco** guarda índices de geometria (`.idx`) e blocos remotos lidos recentemente para que revisitar seções seja instantâneo.
- Se você trabalha em uma estação compartilhada ou precisa remover blocos em cache de um levantamento confidencial, abra **Ferramentas → Cache e armazenamento...** e clique em **Limpar disco** (ou exclua o diretório de cache listado em [Configurações](../reference/settings.md)).
