# Tokens de Aurora empaquetados

`biglex-app-base.json` es una **copia literal** de los tokens globales de Core:

- Origen: `Docs/global/design/palettes/biglex-app-base.json` (Documentación Core).
- Versión consumida: `1.0.0`.
- Identificador de la paleta: `biglex-app-base`.

La copia viaja con la compilación: la aplicación no consulta Core en tiempo de ejecución y declara la versión que consume. `src/ui/theme.rs` adapta esos valores a roles de tema para GPUI y su prueba `aurora_matches_vendored_tokens` falla si el módulo se desvía de la copia.

## Cómo actualizar la copia

1. Copiar el archivo de Core sin modificarlo.
2. Actualizar los valores de `aurora(false)` y `aurora(true)` en `src/ui/theme.rs` para que coincidan con la copia.
3. Ejecutar `mise test` y comprobar que la versión declarada sigue siendo la esperada.
4. Registrar la adopción en el proceso activo correspondiente.

La paleta **Clásico** no procede de Core: conserva la paleta propia de Gallery-DL GUI (referencia histórica `v-kmp`) y sus valores viven en `src/ui/theme.rs`.
