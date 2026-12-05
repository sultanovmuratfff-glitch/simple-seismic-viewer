# Compilar a partir do código-fonte

O Simple Seismic Viewer é um workspace Cargo padrão (Rust edição 2021).

## Pré-requisitos

- **Toolchain Rust:** Instale via [rustup](https://rustup.rs/) (Rust estável 1.85+ recomendado).
- **Ferramentas de compilação C/C++** (necessárias para o codec de compressão `zfp` dentro do `zarrs`):
  - **macOS:** `xcode-select --install` e `cmake` (`brew install cmake`)
  - **Linux (Debian/Ubuntu):** `sudo apt install build-essential cmake pkg-config libgtk-3-dev libsecret-1-dev`
  - **Windows:** Visual Studio Build Tools (carga de trabalho C++) + `cmake`

## Compilar e executar

```bash
cargo build --release --locked
cargo run --release
```

## Comandos de verificação

Execute todas as verificações antes de enviar um Pull Request:

```bash
cargo check
cargo test
cargo clippy --all-targets
```

## Visualizar a documentação localmente

A documentação é construída com **MkDocs Material**. O script auxiliar configura automaticamente um ambiente isolado `.venv-docs` e serve na porta `4400`:

```bash
make docs-serve
# ou:
./scripts/serve-docs.sh
```

Para executar uma verificação estrita de build (falha em links quebrados ou erros de navegação):

```bash
make docs-build
```

## Migrando do `ViscopuppyViewer`

Se você executou anteriormente builds legados do `ViscopuppyViewer`, o Simple Seismic Viewer realiza automaticamente uma migração única e não destrutiva de `config_v2.txt`, `profiles.json`, cache em disco e segredos do Chaveiro do sistema operacional na primeira execução.
