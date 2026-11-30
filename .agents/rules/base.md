---
trigger: always_on
---

# Gallery-DL GUI — entrada de instrucciones

## Documentación Core — entrada compartida

Consultar primero [Documentación Core](../../../Docs/README.md) y seleccionar solo los módulos pertinentes. Los estándares compartidos se mantienen allí; este archivo conserva el alcance, los contratos y las decisiones exclusivas de Gallery-DL GUI, y no replica copias normativas.

- [Calidad y entrega proporcionales](../../../Docs/global/quality/quality-baseline.md): build del módulo afectado para ajustes visuales pequeños; pruebas del comportamiento incorporado o afectado para elementos, lógica o páginas nuevos y cambios grandes; revisión acotada del diff para documentación.
- [Procesos según alcance](../../../Docs/global/documentation/process-workflow.md): los trabajos planificados viven en `process/active/YYYY-MM-DD_objetivo/` con `PLAN.md`, `TASKS.md`, `VALIDATION.md` y `APPROVAL.md`.
- [Reglas de trabajo del agente](../../../Docs/global/documentation/agent-working-rules.md): entrada única de instrucciones, límite de 12 000 caracteres por archivo de `.agents/rules/`, commits de resguardo y política de `preview` → `main`.
- [Comandos mediante Mise](../../../Docs/global/architecture/mise-command-standard.md) y [scripts y alias](../../../Docs/global/architecture/command-scripts-standard.md): `dev`, `build`, `check`, `test`, `release`, `publish`; `release` prepara artefactos sin publicar y `publish` publica de forma explícita.
- [Base GPUI Desktop](../../../Docs/stacks/rust/gpui-desktop-baseline.md) y [Base Rust](../../../Docs/stacks/rust/rust-baseline.md): crate en raíz, 3 capas en `src/` (`features/`, `platform/`, `ui/{components,modals}`), límite < 800–900 líneas (máximo 1 200) y perfiles Cargo optimizados.
- [Organización de proyectos y carpetas](../../../Docs/global/architecture/project-structure.md) y [lenguaje de diseño](../../../Docs/global/design/design_system.md) con [textos de interfaz](../../../Docs/global/design/interface-writing.md).
- [Soporte oficial y diálogo «Acerca de»](../../../Docs/features/official-support/official-support-baseline.md), [instaladores](../../../Docs/features/installer/README.md) y [plataforma Windows](../../../Docs/platforms/windows/installer.md).
- [Base de lanzamientos](../../../Docs/global/releases/release-baseline.md), [protocolo de lanzamiento y actualización](../../../Docs/global/releases/protocolo_lanzamiento_actualizacion.md) y [mensaje público para la web](../../../Docs/global/releases/web-release-message-standard.md).
- [Diagnósticos reutilizables](../../../Docs/troubleshooting/README.md) y [promoción a Core](../../../Docs/global/documentation/core-promotion-workflow.md).

Módulos Core aplicables a este proyecto (tipo, plataforma, stack y funciones): [core_profile.md](core_profile.md).

Entrada única de instrucciones: `.agents/rules/base.md`. No se crean `AGENTS.md` ni `agent.md` equivalentes en la raíz. Las skills generales importadas son apoyo técnico, no una autoridad para redefinir estas bases.

## Alcance del producto

- Aplicación de escritorio Windows en **Rust + GPUI** (`gpui = "=0.2.2"`), con el crate Cargo directamente en la raíz del repositorio (`Cargo.toml` y `src/`). La interfaz histórica en Kotlin Multiplatform (`1.0.1`) se conserva exclusivamente en la rama **`v-kmp`**.
- Motor externo `gallery-dl` (GPL-2.0) ejecutado como proceso. La aplicación no importa sesiones ni autenticación, salvo el archivo de cookies que el usuario sincroniza desde el navegador.
- Distribución oficial en Windows: instalador Inno Setup (plantilla Biglex Modern 2.0) generado por `scripts/packaging/Build-Installer.ps1` en `release/`. Detalle en [docs/release-flow.md](../../docs/release-flow.md).
- Extensión de navegador Chromium (Manifest V3) en `extension/`: envía descargas, intercepta imágenes y sincroniza cookies con la aplicación. Guía en [extension/README.md](../../extension/README.md).
- Licencia del proyecto: GNU GPL v2.0. Autoría: biglexj (2026). El motor externo conserva su propia autoría y licencia; ver [NOTICE.md](../../NOTICE.md).

## Contratos locales de ejecución

Detalle en [docs/runtime-contracts.md](../../docs/runtime-contracts.md). Resumen operativo:

- **Motor**: `%APPDATA%\Gallery-DL-GUI\bin\gallery-dl.exe` (actualizado por el usuario, prioridad máxima) → recursos junto al ejecutable (`bin/`) → `bin/` del repositorio en desarrollo → `PATH`. Anulación: `GALLERYDL_USER_ENGINE_DIR` y `GALLERYDL_RESOURCES_DIR`.
- **Cookies del navegador**: formato Netscape en `synced_cookies.txt`, en `D:\Documentos\cookies\` si existe y, en su defecto, en `%USERPROFILE%\Documents\cookies\`.
- **Servidor de intercepción de la extensión**: `127.0.0.1:18274` (`18284` en desarrollo).
- **Preferencias e historial**: `%APPDATA%\Gallery-DL-GUI\` (`settings.json` y `download-history.json`).
- **Destino por defecto de descargas capturadas**: `%USERPROFILE%\Downloads`.
- **Instancia única** (`127.0.0.1:18275` prod / `18285` dev) con reactivación y bandeja del sistema (`Win32 Shell_NotifyIconW`); el modo desarrollo (`is_dev_mode()`) aísla puertos y evita pisar la instalación estable.

## Estructura y arquitectura

[folder_structure.md](folder_structure.md) y [docs/architecture.md](../../docs/architecture.md) describen la estructura real en 3 capas (`src/features/`, `src/platform/`, `src/ui/`).

## Comandos

Mise es la interfaz de comandos del proyecto en la rama activa: `mise dev`, `mise build`, `mise check`, `mise test`, `mise release`, `mise publish`. Detalle en [README.md](../../README.md).

## Decisiones y excepciones locales

- **Tamaño inicial de ventana.** La vista principal de descargas aplica la proporción **4:3** del [estándar de ventana de Core](../../../Docs/types/desktop/window-state.md) para aplicaciones de una sola vista.

- **Identidad visual**: **Aurora** (`#00C9B9` *Ely turquesa*, predeterminado en instalaciones nuevas) y **Clásico** (paleta Material 3 Expressive original), en modos **Sistema**, **Claro** y **Oscuro**. Alcance completo en [design_system.md](design_system.md).
- **Actualizaciones**: el motor `gallery-dl` se actualiza de forma atómica desde Codeberg (`src/features/updates/engine_updater.rs`). La aplicación consulta también GitHub Releases al iniciar y manualmente desde «Acerca de» (`src/features/updates/app_updater.rs`, solo aviso SemVer, sin auto-descarga de instalador). Seguir [auto_updater.md](auto_updater.md).
- **Soporte oficial y feedback**: «Acerca de» expone Donaciones Oficiales, Buy Me a Coffee, `biglexj.com`, `@biglexj`, Repositorio y `[Reportar un problema]` en GitHub Issues (`https://github.com/biglexj/Gallery-DL-GUI/issues`). Ver [feedback_center.md](feedback_center.md).
- **Versionado**: SemVer sin límite artificial de dígitos. La versión visible en pantalla (`APP_VERSION` en `src/features/downloads/models.rs`) debe coincidir con `Cargo.toml`; lo verifica `Assert-AppVersionConstant` en `scripts/release/ReleaseTools.ps1`.
- **Hoja de ruta**: los pendientes generales viven en `ROADMAP.md`; el detalle técnico y la trazabilidad, en `process/`.

## Referencias locales especializadas

- [core_profile.md](core_profile.md) — módulos Core aplicables a este proyecto.
- [design_system.md](design_system.md) — identidad visual y alcance del diseño.
- [folder_structure.md](folder_structure.md) — estructura de carpetas del repositorio.
- [desktop_app_standards.md](desktop_app_standards.md) — estándares de aplicaciones de escritorio.
- [auto_updater.md](auto_updater.md) — actualizaciones del motor y avisos de versión.
- [github_auto_updater_guide.md](github_auto_updater_guide.md) — guía de descarga directa.
- [feedback_center.md](feedback_center.md) — centro de feedback y reportes.
