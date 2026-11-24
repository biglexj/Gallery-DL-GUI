# Migración a Rust + GPUI y Adopción del Estándar de Color Aurora — Tareas

- Estado: `IN_PROGRESS`

## Ejecución

### Fase 1 — Base Rust + GPUI y Sistema de Temas (Aurora + Clásico)
- [x] T01 — Crear el paquete Rust en `native/Cargo.toml` (`gpui = "=0.2.2"`, perfiles `dev` y `release` según `rust-baseline.md`) y registrar la variante `gpui` en `scripts/mise-task.ts` y `mise.toml`.
- [x] T02 — Empaquetar la copia versionada de `Docs/global/design/palettes/biglex-app-base.json` (`1.0.0`) en `native/assets/tokens/biglex-app-base.json` con su `README.md` de trazabilidad.
- [x] T03 — Implementar `native/src/theme.rs` con el adaptador de roles para **Aurora** (`#00C9B9` *Ely turquesa*, fondos `#020908`/`#FAFFFD`, texto sin atenuar) y **Clásico** (valores literales de `GalleryDLTheme.kt`), separando `ThemeName` (`Aurora` | `Classic`) y `ThemeMode` (`System` | `Light` | `Dark`).

### Fase 2 — Interfaz Principal y Modal de Ajustes (Paridad Visual 1:1)
- [x] T04 — Implementar en GPUI la cabecera de la aplicación (icono transparente canónico, título, subtítulo, selector de tema `Aurora`/`Clásico`, botón tri-estado de modo `Sistema`/`Claro`/`Oscuro` y botón `⚙️ Ajustes`) y el layout responsivo de 2 columnas / 1 columna (`< 640 px`).
- [x] T05 — Implementar en GPUI la tarjeta **Configuración de Descarga** (`SettingsCard`): campo de URL, selector de carpeta de guardado con botón `📁 Buscar`, desplegable de estructura de directorio (4 modos), botón `Descargar`/`Detener`, píldora de estado y barra de progreso.
- [x] T06 — Implementar en GPUI la tarjeta **Consola de salida** (`LogsCard`) con fondo `#1E1E1E`, tipografía monoespaciada, auto-scroll y colores semánticos por tipo de línea, y la tarjeta **Historial de Descargas** (`HistoryCard` + `HistoryItemRow`) con miniaturas locales de 56×56 px y botones `🌐 Web`, `📁 Abrir`, `🗑️` y `Limpiar todo`.
- [x] T07 — Implementar en GPUI el diálogo modal **Ajustes** (`AppSettingsDialog`) con velo (`scrim`), filas en 2 columnas (`Iniciar con Windows` | `Minimizar al cerrar`, `Extensión de navegador` | `Cookies de sesión`), sección `Controlador del motor` (`🔄 Actualizar motor`) y sección `Acerca de Gallery-DL GUI` (botones oficiales de donación, Buy Me a Coffee, GitHub y búsqueda de actualizaciones).

### Fase 3 — Motor, Descargas, Actualizador y Persistencia en Rust
- [x] T08 — Implementar `native/src/platform/settings.rs`: persistencia de preferencias de ventana, tema (`Aurora`/`Clásico`), modo, destino, estructura de carpetas e inicio con Windows, manteniendo el contrato intacto de `%APPDATA%\Gallery-DL-GUI\download-history.json`.
- [x] T09 — Implementar `native/src/platform/downloader.rs`: resolución jerárquica de `gallery-dl.exe`, generación del archivo JSON temporal de configuración (incluyendo `synced_cookies.txt` y overrides de DeviantArt), ejecución asíncrona con marcadores `--Print`, streaming de salida a la UI y cancelación forzosa del proceso.
- [x] T10 — Implementar `native/src/platform/engine_updater.rs` (consulta a Codeberg API, comparación de versiones y descarga atómica en `%APPDATA%\Gallery-DL-GUI\bin\gallery-dl.exe`) y los diálogos nativos de selección de carpeta y archivo de cookies (`cookies.txt`).

### Fase 4 — Intercepción, Aurora Synapse, Instancia Única y Bandeja
- [x] T11 — Implementar `native/src/platform/single_instance.rs` (bloqueo TCP en `127.0.0.1:18275` prod / `18285` dev con transferencia de payload y enfoque de ventana) y `native/src/platform/synapse.rs` (parser de URIs `gallerydl://`, `aurora-synapse://gallerydl/`, JSON y registro en `HKCU\Software\Classes\gallerydl`).
- [x] T12 — Implementar `native/src/platform/interception_server.rs` en `127.0.0.1:18274` (`18284` en dev) con soporte CORS y endpoints `/status`, `/synapse`, `/download`, `/enqueue`, `/cookies` (conversión JSON a Netscape) e `/images` (descarga directa autenticada y registro en historial).
- [x] T13 — Implementar `native/src/platform/tray.rs`: icono residente en la bandeja del sistema de Windows, menú contextual («Abrir Gallery-DL GUI», «Ver descargas», «Salir») y ocultación al cerrar ventana cuando `minimizeToTray` está activo.

### Fase 5 — Empaquetado, Transición Final y Documentación
- [x] T14 — Separar `v-kmp` (Kotlin Multiplatform `1.0.1`), retirar `composeApp/` y `native/` en `preview`, promover crate Rust + GPUI a la raíz en 3 capas (`src/features/`, `src/platform/`, `src/ui/{components,modals}` al estilo Prisma Upscaler), adaptar `packaging/windows/`, `scripts/release/build-release.ps1` y `scripts/mise-task.ts`, y actualizar `docs/`, `.agents/rules/`, `README.md` y `ROADMAP.md`.
- [x] T15 — Preparar y ejecutar la batería de validación en `VALIDATION.md`.

Las pruebas no se documentan aquí. Deben registrarse en `VALIDATION.md`.
