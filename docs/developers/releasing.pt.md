# Lista de verificação para lançamento no GitHub

Este projeto atualmente utiliza Gitea local durante o desenvolvimento ativo. Ao publicar publicamente no GitHub + GitHub Pages, complete a lista de verificação abaixo:

## 1. Criar repositório público no GitHub

- Crie `https://github.com/<github-user>/simple-seismic-viewer` (Licença MIT).
- Adicione tópicos ao repositório: `seismic`, `segy`, `geophysics`, `hpc`, `rust`, `zarr`, `mdio`, `visualization`.
- Envie uma imagem **Social Preview** de 1280×640 em **Settings → General → Social preview**.

## 2. Atualizar os 4 locais de URL

1. **`mkdocs.yml`** (topo do arquivo):
   - `site_url: https://<github-user>.github.io/simple-seismic-viewer/`
   - `repo_name: <github-user>/simple-seismic-viewer`
   - `repo_url: https://github.com/<github-user>/simple-seismic-viewer`
   - `edit_uri: edit/main/docs/`
2. **`src/app.rs`**: atualize `pub const DOCS_URL` para `https://<github-user>.github.io/simple-seismic-viewer/`.
3. **`Cargo.toml`**: atualize `repository` e adicione `homepage` e `documentation`.
4. **Links na documentação e README**: substitua `https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer` em `README.md`, `docs/get-started/install.md`, `docs/help/support.md` e `docs/developers/changelog.md` pela URL pública do GitHub, e adicione badges de CI / Release / Docs ao `README.md`.

## 3. Ativar GitHub Pages e publicar o primeiro lançamento

- Em **Settings → Pages** do GitHub, defina **Source** como **GitHub Actions** (`.github/workflows/docs.yml` já está configurado para o MkDocs Material).
- Envie `main` e crie a tag `v0.3.0` para acionar `.github/workflows/release.yml` (macOS `.dmg`, Linux `.tar.gz`, Windows `.zip`).

## 4. Extras acadêmicos e de portfólio (opcional)

- Adicione `CITATION.cff` e conecte o repositório ao **Zenodo** para obter um badge DOI permanente.
- Adicione uma página **Benchmarks** com números reproduzíveis de tempo até a primeira inline e pico de RAM (SSD local vs S3 vs SSH bastion).
- Grave um vídeo demonstrativo de 60–90 segundos para o README / LinkedIn / currículo.
