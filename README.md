# Gallery-DL GUI

> [!NOTE]
> **Ramas del repositorio:** la nueva versión **Rust + GPUI (v2.0.0)** vive en **`main`**. La edición histórica anterior en **Kotlin Multiplatform / Compose Desktop (`v1.0.1`, descontinuada)** se conserva íntegra y congelada en la rama **`v-kmp`**.

Interfaz gráfica nativa de escritorio para Windows construida en **Rust + GPUI**. Facilita el uso del motor `gallery-dl` mediante una interfaz acelerada por GPU con temas **Aurora** y **Clásico**, consola en vivo, historial con miniaturas locales e integración directa con la extensión de navegador.

Versión en desarrollo: `2.0.0` · [Descargas y novedades](https://biglexj.com/desarrollo/gallery-dl-gui) · [Historial](RELEASE_NOTES.md) · [Hoja de ruta](ROADMAP.md) · [Licencia GPL-2.0](LICENSE)

## 📸 Capturas de Pantalla

| Modo Oscuro | Modo Claro |
| :---: | :---: |
| ![Pantalla principal en modo oscuro](docs/screenshots/home-dark.webp) | ![Pantalla principal en modo claro](docs/screenshots/home-light.webp) |

## 📦 Descarga e instalación

El instalador oficial de Windows (`GalleryDL-GUI-Setup-X.Y.Z.exe`) se genera con **Inno Setup** (plantilla Biglex Modern 2.0) e instala por usuario en `%LOCALAPPDATA%\Programs\GalleryDL-GUI` sin elevación, acompañado de `SHA256SUMS.txt` para verificación de integridad.

Las versiones publicadas anteriores (hasta `v1.0.1`, incluyendo la guía de convivencia con el instalador heredado de jpackage/WiX) están documentadas en [`packaging/windows/MIGRATION.md`](packaging/windows/MIGRATION.md) y en [GitHub Releases](https://github.com/biglexj/Gallery-DL-GUI/releases).

## Estructura del proyecto

```text
Gallery-DL-GUI/
├── src/
│   ├── main.rs             # Entrada delgada GPUI, instancia única y bandeja
│   ├── features/           # Dominios: downloads, updates, interception, synapse
│   ├── platform/           # Settings, diálogo Win32, bandeja, instancia única y backdrop
│   └── ui/                 # App, theme Aurora/Clásico, icons, components/ y modals/
├── assets/                 # Branding canónico y tokens Aurora empaquetados (1.0.0)
├── extension/              # Extensión de navegador Chromium (Manifest V3)
├── packaging/              # Instalador Inno Setup y manifiestos WinGet
├── scripts/                # Despachador Mise, empaquetado y release
├── bin/                    # Motor gallery-dl local para desarrollo
├── Cargo.toml              # Manifiesto principal (2.0.0, edición 2024)
└── mise.toml               # Interfaz estándar de tareas
```

Detalle completo de módulos y contratos de ejecución en [`docs/architecture.md`](docs/architecture.md) y [`docs/runtime-contracts.md`](docs/runtime-contracts.md).

## Organización de recursos

El icono canónico transparente se conserva en [`assets/branding/icons/icon-transparent.png`](assets/branding/icons/icon-transparent.png) y el icono con fondo de marca en [`assets/branding/icons/icon.png`](assets/branding/icons/icon.png) (`assets/branding/icons/icon.ico` para Windows PE e Inno Setup), siguiendo el [Asset Organization Standard](../Docs/global/architecture/asset-organization-standard.md).

## Funciones principales

- Descarga de imágenes, álbumes y galerías compatibles con `gallery-dl`.
- Selección de carpeta de destino mediante diálogo nativo Win32 aislado de reentrancia.
- Cuatro modos de estructura de salida (`Sin Subcarpetas`, `Solo Carpeta de Colección`, `Autor / Colección`, `Estructura Completa`).
- Registro local persistente en `download-history.json` con miniaturas, enlaces web y apertura de carpeta.
- Actualizador integrado del motor `gallery-dl` desde Codeberg y comprobador SemVer de versión estable desde GitHub Releases.
- Servidor local de intercepción (`127.0.0.1:18274`) y protocolo Aurora Synapse (`gallerydl://` y `aurora-synapse://gallerydl/`).
- Temas **Aurora** (`#00C9B9` *Ely turquesa*) y **Clásico** en modos **Sistema**, **Claro** y **Oscuro**.

## Operación con Mise (Estándar Ecosistema)

```powershell
mise dev
```

| Tarea | Propósito |
|---|---|
| `mise dev` | Ejecutar Gallery-DL GUI en desarrollo (Rust + GPUI desde `src/`). |
| `mise check` | Verificar compilación y tipos de Rust (`cargo check`). |
| `mise test` | Ejecutar las pruebas unitarias de Cargo (`cargo test`). |
| `mise build` | Compilar `target/release/gallery-dl-gui.exe` (`cargo build --release`). |
| `mise release` | Generar el instalador oficial Inno Setup y `SHA256SUMS.txt` en `release/`. |
| `mise publish` | Publicar en GitHub Releases y sincronizar ficha en Aurora (`--plan` y `--check` en solo lectura). |

## Requisitos de desarrollo

- Windows 10 u 11 (x64).
- Rust toolchain estable x64 (edición 2024), Mise y Bun.
- Inno Setup 6.6+ para compilar el instalador (`mise release`).

Antes de publicar, verificar que el motor externo, `LICENSE` y `NOTICE.md` acompañen el lanzamiento respetando las condiciones de la GNU GPL v2.0.

## Proyecto original, licencia y atribución

Gallery-DL-GUI utiliza como motor externo el proyecto libre [`gallery-dl`](https://github.com/mikf/gallery-dl) de Mike Fährmann (`mikf`), alojado actualmente en [Codeberg](https://codeberg.org/mikf/gallery-dl). Esta interfaz es una adaptación independiente y no oficial.

Distribuido bajo [GNU GPL v2.0](LICENSE). Consulta [NOTICE.md](NOTICE.md) para los avisos y fuentes de terceros.

## Uso responsable

Utiliza la aplicación únicamente para descargar contenido que tengas derecho a guardar.
