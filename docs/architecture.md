# Arquitectura de Gallery-DL GUI

Estructura real del repositorio y ubicación de cada pieza en **Rust + GPUI** (`main` / `2.0.0`), organizada en tres capas siguiendo la referencia de Prisma Upscaler (`Docs/stacks/rust/gpui-desktop-baseline.md`). La edición histórica anterior en Kotlin Multiplatform (`1.0.1`) se conserva congelada en la rama **`v-kmp`**.

## Raíz del repositorio

```text
Gallery-DL-GUI/
├── .agents/rules/          # Instrucciones locales del agente (puentes a Core + mapa real)
├── src/                    # Código fuente nativo en Rust + GPUI (3 capas estrictas)
├── assets/                 # Recursos canónicos (iconos, tokens Aurora 1.0.0 y capturas)
├── extension/              # Extensión de navegador Chromium (Manifest V3)
├── packaging/              # Instalador Inno Setup y manifiestos WinGet
├── scripts/                # Despachador Mise, empaquetado Windows y release
├── bin/                    # Motor gallery-dl usado en desarrollo
├── docs/                   # Documentación técnica y contratos locales
├── process/                # Procesos planificados (active / completed)
├── Cargo.toml              # Manifiesto Cargo en raíz (2.0.0, edición 2024, perfiles optimizados)
├── Cargo.lock              # Lockfile determinista de dependencias Rust
├── build.rs, app.rc        # Incrustación del recurso de icono Win32
├── mise.toml               # Interfaz de comandos Mise (dev, build, check, test, release, publish)
├── README.md               # Documentación pública
├── ROADMAP.md              # Hoja de ruta de producto
├── RELEASE_NOTES.md        # Historial técnico por versión
├── RELEASE_MESSAGE.md      # Mensaje público del último lanzamiento
├── NOTICE.md, PRIVACY.md, LICENSE
└── GalleryDLGUI_Dev_Certificate.pfx
```

## Estructura modular de `src/` (3 capas)

```text
src/
├── main.rs                         # Entrada delgada: instancia única, registro, servidor, bandeja y GPUI
├── features/                       # Lógica de negocio, modelos y servicios por dominio
│   ├── mod.rs
│   ├── downloads/
│   │   ├── mod.rs
│   │   ├── models.rs               # APP_VERSION ("2.0.0"), DirectoryStructure, DownloadHistoryItem
│   │   └── downloader.rs           # Resolución jerárquica de gallery-dl.exe y ejecución asíncrona
│   ├── updates/
│   │   ├── mod.rs
│   │   ├── app_updater.rs          # Consulta SemVer de releases estables en GitHub Releases
│   │   └── engine_updater.rs       # Actualización atómica del motor desde Codeberg
│   ├── interception/
│   │   ├── mod.rs
│   │   └── server.rs               # Servidor HTTP local (18274 prod / 18284 dev) para la extensión
│   └── synapse/
│       ├── mod.rs
│       └── protocol.rs             # Parser Aurora Synapse y registro HKCU gallerydl://
├── platform/                       # Adaptadores del sistema operativo
│   ├── mod.rs
│   ├── settings.rs                 # Preferencias (%APPDATA%), historial JSON, autorun y diálogos Win32
│   ├── single_instance.rs          # Bloqueo TCP (18275 prod / 18285 dev) y transferencia de intents
│   ├── tray.rs                     # Icono y menú contextual nativo Win32 Shell_NotifyIconW
│   └── modal_backdrop.rs           # Captura de cliente y desenfoque en RAM para modales
└── ui/                             # Capa de presentación GPUI
    ├── mod.rs                      # Submódulos UI y helper de fondo modal desenfocado (velo 70 %)
    ├── app.rs                      # Estado raíz GalleryDlApp, ciclo de eventos y Render principal
    ├── theme.rs                    # Paletas Aurora (#00C9B9) y Clásico; modos Sistema/Claro/Oscuro
    ├── icons.rs                    # Vectores Material Design / marca embebidos (AssetSource)
    ├── components/                 # Tarjetas, cabecera y controles reutilizables
    │   ├── mod.rs
    │   ├── controls.rs             # switch_control, chip_button y toast de actualización
    │   ├── header.rs               # Cabecera con selector de modo, Acerca de y Ajustes
    │   ├── download_card.rs        # Tarjeta de URL, destino, estructura de carpetas y progreso
    │   ├── logs_card.rs            # Consola monoespaciada con coloración semántica
    │   └── history_card.rs         # Historial de descargas y filas con miniatura local
    └── modals/                     # Diálogos modales independientes (sin pestañas internas)
        ├── mod.rs                  # DialogTab y marco común de diálogo con backdrop desenfocado
        ├── settings_modal.rs       # Ajustes: tema, modo, arranque, bandeja, cookies y motor
        └── about_modal.rs          # Acerca de: identidad, actualizaciones, apoyo oficial y licencias
```

Todos los módulos fuente se mantienen por debajo de 800 líneas (límite máximo de Core: 1 200 líneas).

## Códigos de terceros y marca

- **Motor `gallery-dl`**: se distribuye junto a la aplicación (`bin/gallery-dl.exe`). Sus licencias y atribuciones viven en `NOTICE.md`.
- **Tokens Aurora**: copia literal de Core (`1.0.0`) empaquetada en `assets/tokens/biglex-app-base.json` y validada por `aurora_matches_vendored_tokens`.
- **Branding**: `assets/branding/icons/icon-transparent.png`, `assets/branding/icons/icon.ico`, `assets/branding/icons/icon.png` y `assets/branding/icons/biglexj-symbol-white.svg`.
- **Plantilla de instalador**: «Biglex Modern 2.0» en `packaging/windows/` (Inno Setup 6.6+), empaquetando el binario nativo sin JRE.

## Convenciones de carpetas especiales

- `process/` — trabajos planificados (`PLAN.md` → `TASKS.md` → `VALIDATION.md` → `APPROVAL.md`).
- `docs/` — contratos específicos de Gallery-DL GUI.
- `scripts/` — despachador Mise (`mise-task.ts`), empaquetado (`packaging/`) y release (`release/`).
- `temp/`, `scratch/`, `release/`, `target/` — trabajo temporal y artefactos compilados ignorados por Git.
