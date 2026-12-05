# Contribuindo e escrevendo documentação

Contribuições — correções de bugs, melhorias nos formatos SEG-Y / Zarr, refinamentos de interface e atualizações de documentação — são muito bem-vindas.

## Fluxo de trabalho de código

1. Faça um fork do repositório e crie uma branch de recurso a partir de `main`:
   ```bash
   git checkout -b feat/minha-alteracao
   ```
2. Siga a formatação padrão `rustfmt` e as regras do `.editorconfig`.
3. Mantenha código específico de plataforma protegido por `#[cfg(target_os = "...")]` para que os builds de macOS, Linux e Windows continuem passando.
4. Execute todas as verificações automatizadas antes de abrir um Pull Request:
   ```bash
   cargo fmt --check
   cargo check
   cargo test
   cargo clippy --all-targets
   ```
5. **Nunca faça commit** de grandes conjuntos de dados sísmicos (`.sgy`, `.segy`, `.zarr`, `.mdio`), caches `.idx` ou credenciais.

## Guia de estilo da documentação

As páginas voltadas ao usuário (`Primeiros passos`, `Fluxos de trabalho`, `Referência`, `Ajuda`) são escritas **para geofísicos atuantes**, não para engenheiros de software:

- Use terminologia do domínio (*inline*, *crossline*, *seção de tempo*, *levantamento*, *rodada de processamento*, *iteração FWI*).
- Mantenha detalhes internos de implementação (`mmap`, `LRU`, `VPIDX001`, `statsV1`, `CancelToken`) em **Para desenvolvedores → Arquitetura**.
- Cada página de fluxo de trabalho deve responder a uma tarefa concreta, mostrar o resultado esperado, fornecer passos numerados e terminar com **Se algo der errado**.
- Verifique links e formatação localmente antes de fazer commit:
  ```bash
  make docs-build   # executa mkdocs build --strict
  make docs-serve   # pré-visualização ao vivo em http://127.0.0.1:4400/
  ```
- Regere capturas de tela/GIFs usando conjuntos de dados abertos reais (F3 Netherlands / Volve) + 4D sintético via `./scripts/generate-docs-media.sh` (mantenha GIFs ≤ 3 MB e PNGs ≤ 600 KB, com caminhos de pasta limpos na barra de status).
