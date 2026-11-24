---
trigger: always_on
---

# Auto-actualización y descargas

> [!NOTE]
> Este archivo es un **puente** a la Documentación Core. La norma vive en Core; aquí solo se registra lo propio de Gallery-DL GUI.

Fuentes canónicas:

- [Docs/features/auto-updater/desktop-update-flow.md](../../../Docs/features/auto-updater/desktop-update-flow.md): flujo de escritorio.
- [Docs/features/auto-updater/github_auto_updater_guide.md](../../../Docs/features/auto-updater/github_auto_updater_guide.md): guía de descarga directa.

## Decisiones de Gallery-DL GUI

- **El motor `gallery-dl` se actualiza por separado** desde Codeberg (`src/features/updates/engine_updater.rs`), con descarga atómica en `%APPDATA%\Gallery-DL-GUI\bin\gallery-dl.exe`.
- **La aplicación comprueba versiones estables** desde GitHub Releases al iniciar y manualmente en «Acerca de» (`src/features/updates/app_updater.rs`): muestra aviso y enlace oficial cuando hay nueva versión sin descargar ni ejecutar instaladores en segundo plano.
- Las descargas capturadas por la extensión se guardan en el destino configurado o en `%USERPROFILE%\Downloads` con actualización directa del historial local.
