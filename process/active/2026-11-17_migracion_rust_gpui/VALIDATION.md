# Migración a Rust + GPUI y Adopción del Estándar de Color Aurora — Validación

- Estado: `IN_PROGRESS`

## Comprobaciones

- [x] V01 — Agente — Ejecutar `mise check` y `mise test` desde la raíz en rama `preview` (crate promovido desde `native/` a raíz, `src/` en 3 capas al estilo Prisma Upscaler). Esperado: compilación limpia sin errores ni advertencias propias y 26/26 pruebas unitarias en verde (fidelidad de tokens `Aurora` v`1.0.0`, paleta `Clásico`, `app_updater`, `SynapseUriParser`, `gallery-dl`, `download-history.json`, Netscape cookies y `engine_updater`).
- [x] V02 — Agente — Verificar por pruebas automatizadas que `aurora(false)` y `aurora(true)` coinciden exactamente con `assets/tokens/biglex-app-base.json`, que el texto secundario en Aurora no se atenúa (`secondary_foreground == foreground`) y que los botones principales turquesa (`#00C9B9`) usan texto e iconos negros (`#000000`).
- [x] V03 — Agente — Verificar apertura, persistencia de `settings.json` / `download-history.json` y ausencia total de restos heredados (`composeApp/`, `native/`, `gradle/`, `gradlew*`) en `preview`, conservando Kotlin `1.0.1` en `v-kmp`.
- [x] V04 — Agente — Probar los contratos de ejecución en la app nativa: resolución jerárquica de `gallery-dl.exe`, respuesta real de `/status` (`v2.0.0`, protocolo `aurora-synapse`) y bloqueo/despacho de instancia única.
- [ ] V05 — Tester / Biglex — Revisión visual y de contraste en pantalla real de los temas **Aurora** y **Clásico** (claro y oscuro) conforme a la lista de verificación de `Docs/global/design/app-colors.md`.

## Registro de fallos

- Fallo técnico → crear o reabrir una tarea.
- Plan incorrecto → regresar a `PLAN.md`.
- Entorno bloqueado → registrar el bloqueo sin marcar la validación.

Al aprobar una comprobación, cambia `[ ]` por `[x]`. Si falla, mantenla pendiente y añade una sola línea con el motivo y la tarea relacionada.
