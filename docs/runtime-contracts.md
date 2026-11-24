# Contratos locales de ejecución

Comportamiento real de Gallery-DL GUI en el equipo del usuario. Estos contratos son exclusivos del producto: no están cubiertos por los módulos de Core y no deben cambiar sin actualizar este documento y las pruebas correspondientes.

## Motor `gallery-dl`

El motor se ejecuta como proceso externo. `Downloader::get_executable_path()` (`src/features/downloads/downloader.rs`) resuelve el binario en este orden:

1. `%APPDATA%\Gallery-DL-GUI\bin\gallery-dl.exe` — motor actualizado por el usuario. Es la prioridad máxima.
2. Recursos junto al ejecutable empaquetado (`GALLERYDL_RESOURCES_DIR/bin/gallery-dl.exe`, `<exe_dir>/bin/gallery-dl.exe` o `<exe_dir>/app/resources/bin/gallery-dl.exe`).
3. Rutas de desarrollo: `bin/` y `../bin/` bajo el directorio de trabajo actual.
4. Último recurso: el `PATH` del sistema.

En Windows el ejecutable es `gallery-dl.exe`; en otros sistemas operativos, `gallery-dl`.

Anulación del directorio del motor en desarrollo o diagnóstico: variable de entorno `GALLERYDL_USER_ENGINE_DIR=<ruta>`.

El motor incluido en la distribución es `gallery-dl` (`bin/gallery-dl.exe`, ver `NOTICE.md`). La versión efectiva se consulta con `gallery-dl --version` y se muestra en Ajustes.

## Actualizaciones del motor y de la aplicación

- **Motor (`src/features/updates/engine_updater.rs`)**: consulta la API de Codeberg (`https://codeberg.org/api/v1/repos/mikf/gallery-dl/releases/latest`), descarga el `.exe` de la última versión estable de forma atómica (`.part` → `.exe`) en `%APPDATA%\Gallery-DL-GUI\bin\gallery-dl.exe`.
- **Aplicación (`src/features/updates/app_updater.rs`)**: consulta la última release estable en GitHub Releases (`https://api.github.com/repos/biglexj/Gallery-DL-GUI/releases/latest`) al arrancar y manualmente desde «Acerca de», comparando SemVer e informando sin descargar ni instalar automáticamente.

## Cookies del navegador

- Formato: Netscape (`cookies.txt`), el que `gallery-dl` acepta como `--cookies`.
- Archivo: `synced_cookies.txt`.
- Ubicación preferida: `D:\Documentos\cookies\` si ese directorio existe.
- Ubicación de reserva: `%USERPROFILE%\Documents\cookies\`, creado si hace falta.
- La ruta definitiva se guarda en la preferencia `defaultBrowserCookies` de `settings.json`.

La extensión de navegador y el servidor de intercepción escriben en la misma ubicación, de modo que las cookies sincronizadas están disponibles de inmediato para las descargas.

## Servidor de intercepción

- Escucha en `127.0.0.1:18274` en producción (`18284` cuando `is_dev_mode()` está activo).
- Es el destino de la extensión `extension/`: descarga de galerías (`/download`, `/enqueue`), descarga directa de imágenes interceptadas (`/images`), sincronización de cookies (`/cookies`), intents (`/synapse`) y diagnóstico (`/status`).
- `src/features/interception/server.rs` usa el mismo directorio de cookies descrito arriba.

## Preferencias e historial

- Raíz de configuración: `%APPDATA%\Gallery-DL-GUI\` (respaldo: `%XDG_CONFIG_HOME%` o `~/.config`).
- Archivo de preferencias: `%APPDATA%\Gallery-DL-GUI\settings.json`.
- Historial de descargas: `%APPDATA%\Gallery-DL-GUI\download-history.json`.
- La preferencia `lastDestination` recuerda el último destino de descarga elegido; `appearance` conserva el tema (`Aurora` predeterminado o `Clásico`) y el modo (`Sistema`, `Claro` u `Oscuro`).

## Destino de las descargas

- Las descargas iniciadas desde la interfaz usan el destino elegido por el usuario y la estructura de carpetas configurada.
- Las capturas de imágenes interceptadas desde la extensión usan, si no hay destino configurado, `%USERPROFILE%\Downloads`, y crean una subcarpeta con el título de la página saneado (caracteres `\ / : * ? " < > |` sustituidos por `_`, máximo 120 caracteres, `Gallery_Images` como reserva).

## Instancia única y bandeja

- `src/platform/single_instance.rs` garantiza una única instancia funcional por usuario y sesión usando el puerto loopback `18275` (`18285` en desarrollo). La segunda invocación entrega su intención (URL o URI Synapse) a la instancia primaria, restaura la ventana, la enfoca y termina con código de éxito.
- `src/platform/tray.rs` mantiene el icono residente en la bandeja del sistema mediante Win32 `Shell_NotifyIconW`, con menú contextual («Abrir Gallery-DL GUI», «Ver descargas», «Salir») y limpieza `NIM_DELETE` al salir.
- En desarrollo (`GALLERYDL_DEV=true`, ejecución con Cargo o binario en `target/debug/`) los puertos aislados (`18284`/`18285`) impiden interferir con la instalación estable.

## Protocolo Aurora Synapse

- Esquemas registrados en Windows: `gallerydl://` y `aurora-synapse://gallerydl/`.
- Endpoint local `/synapse` para la recepción de intenciones remotas.
- `SynapseUriParser` (`src/features/synapse/protocol.rs`) interpreta los sobres y `register_protocol_if_windows()` mantiene el registro en HKCU.

Los contratos del protocolo están en Core: `Docs/features/aurora-synapse/`.
