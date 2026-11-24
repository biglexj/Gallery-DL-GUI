---
trigger: always_on
---

# Lenguaje de diseño

> [!NOTE]
> Este archivo es un **puente** a la Documentación Core. La norma vive en Core; aquí solo se registra la identidad propia de Gallery-DL GUI.

Fuentes canónicas:

- [Docs/global/design/design_system.md](../../../Docs/global/design/design_system.md): lenguaje de diseño compartido y criterios comunes de composición.
- [Docs/global/design/app-colors.md](../../../Docs/global/design/app-colors.md) y [Docs/global/design/theme-management.md](../../../Docs/global/design/theme-management.md): estándar Aurora + Clásico y modos Sistema/Claro/Oscuro.
- [Docs/global/design/interface-writing.md](../../../Docs/global/design/interface-writing.md): textos de botones, ajustes, avisos y descripciones.

## Decisiones de Gallery-DL GUI

- La aplicación ofrece exclusivamente los temas **Aurora** (`#00C9B9` *Ely turquesa*, predeterminado) y **Clásico** (paleta Material 3 Expressive preservada de `v-kmp`), junto con los modos **Sistema**, **Claro** y **Oscuro**.
- Los diálogos modales («Ajustes» y «Acerca de») son independientes (sin pestañas internas) y utilizan captura desenfocada del cliente (`src/platform/modal_backdrop.rs`) con velo al 70 % (`src/ui/mod.rs`).
