# Solução de problemas e FAQ

Respostas para as dúvidas mais comuns ao abrir arquivos SEG-Y, conectar-se a clusters HPC ou ler buckets em nuvem.

## Abertura de arquivos e geometria SEG-Y

### Meu SEG-Y 3D abriu como uma linha 2D ou parece embaralhado
Na maioria das vezes, seu arquivo armazena os números de **Inline** e **Crossline** fora dos bytes padrão da Rev 1 (`189` e `193`):

1. Verifique se aparece o banner azul de detecção automática no topo do espaço de trabalho — se aparecer, clique em **Usar estes**.
2. Caso contrário, abra **Cabeçalhos / Estrutura → Geometria e ordem de bytes**, clique em **Detectar automaticamente** ou informe os números de byte do seu cabeçalho EBCDIC / relatório de processamento e confira a pré-visualização ao vivo antes de clicar em **Aplicar e reabrir**.
3. Se o seu arquivo usa cabeçalhos de inline/crossline de 2 bytes (`int16`), expanda **Avançado** e mude o tipo de `int32` para `int16`.

Consulte [Abrir um SEG-Y e corrigir sua geometria](../workflows/segy-geometry.md).

### A imagem sísmica parece ruído aleatório ou tem amplitudes enormes (`1e+38`)
O arquivo é quase certamente **Little-endian** (ou possui um formato de amostra incomum). Abra **Cabeçalhos / Estrutura → Geometria e ordem de bytes** e alterne **Ordem de bytes** entre **Big-endian** e **Little-endian**.

### Ao abrir um SEG-Y irregular grande aparece "Irregular (fallback 2D)"
Para manter a abertura instantânea sobre links SSH e nuvem, o Simple Seismic Viewer indexa automaticamente apenas levantamentos irregulares de até 50.000 traços. Para cubos irregulares maiores, abra **Ferramentas → Cache e armazenamento...** e clique em **Gerar .idx** ao lado do volume. O índice é criado uma única vez e armazenado em cache localmente no disco.

### Por que o botão `3D` está indisponível para o meu conjunto de dados?
Linhas sísmicas 2D e gathers CDP únicos possuem apenas uma inline (`nx = 1`), portanto são exibidos no modo 2D. Se o seu arquivo for de fato um cubo 3D, verifique **Geometria e ordem de bytes** (veja acima).

### Posso abrir um único arquivo SEG-Y sem uma pasta?
O Simple Seismic Viewer abre **pastas de projeto** para poder salvar de forma organizada seus 15 espaços de trabalho, séries 4D e configurações de cabeçalho por arquivo. Coloque seu arquivo (ou um link simbólico para ele) em uma pasta e abra ou arraste essa pasta para a janela.

---

## SSH em HPC e armazenamento em nuvem

### O SSH continua pedindo minha senha ou código 2FA
Ative a multiplexação SSH (`ControlMaster auto` + `ControlPersist 10m`) no `~/.ssh/config` e abra uma sessão no terminal (`ssh -MNf mycluster`) antes de conectar pelo Simple Seismic Viewer. Veja [Visualizar dados em um cluster HPC](../workflows/hpc-cluster.md).

### S3 / Yandex Cloud retorna `403 Forbidden` ou `AccessDenied`
Suas credenciais precisam tanto de **`s3:ListBucket`** (para listar a pasta) quanto de **`s3:GetObject`** (para transmitir seções). Veja a política IAM mínima somente leitura em [Abrir dados do armazenamento em nuvem](../workflows/cloud-storage.md).

### S3 retorna `SignatureDoesNotMatch`
Verifique se a **Região** corresponde ao seu bucket (`ru-central1` para Yandex Object Storage) e se não há espaços extras no início ou no fim do Access Key ID ou da Chave secreta.

### Google Cloud Storage informa que as credenciais não foram encontradas
Execute `gcloud auth application-default login` na sua máquina para disponibilizar as Application Default Credentials (ADC), ou aponte o perfil do GCS para uma chave JSON de conta de serviço somente leitura.

### Navegar em arquivos locais no Lustre / NFS parece lento
Abra **Ferramentas → Cache e armazenamento...** e alterne **Backend de E/S local** de `Auto` para **`Pread`**.

---

## Instalação e desempenho

### O macOS diz "Simple Seismic Viewer não pode ser aberto porque o desenvolvedor não pôde ser verificado"
Clique com o botão direito em **Simple Seismic Viewer.app** em Aplicativos → **Abrir** → **Abrir**, ou execute `xattr -cr "/Applications/Simple Seismic Viewer.app"` uma vez no Terminal. Veja [Instalar](../get-started/install.md).

### O visualizador está usando muita RAM ou espaço em disco
Abra **Ferramentas → Cache e armazenamento...** (ou clique no indicador de cache no canto inferior direito da barra de status) para reduzir os limites de **Limite de RAM** ou **Limite de disco**, ou clique em **Limpar RAM** / **Limpar disco**.
