# Contribuir y redactar documentación

Las contribuciones — correcciones de errores, mejoras de formatos SEG-Y / Zarr, pulido de la interfaz y actualizaciones de documentación — son muy bienvenidas.

## Flujo de trabajo de código

1. Haz un fork del repositorio y crea una rama de funcionalidad desde `main`:
   ```bash
   git checkout -b feat/my-change
   ```
2. Sigue el formato estándar de `rustfmt` y las reglas de `.editorconfig`.
3. Mantén el código específico de plataforma protegido tras `#[cfg(target_os = "...")]` para que las compilaciones de macOS, Linux y Windows sigan en verde.
4. Ejecuta todas las comprobaciones automatizadas antes de abrir una Pull Request:
   ```bash
   cargo fmt --check
   cargo check
   cargo test
   cargo clippy --all-targets
   ```
5. **Nunca subas al repositorio** grandes conjuntos de datos sísmicos (`.sgy`, `.segy`, `.zarr`, `.mdio`), cachés `.idx` ni credenciales.

## Guía de estilo de la documentación

Las páginas orientadas al usuario (`Primeros pasos`, `Flujos de trabajo`, `Referencia`, `Ayuda`) están escritas **para geofísicos en activo**, no para ingenieros de software:

- Usa terminología del dominio (*inline*, *crossline*, *corte temporal*, *levantamiento*, *corrida de procesamiento*, *iteración FWI*).
- Mantén los detalles internos de implementación (`mmap`, `LRU`, `VPIDX001`, `statsV1`, `CancelToken`) dentro de **Para desarrolladores → Arquitectura**.
- Cada página de flujo de trabajo debe resolver una tarea concreta, mostrar el resultado esperado, ofrecer pasos numerados y terminar con **Si algo sale mal**.
- Verifica enlaces y formato localmente antes de hacer commit:
  ```bash
  make docs-build   # ejecuta mkdocs build --strict
  make docs-serve   # vista previa en vivo en http://127.0.0.1:4400/
  ```
- Regenera capturas de pantalla/GIF utilizando conjuntos de datos abiertos reales (F3 Netherlands / Volve) + 4D sintético mediante `./scripts/generate-docs-media.sh` (mantén los GIF ≤ 3 MB y los PNG ≤ 600 KB, con rutas de carpeta limpias en la barra de estado).
