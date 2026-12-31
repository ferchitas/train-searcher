# Contratos

`openapi.yaml` es la **fuente única** del contrato HTTP entre `frontend/` y `backend/` (constitución, Technology Constraints; research R13).

## Reglas

- **Versionado en la ruta**: todas las rutas cuelgan de `/v1/`. Un cambio incompatible (eliminar o renombrar un campo, endurecer una validación existente, cambiar un código de estado) exige una nueva versión `/v2/` que convive con `/v1/` hasta que el frontend migre.
- **Cambios compatibles** (añadir un endpoint, un campo opcional en la respuesta o un valor de error nuevo) se hacen en `/v1/` subiendo la versión menor de `info.version`.
- Recursos en plural; `204` para mutaciones sin cuerpo; errores con la forma `{ "error": { "code": "...", "message": "..." } }`.
- Toda modificación se hace aquí primero (spec → contrato → código). Las specs de cada feature pueden proponer cambios en `specs/NNN-*/contracts/`, que se promueven a este fichero en la primera tarea de la feature.

## Verificación

- **Backend**: los tests de componente validan cada respuesta contra este esquema con el crate `jsonschema`.
- **Frontend**: `npm run api:types` genera `frontend/src/app/core/api/schema.d.ts`; `npm run api:check` falla en CI si el fichero generado no coincide con el del repositorio.
- Lint: `npx @redocly/cli lint contracts/openapi.yaml`.
