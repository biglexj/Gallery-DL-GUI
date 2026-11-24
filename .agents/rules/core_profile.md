---
trigger: always_on
---

# Perfil de Documentación Core — Gallery-DL-GUI

- Última revisión: 2026-11-23
- Tipo principal: `types/desktop` (Aplicación de Escritorio)
- Plataformas: `platforms/windows`
- Stack: `stacks/rust` (Rust edición 2024 + GPUI `0.2.2`)
- Funciones activas: `features/single-instance`, `features/system-tray`, `features/aurora-synapse`, `features/design-system`, `features/official-support`

## Regla de selección

Antes de aplicar la Documentación Core, consultar únicamente:

1. Las reglas globales pertinentes (`global/architecture`, `global/design`, `global/documentation`, `global/releases`).
2. El tipo principal en `Docs/types/desktop`.
3. La plataforma en `Docs/platforms/windows`.
4. El stack utilizado en `Docs/stacks/rust` (`gpui-desktop-baseline.md` y `rust-baseline.md`).
5. Las funciones realmente adoptadas: `features/single-instance`, `features/system-tray`, `features/aurora-synapse`, `features/design-system`, `features/official-support`.

## Documentos Core seleccionados

- `Docs/stacks/rust/gpui-desktop-baseline.md`
- `Docs/stacks/rust/rust-baseline.md`
- `Docs/types/desktop/desktop_app_standards.md`
- `Docs/types/desktop/window-state.md`
- `Docs/features/single-instance/README.md`
- `Docs/features/system-tray/README.md`
- `Docs/features/aurora-synapse/README.md`
- `Docs/features/aurora-synapse/uri-specification.md`
- `Docs/features/aurora-synapse/single-instance-dispatch.md`
- `Docs/features/aurora-synapse/payload-contracts.md`
- `Docs/features/design-system/theme-unification.md`
- `Docs/troubleshooting/platforms/windows-refcell-wndproc-reentrancy.md`

## Excepciones locales

- Punto 5 de Temas Comunitarios (`.elytheme.json`) descartado por no aplicar a herramientas de descarga directa de galerías.
