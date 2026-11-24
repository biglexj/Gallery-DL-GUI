---
trigger: always_on
---

# Estándares de aplicaciones de escritorio

> [!NOTE]
> Este archivo es un **puente** a la Documentación Core. La norma vive en Core; aquí solo se registran las decisiones propias de Gallery-DL GUI.

Fuentes canónicas:

- [Docs/types/desktop/desktop_app_standards.md](../../../Docs/types/desktop/desktop_app_standards.md): índice de compatibilidad y ubicación actual de cada concepto.
- [Docs/types/desktop/README.md](../../../Docs/types/desktop/README.md): base del tipo de proyecto de escritorio.
- [Docs/features/single-instance/README.md](../../../Docs/features/single-instance/README.md): instancia única y reactivación.
- [Docs/features/system-tray/README.md](../../../Docs/features/system-tray/README.md): bandeja del sistema.
- [Docs/types/desktop/window-state.md](../../../Docs/types/desktop/window-state.md): estado, tamaño y posición de la ventana.

## Decisiones de Gallery-DL GUI

- Gallery-DL GUI **sí** aplica instancia única (`src/platform/single_instance.rs`): en producción escucha en `127.0.0.1:18275` y permanece residente en la bandeja del sistema (`src/platform/tray.rs`).
- En desarrollo (`is_dev_mode()` cuando `GALLERYDL_DEV=true`, ejecuta bajo Cargo o desde `target/debug/`) utiliza puertos aislados (`18284` HTTP y `18285` lock) y permite arrancar sin interferir con la instalación estable del usuario.
