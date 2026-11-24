---
trigger: always_on
---

# Estructura de Gallery-DL GUI

Este mapa complementa [Base para Aplicaciones de Escritorio Rust + GPUI](../../../Docs/stacks/rust/gpui-desktop-baseline.md) y la [organización de proyectos de Core](../../../Docs/global/architecture/project-structure.md).

| Ruta | Responsabilidad |
| --- | --- |
| `src/main.rs` | Entrada delgada de escritorio, instancia única, servidor local, bandeja y montaje GPUI. |
| `src/features/downloads/` | Modelos de dominio (`APP_VERSION`, historial, fechas) y ejecutor del motor `gallery-dl`. |
| `src/features/updates/` | Comprobación SemVer de app en GitHub Releases y actualizador del motor desde Codeberg. |
| `src/features/interception/` | Servidor HTTP local (`127.0.0.1:18274` / `18284` dev) para la extensión Chromium. |
| `src/features/synapse/` | Parser de URIs `gallerydl://` / `aurora-synapse://` y registro HKCU. |
| `src/platform/` | Preferencias, historial JSON, diálogos Win32 aislados, instancia única, bandeja y backdrop modal. |
| `src/ui/` | Estado raíz (`app.rs`), tema Aurora + Clásico (`theme.rs`), iconos SVG (`icons.rs`), tarjetas (`components/`) y diálogos (`modals/`). |
| `assets/` | Iconos canónicos, `tokens/biglex-app-base.json` y capturas. |
| `extension/` | Extensión Chromium Manifest V3. |
| `packaging/` | Instalador Inno Setup y manifiestos WinGet. |
| `scripts/` | Despachador Mise, empaquetado de Windows y scripts de release. |
| `docs/`, `process/` | Contratos técnicos locales y procesos activos/completados. |
| `bin/`, `target/`, `temp/`, `release/` | Motor local en desarrollo, compilación Cargo, temporales y paquetes. `target/`, `temp/` y `release/` se excluyen de Git. |

## Reglas de modularización y tamaño

- Separación estricta en 3 capas (`src/features/`, `src/platform/`, `src/ui/`). Nunca dejar archivos sueltos de lógica o UI fuera de su capa semántica ni restaurar carpetas heredadas (`composeApp/`, `native/`, `gradle/`).
- Límite preferido: **< 800–900 líneas** por archivo `.rs`; máximo absoluto: **1 200 líneas**. Si un componente o diálogo crece por encima de ese umbral, dividirlo en `src/ui/components/` o `src/ui/modals/`.
