# Migración a Rust + GPUI y Adopción del Estándar de Color Aurora — Plan

- Estado: `IN_PROGRESS`
- Fecha: `2026-11-17`
- Proyecto: `Gallery-DL-GUI`

## Objetivo

Migrar Gallery-DL GUI desde Kotlin Multiplatform + Jetpack Compose Desktop (`composeApp/`) a **Rust + GPUI** (`native/`), manteniendo intactos el diseño, la distribución visual y todos los contratos locales de ejecución, e incorporando el nuevo estándar de color **Aurora** (`#00C9B9` *Ely turquesa*) de la Documentación Core junto con la paleta actual preservada como **Clásico**.

## Alcance

- Incluye:
  - **Base nativa Rust + GPUI (`native/`)**: creación del crate en Rust con `gpui = "=0.2.2"`, configuración de perfiles Cargo según `Docs/stacks/rust/rust-baseline.md` y soporte de comandos en Mise (`mise dev gpui`, `mise build gpui`, `mise check gpui`, `mise test gpui`) hasta sustituir definitivamente a `composeApp/`.
  - **Sistema de temas Aurora + Clásico (`native/src/theme.rs`)**:
    - Empaquetado de la copia versionada de tokens de Core (`Docs/global/design/palettes/biglex-app-base.json`, v`1.0.0`) en `native/assets/tokens/biglex-app-base.json`.
    - **Tema Aurora** (predeterminado en instalaciones nuevas): fondos compartidos (`#020908` / `#071512` / `#0B1D18` en oscuro; `#FAFFFD` / `#F6FBF9` / `#EAF6F1` en claro), texto puro sin atenuar (`#FFFFFF` en oscuro, `#000000` en claro) y acento *Ely turquesa* (`#00C9B9` con texto e iconos negros `onAccent = #000000`, hover `#40DFD1` y pulsación `#00AB9D`).
    - **Tema Clásico**: conservación literal de la paleta Material 3 Expressive actual de `GalleryDLTheme.kt` (oscuro `#141218` con primario `#D0BCFF`; claro `#FEF7FF` con primario `#6750A4`).
    - Selector de **Tema** (`Aurora` | `Clásico`) y **Modo** (`Automático/Sistema` | `Claro` | `Oscuro`) como dimensiones independientes con persistencia al reiniciar.
  - **Paridad 1:1 de diseño e interfaz en GPUI**:
    - **Cabecera**: icono transparente canónico (`assets/branding/icons/icon-transparent.png`), título «Gallery-DL GUI», subtítulo, controles de apariencia (tema y modo) y botón `⚙️ Ajustes`.
    - **Distribución responsiva**: dos columnas en escritorio (`1.05f` izquierda / `0.95f` derecha) y una columna apilada cuando el ancho es `< 640 px`.
    - **Tarjeta «Configuración de Descarga»**: campo `Enlace / URL de la Galería`, selector de `Carpeta de Guardado` + botón `📁 Buscar`, desplegable `Estructura de Directorio` (`Sin Subcarpetas`, `Solo Carpeta de Colección`, `Autor / Colección`, `Estructura Completa`), botón principal `Descargar` / `Detener` (`error`), píldora `Estado: ...` y barra de progreso lineal.
    - **Tarjeta «Consola de salida» (`LogsCard`)**: consola monoespaciada con fondo `#1E1E1E`, borde `#333333`, auto-scroll y coloración semántica (`#FF5252` errores/avisos HTTP, `#64B5F6` mensajes `[System]`, `#E0E0E0` salida estándar).
    - **Tarjeta «Historial de Descargas» (`HistoryCard`)**: cabecera con acción `Limpiar todo`, estado vacío y filas (`HistoryItemRow`) con miniatura local 56×56 px clicable (o placeholder `🖼️` / `⚠️`), título de colección resuelto, ruta de salida, fecha/hora y botones `🌐 Web`, `📁 Abrir` y `🗑️`.
    - **Modal «Ajustes» (`AppSettingsDialog`)**: cabecera con badge de versión (`v1.x.x`), filas en 2 columnas (`Iniciar con Windows` | `Minimizar al cerrar`, `Extensión de navegador` | `Cookies de sesión` con botón `Cargar`), sección `Controlador del motor` con badge de versión activa y botón `🔄 Actualizar motor`, y sección `Acerca de Gallery-DL GUI` con soporte oficial (`Donar (Yape / Plin / Web) 🤍`, `☕ Buy Me a Coffee`, `⭐ GitHub` y `🔄 Buscar actualizaciones de la app`).
  - **Paridad total de contratos locales de ejecución en Rust (`docs/runtime-contracts.md`)**:
    - Resolución jerárquica del binario `gallery-dl.exe` (`%APPDATA%\Gallery-DL-GUI\bin\gallery-dl.exe` → recursos empaquetados → `bin/` de desarrollo → `PATH`).
    - Ejecución de `gallery-dl` con archivo JSON temporal, marcadores `--Print`, inyección de `synced_cookies.txt` y overrides de DeviantArt.
    - Actualizador atómico del motor desde la API de Codeberg (`EngineUpdateService`).
    - Servidor HTTP local de intercepción y Synapse en `127.0.0.1:18274` (`18284` en dev) con endpoints `/status`, `/synapse`, `/download`, `/enqueue`, `/cookies` y `/images`.
    - Bloqueo de instancia única (`SingleInstanceLock` en puerto `18275` prod / `18285` dev), bandeja del sistema nativa en Windows y registro de protocolo `gallerydl://` en `HKCU`.
    - Persistencia compatible con `%APPDATA%\Gallery-DL-GUI\download-history.json` y migración transparente de preferencias previas.
  - **Transición de empaquetado**: adaptación final del instalador Inno Setup (`packaging/windows/`) y scripts de release al binario nativo Rust una vez validada la paridad funcional y visual, retirando entonces `composeApp/`.
- No incluye:
  - Cambios en la extensión de navegador Chromium (`extension/`), cuyos contratos HTTP (`127.0.0.1:18274`) se mantienen idénticos.
  - Rediseños o cambios de distribución no solicitados (el diseño se mantiene tal cual).
  - Autoactualización de la aplicación desde GitHub Releases (solo se actualiza el motor `gallery-dl` desde Codeberg, conforme a `.agents/rules/auto_updater.md`).

## Enfoque

1. **Fase 1 — Esqueleto Rust + GPUI y Sistema de Temas (Aurora + Clásico)**:
   - Crear `native/Cargo.toml` y estructura modular (`main.rs`, `app.rs`, `theme.rs`, `ui/`, `platform/`).
   - Empaquetar `native/assets/tokens/biglex-app-base.json` (v`1.0.0`) e implementar `theme.rs` con los roles de **Aurora** y **Clásico** (`GalleryDLTheme.kt`), más pruebas unitarias de fidelidad de tokens y contraste.
   - Integrar la variante `gpui` en `scripts/mise-task.ts` y `mise.toml`.
2. **Fase 2 — Interfaz Principal y Diálogo de Ajustes en GPUI**:
   - Construir la vista principal (`DownloadScreen`) con cabecera, controles de apariencia (`Aurora`/`Clásico` + `Sistema`/`Claro`/`Oscuro`), diseño responsivo de 2 columnas / 1 columna, `SettingsCard`, `LogsCard` y `HistoryCard` con carga de miniaturas locales.
   - Construir el modal `AppSettingsDialog` con velo (`scrim` 56 % en oscuro / 32 % en claro), distribución en 2 columnas, estado de cookies, controlador del motor y sección «Acerca de».
3. **Fase 3 — Contratos de Plataforma, Motor y Persistencia en Rust**:
   - Implementar `settings.rs` (`%APPDATA%\Gallery-DL-GUI\settings.json` + compatibilidad total con `download-history.json` y lectura inicial de preferencias heredadas de Java Registry si existen).
   - Implementar `downloader.rs` (resolución de `gallery-dl.exe`, generación de JSON temporal, ejecución asíncrona con streaming de logs y cancelación) y `engine_updater.rs` (consulta a Codeberg y reemplazo atómico `.part` → `.exe`).
   - Implementar selectores nativos de carpeta y archivo de cookies en Windows, inicio con Windows (`HKCU\...\Run`) y apertura de carpetas/URLs.
4. **Fase 4 — Intercepción, Aurora Synapse, Instancia Única y Bandeja del Sistema**:
   - Implementar `single_instance.rs` (puerto `18275` / `18285` en dev) con despacho de argumentos y URIs `gallerydl://` / `aurora-synapse://gallerydl/`.
   - Implementar `interception_server.rs` en `127.0.0.1:18274` (`18284` en dev) con todos los endpoints (`/status`, `/synapse`, `/download`, `/enqueue`, `/cookies`, `/images`).
   - Implementar `tray.rs` (icono en bandeja de Windows, menú contextual y minimizar al cerrar) y `protocol_registrar.rs` (`HKCU\Software\Classes\gallerydl`).
5. **Fase 5 — Empaquetado Inno Setup, Retiro de Kotlin/Compose y Cierre**:
   - Actualizar `scripts/release/build-release.ps1`, `packaging/windows/` y `mise.toml` para que el binario nativo GPUI sea el artefacto principal de `mise dev`, `mise build`, `mise check`, `mise test` y `mise release`.
   - Retirar `composeApp/` y archivos de Gradle una vez validada la paridad completa y actualizar `docs/architecture.md`, `.agents/rules/base.md` y `.agents/rules/core_profile.md`.

## Criterios de finalización

- [x] El crate en raíz compila sin errores (`mise check`) y pasa todas las pruebas unitarias (`mise test`, 26 passed).
- [x] Los temas **Aurora** (con acento *Ely turquesa* `#00C9B9` y texto negro sobre acento) y **Clásico** (paleta original de `GalleryDLTheme.kt`) funcionan en modo Claro, Oscuro y Automático, persistiendo la elección al reiniciar.
- [x] La interfaz GPUI mantiene exactamente la misma distribución, textos, tarjetas (`Configuración de Descarga`, `Consola de salida`, `Historial de Descargas`), modal `Ajustes` y modal `Acerca de` independiente.
- [x] Todos los contratos de `docs/runtime-contracts.md` están operativos en Rust: ejecución y actualización de `gallery-dl`, lectura/escritura de `download-history.json`, sincronización de `synced_cookies.txt`, servidor local en `127.0.0.1:18274`, protocolo `gallerydl://`, instancia única y bandeja del sistema.
- [ ] El instalador Inno Setup empaqueta el ejecutable nativo Rust + `bin/gallery-dl.exe` y supera la validación técnica y funcional en pantalla real.

## Autorización

- [x] Plan aprobado para ejecución.
