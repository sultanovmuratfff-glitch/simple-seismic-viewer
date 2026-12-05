# Abrir dados do armazenamento em nuvem

O Simple Seismic Viewer transmite levantamentos SEG-Y, Zarr e MDIO diretamente do **Amazon S3**, **Yandex Object Storage**, **MinIO / servidores compatíveis com S3**, **Google Cloud Storage** e buckets **HTTPS** — sem baixar os conjuntos de dados completos para o seu notebook.

Abra **Conexões Remotas** via **Arquivo → Conectar a remoto...** (++cmd+shift+o++ no macOS, ++ctrl+shift+o++ no Windows/Linux) ou clique no indicador **Remoto** no canto inferior esquerdo da barra de status.

![Central de Conexões Remotas](../assets/remote-palette.png)

## Conectar por provedor

=== "Amazon S3"

    1. Selecione **S3 / Compatível com S3**.
    2. Informe o caminho do bucket, ex.: `s3://my-seismic-bucket/north_sea/`.
    3. Defina a **Região** (por exemplo `eu-west-1` ou `us-east-1`). Deixe **URL do endpoint** em branco para o AWS S3 padrão.
    4. Credenciais:
       - Deixe **Access Key ID** e **Chave secreta** em branco para usar automaticamente seu `~/.aws/credentials` existente ou variáveis de ambiente (`AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`), **ou**
       - Informe as chaves diretamente — os segredos são armazenados com segurança no **Chaveiro do sistema operacional** (macOS Keychain, Gerenciador de Credenciais do Windows, Linux Secret Service), nunca em texto puro.
    5. Clique em **Explorar pastas...** para inspecionar o prefixo do bucket ou clique em **Conectar**.

    !!! tip "Política IAM mínima somente leitura para AWS S3"
        O Simple Seismic Viewer apenas lê dados e nunca modifica objetos no seu bucket. Conceda o menor escopo somente leitura possível:
        ```json
        {
          "Version": "2012-10-17",
          "Statement": [
            {
              "Effect": "Allow",
              "Action": ["s3:ListBucket"],
              "Resource": "arn:aws:s3:::my-seismic-bucket",
              "Condition": { "StringLike": { "s3:prefix": ["north_sea/*"] } }
            },
            {
              "Effect": "Allow",
              "Action": ["s3:GetObject"],
              "Resource": "arn:aws:s3:::my-seismic-bucket/north_sea/*"
            }
          ]
        }
        ```

=== "Yandex Cloud"

    1. Selecione **S3 / Compatível com S3**.
    2. Informe a URI do bucket: `s3://my-bucket/surveys/`.
    3. Defina **URL do endpoint** como `https://storage.yandexcloud.net` e **Região** como `ru-central1`.
    4. Crie uma chave de acesso estática para uma conta de serviço com o papel `storage.viewer` (somente leitura) no console do Yandex Cloud e informe o **Access Key ID** e a **Chave secreta** (salvos no Chaveiro do sistema operacional).
    5. Clique em **Explorar pastas...** ou **Conectar**.

=== "MinIO / S3 auto-hospedado"

    1. Selecione **S3 / Compatível com S3**.
    2. Informe `s3://my-bucket/prefix/` e a **URL do endpoint** do seu servidor (por exemplo `http://10.0.0.15:9000` ou `https://s3.internal.company.com`).
    3. URLs estilo caminho (path-style) são selecionadas automaticamente para endpoints IP/localhost; ative **S3 virtual-hosted** apenas se o seu servidor usar subdomínios para buckets.
    4. Informe sua chave de acesso e chave secreta e clique em **Conectar**.

=== "Google Cloud Storage (GCS)"

    1. Selecione **Google Cloud Storage (GCS)**.
    2. Informe a URI do bucket: `gs://my-seismic-bucket/surveys/`.
    3. Autenticação:
       - Deixe o campo de conta de serviço em branco para usar **Application Default Credentials (ADC)** do comando `gcloud auth application-default login`, **ou**
       - Aponte para uma chave JSON de conta de serviço somente leitura (`roles/storage.objectViewer`).
    4. Clique em **Explorar pastas...** ou **Conectar**.

=== "HTTPS (Público / Pré-assinado)"

    1. Selecione **HTTP(S)**.
    2. Informe a URL base de um diretório ou repositório Zarr/MDIO (ex.: `https://data.example.org/seismic/f3.zarr/`).
    3. Clique em **Conectar**.

## Perfis salvos e persistência de espaços de trabalho

- Clique em **Salvar perfil** para guardar uma conexão em **Conexões Remotas**. Você pode reconectar depois usando ++up++ / ++down++ e ++enter++.
- Cada pasta remota recebe seu próprio conjunto salvo de **15 espaços de trabalho**, exatamente como uma pasta local.

## Se algo der errado

- **`403 Forbidden` ou `AccessDenied`:** Confirme se sua política IAM inclui tanto `ListBucket` (para descobrir arquivos na pasta) quanto `GetObject` (para ler seções).
- **`SignatureDoesNotMatch` no S3 / Yandex Cloud:** Verifique novamente se a **Região** corresponde ao bucket (`ru-central1` para Yandex Cloud) e se não há espaços extras na chave secreta.
- **Seções de tempo lentas em SEG-Y na nuvem:** O formato SEG-Y armazena traços sequencialmente, portanto uma seção de tempo exige ler pequenos trechos de muitos traços. Para exploração interativa na nuvem nos 3 eixos (Inline, Crossline e Seção de tempo), repositórios **Zarr** ou **MDIO** são significativamente mais rápidos.
