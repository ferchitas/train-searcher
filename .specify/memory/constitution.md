# Train Searcher Constitution

Web personal que, dada una fecha, un origen y un destino, consulta Renfe, Ouigo e Iryo y devuelve la ida y la vuelta más baratas que cumplan las preferencias horarias del usuario.

## Core Principles

### I. Arquitectura hexagonal estricta
Regla de dependencia: `domain` ← `application` ← `infrastructure`. Nunca al revés.
- `domain/`: Rust puro (`std`, sin frameworks, sin I/O, sin `async` de runtime). Contiene modelos, value objects, reglas y errores de dominio.
- `application/`: casos de uso (commands/queries) y orquestación. Accede al exterior solo mediante puertos definidos en `domain/port/out/`.
- `infrastructure/`: único lugar para `axum`, `reqwest`, `sqlx`/SQLite, navegador headless, serde y configuración.
- Un bounded context por carpeta (`search`, `favorites`, y los que surjan, p. ej. `accounts`).
- Puertos pequeños y enfocados, uno por operación. Los nombres de puertos no mencionan tecnología.
- Los handlers se invocan desde un bus/dispatcher, nunca directamente desde los controladores HTTP.

### II. Proveedores de trenes como adaptadores aislados
- Existe un puerto `TrainProvider` (búsqueda de trayectos por origen, destino y fecha). Renfe, Ouigo e Iryo son tres adaptadores independientes.
- Estrategia híbrida: HTTP directo a los endpoints internos primero; navegador headless (o sidecar) solo en el operador que lo exija. Cambiar de técnica en un operador no toca dominio ni aplicación.
- Un operador que falla (timeout, bloqueo, cambio de formato) NO rompe la búsqueda: se devuelven los resultados de los demás y se informa del fallo parcial.
- Cada adaptador normaliza al modelo de dominio y valida lo recibido; un formato desconocido es un error explícito, nunca datos inventados.
- Uso personal y respetuoso: límite de frecuencia por operador, caché de resultados con TTL, `User-Agent` honesto cuando sea posible, sin evadir captchas ni credenciales ajenas.

### III. Test-First (NON-NEGOTIABLE)
Red → Green → Refactor, un test cada vez.
1. Escribir un test que falle y confirmar que falla.
2. Código mínimo para que pase.
3. Refactor sin cambiar comportamiento, con todo en verde.
Ningún código de producción sin test fallido previo. Commits: `test:` → `feat:` → `refactor:`.

### IV. Cobertura y niveles de test
- Mínimo 85 % de líneas y ramas por módulo (medido con `cargo llvm-cov`). El CI falla si no se alcanza; no se baja el umbral global, se excluye con justificación explícita.
- Unit (dominio, handlers, mapeadores, validadores), integración (adaptadores contra fixtures HTML/JSON grabadas y SQLite en memoria o temporal), componente (API HTTP con `axum` + `tower::ServiceExt`), contrato (formato de cada operador mediante fixtures versionadas) y E2E del frontend.
- Los tests de adaptadores NUNCA llaman a los operadores reales; usan fixtures o mocks HTTP (`wiremock`). Los smoke tests reales son manuales y opcionales.
- Frontend Angular: pruebas unitarias con el runner por defecto del Angular CLI (Vitest; Jasmine/Karma o Jest también aceptados), y E2E con Playwright.

### V. Reglas de negocio en el dominio, configurables
- Preferencias por defecto: la ida sale como muy tarde a las 09:00 y se prioriza la salida más temprana; la vuelta sale entre las 14:00 y las 18:00 y se prioriza la más cercana a la banda 16:00–17:00.
- Son valores por defecto configurables (`TimePreferences`, `AbonoSettings`), nunca constantes dispersas.
- Selección por tramo (ida y vuelta se optimizan de forma independiente): gana el menor **precio efectivo**. El abono de Renfe es la última opción: solo se usa si todas las compras directas en franja son más caras que su precio por trayecto. Desempate por mejor hora del tramo. La selección se calcula en el dominio, no en el frontend.
- Dinero con tipo decimal/entero en céntimos, nunca `f64`. Horas con zona `Europe/Madrid`.

### VI. Favoritos y persistencia
- Los pares origen/destino favoritos, cuando se implementen, se guardan en SQLite (nunca en almacenamiento del navegador).
- El modelo se diseña para crecer hacia usuarios y cuentas: favoritos referencian un `owner_id` (usuario único por defecto hoy) para no migrar el esquema después.
- Acceso a datos solo tras puertos de salida. Esquema versionado con migraciones (`sqlx migrate`), nunca editadas una vez aplicadas.

### VII. Asincronía y concurrencia
- Las búsquedas a los tres operadores se lanzan en paralelo con timeout individual y cancelación.
- Los puertos de salida son `async`. Sin bloqueo del runtime con trabajo síncrono.

### VIII. Errores, trazabilidad y seguridad
- Errores tipados por capa (`thiserror`): dominio sin HTTP; adaptadores devuelven errores de salida; el mapeo a HTTP ocurre en un único punto de infraestructura. Códigos con prefijo estable (`DOM_`, `IN_`, `OUT_`) y forma de respuesta `{ "error": { "code": "...", "message": "..." } }`.
- Logging estructurado con `tracing` en cada adaptador (petición, éxito, fallo). No se registran secretos, cookies ni tokens.
- Secretos y configuración solo por entorno; nunca en el repositorio. Entradas validadas en el borde. CORS restringido.

### IX. Simplicidad
YAGNI. Sin abstracciones ni dependencias sin necesidad demostrada. Cada complejidad añadida se justifica en el plan.

## Technology Constraints

- **Repositorio**: monorepo. `backend/` (Rust, cargo workspace), `frontend/` (Angular), `contracts/` (OpenAPI `/v1`, fuente única del contrato), `specs/` (Spec Kit). Las specs son verticales (back + front en la misma feature). CI con filtros por ruta: `backend/**` → cargo, `frontend/**` → Angular, `contracts/**` → ambos.
- **Backend**: Rust (edición estable más reciente), `axum`, `tokio`, `reqwest`, `sqlx` + SQLite, `serde`, `tracing`, `thiserror`.
- **Frontend**: Angular (versión estable actual, standalone components, signals), TypeScript en modo estricto.
- **Contrato API**: OpenAPI versionado (`/v1/...`), recursos en plural, `204` para mutaciones sin cuerpo. El cliente Angular se genera o valida contra el contrato.
- **Calidad**: `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`, ESLint y tests del frontend en CI.
- **Scraping**: ver Principio II. Si un operador exige navegador, se aísla en su adaptador o en un proceso independiente.

## Development Workflow

- Flujo Spec Kit: constitution → specify → clarify → plan → tasks → analyze → implement.
- GitFlow simplificado: `main` estable, ramas `feat/*`, `fix/*`, `chore/*`. Commits en Conventional Commits (`<type>(<scope>): <description>`).
- Ninguna feature se fusiona con tests rojos, cobertura por debajo del umbral, ni clippy/lint con avisos.
- Revisión: la violación de la regla de dependencia, de la asincronía o del Test-First es bloqueante.

## Governance

Esta constitución prevalece sobre cualquier otra práctica del repositorio. Las enmiendas requieren documentar el motivo y el impacto, y actualizar plantillas dependientes. Cambios de versión: MAJOR por eliminar o redefinir principios, MINOR por añadir o ampliar, PATCH por aclaraciones. Todo plan y toda revisión verifican el cumplimiento.

**Version**: 1.2.1 | **Ratified**: 2026-12-31 | **Last Amended**: 2026-12-31
