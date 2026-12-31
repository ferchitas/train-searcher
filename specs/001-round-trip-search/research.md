# Research: Búsqueda de ida y vuelta (001)

Fase 0 del plan. Cada decisión: **Decisión**, **Motivo**, **Alternativas**.

## R1. Separación de capas en Rust

- **Decisión**: cargo workspace con un crate por capa: `ts-domain`, `ts-application`, `ts-infrastructure` y el binario `ts-server`. Cada crate organiza sus módulos por bounded context (`search`, `abono`, `access`) más `shared`.
- **Motivo**: la regla de dependencia (`domain` ← `application` ← `infrastructure`) la impone el compilador: `ts-domain` no tiene dependencias de frameworks en su `Cargo.toml`.
- **Alternativas**: un único crate con módulos (la regla solo se vigila en revisión, fácil de romper).

## R2. Tipos de fecha, hora y dinero en el dominio

- **Decisión**: el dominio usa value objects propios y solo `std`:
  - `ServiceDate` (año, mes, día validados, con comparación).
  - `ClockTime` (minutos desde medianoche, 0..1439).
  - `Minutes` (duración).
  - `Money` (céntimos `i64`, solo EUR).
  La conversión desde/hacia `Europe/Madrid` la hace infraestructura con `jiff` (tz database incluida). La fecha "hoy" y la hora actual llegan por el puerto `Clock`.
- **Motivo**: la constitución exige dominio en Rust puro. Las reglas solo necesitan comparar horas locales y restar minutos dentro de un día de servicio; no necesitan aritmética de zonas horarias.
- **Alternativas**: `chrono`/`jiff` en dominio (dependencia externa en el núcleo); `f64` para precios (prohibido).

## R3. Framework HTTP, TLS y servicio del frontend

- **Decisión**: el backend usa `axum` 0.8 + `tokio`, con TLS mediante `axum-server` y `rustls` (certificado y clave por configuración). El mismo binario sirve el build de Angular como estáticos (`tower-http::ServeDir`) y la API bajo `/v1`.
- **Motivo**:
  - Un solo origen, así que CORS queda cerrado (no hace falta permitir ningún origen externo) y las cookies `SameSite=Strict` funcionan sin configuración extra.
  - Un único proceso que desplegar en el PC de casa.
  - HTTPS nativo (FR-026).
- **Alternativas**: un reverse proxy separado (Caddy/nginx), que es una pieza más que mantener; frontend y backend en orígenes distintos (exige CORS y complica las cookies).
- **Certificado en LAN**: `mkcert` genera una CA local de confianza para los dispositivos de casa. Si más adelante se expone por VPN (Tailscale), se puede usar el certificado de Tailscale sin cambiar código.

## R4. Autenticación, sesión y CSRF

- **Decisión**:
  - **Contraseña**: una sola, guardada como hash Argon2id (crate `argon2`). Se aporta como hash PHC en la variable `TS_OWNER_PASSWORD_HASH`, que se genera con `ts-server hash-password`. Si la variable falta, el servidor **no arranca** (edge case "primer arranque").
  - **Sesión**: `tower-sessions` con store SQLite (`tower-sessions-sqlx-store`). Cookie `HttpOnly`, `Secure` y `SameSite=Strict`, que caduca tras 7 días sin uso. El id de sesión se rota al hacer login.
  - **CSRF**: además de `SameSite=Strict`, se usa un token sincronizado por sesión. Se entrega en `GET /v1/sessions/current` y es obligatorio en la cabecera `X-CSRF-Token` en toda petición que no sea GET (salvo el login).
  - **Comparación de contraseña**: la hace `argon2` (tiempo constante). El error de login es genérico.
- **Motivo**: cumple FR-023, FR-024 y SC-006 sin cuentas de usuario y sin guardar secretos en el repositorio.
- **Alternativas**: JWT en `localStorage` (expuesto a XSS y sin revocación); Basic Auth (sin logout y con la contraseña en cada petición); asistente de primer arranque (más superficie de ataque; se descarta frente a la variable de entorno).

## R5. Límites de frecuencia

- **Decisión**: limitador propio en memoria con ventana deslizante (`access/rate_limit.rs`). `tower_governor` cuenta todas las peticiones y no puede expresar "N fallos → bloqueo", así que se descarta.
  - Login: 5 intentos fallidos por minuto por IP. Al superarlo, bloqueo de 15 min con respuesta `429` y `Retry-After`.
  - Búsquedas: 10 por minuto por sesión, con `429`.
  - Hacia operadores: un limitador por operador (por defecto 1 petición cada 3 s), implementado como decorador del puerto (R7).
- **Motivo**: FR-005, FR-025 y SC-006.
- **Alternativas**: limitar en un reverse proxy (descartado en R3).

## R6. Cabeceras de seguridad, validación y logs

- **Decisión**:
  - **Cabeceras**: se añaden con middleware `tower-http` (`SetResponseHeader`):
    - `Content-Security-Policy: default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; object-src 'none'; base-uri 'self'; form-action 'self'` (`'unsafe-inline'` solo en estilos: Angular inyecta los estilos de componente en tiempo de ejecución; los scripts siguen limitados a `'self'`)
    - `Strict-Transport-Security: max-age=31536000`
    - `X-Content-Type-Options: nosniff`
    - `Referrer-Policy: no-referrer`
    - `X-Frame-Options: DENY` (para navegadores sin `frame-ancestors`)
  - **Validación**: los DTO de entrada se deserializan con `serde` (`deny_unknown_fields`) y se convierten a value objects en el mapper de entrada; los errores de conversión producen `400` con código `IN_*`.
  - **Logs**: `tracing` con un filtro de campos sensibles. La contraseña, la cookie, el token CSRF y `TS_*_SECRET` nunca se registran. Los errores `5xx` devuelven un mensaje genérico y el detalle va solo al log.
  - **Red**: escucha por defecto en la IP LAN configurada (`TS_BIND_ADDR`). Escuchar en `0.0.0.0` exige poner explícitamente `TS_ALLOW_PUBLIC_BIND=true` (FR-028).
- **Motivo**: FR-026, FR-027 y FR-028; Principio VIII.

## R7. Consulta a operadores: paralelismo, timeout, caché y fallo parcial

- **Decisión**:
  - **Puerto**: `TrainProvider::find_trains(&self, route, date) -> BoxFuture<'_, Result<FetchedOffers, ProviderError>>`, donde `BoxFuture` se define en el dominio como `Pin<Box<dyn Future<Output = T> + Send + 'a>>` (solo `std`, compatible con `dyn`, sin runtime).
  - **Paralelismo**: el handler `PlanTripHandler` lanza los proveedores en paralelo con `futures::join_all`; esa dependencia vive en `ts-application`, no en el dominio.
  - **Decoradores en infraestructura**, en este orden:
    1. `TimeoutProvider` (15 s por defecto, configurable);
    2. `RateLimitedProvider`;
    3. `CachedProvider` (TTL 10 min; la clave es operador + ruta + fecha; guarda el instante de obtención para mostrar la antigüedad de los datos).
  - **Fallo parcial**: si un proveedor falla, es un `ProviderOutcome::Failed(operator, reason)` y la búsqueda devuelve resultados y avisos. Si fallan todos, la respuesta es `200` con `legs` vacíos y aviso `ALL_PROVIDERS_FAILED`; la UI ofrece reintentar.
  - **Respuesta**: de una vez (aclaración 1), sin streaming.
- **Motivo**: FR-003 a FR-005, Principios II y VII. La caché y el límite no se mezclan con la lógica del adaptador real, así 003–005 solo implementan HTTP y parseo.
- **Alternativas**: SSE o streaming (descartado por el usuario); caché en SQLite (innecesaria para TTL de 10 min y un solo usuario).

## R8. Proveedores en esta feature

- **Decisión**: 001 entrega el puerto y un adaptador `FixtureTrainProvider` por operador, que lee JSON de `backend/fixtures/trains/{operator}/`. Se activa con `TS_PROVIDERS=fixture` (por defecto en desarrollo). Los adaptadores reales los entregan 003, 004 y 005.
- **Motivo**: la spec dice que 001 se valida con datos de prueba; permite construir y probar UI, dominio y API antes del scraping.
- **Alternativas**: empezar por Renfe real (bloquea 001 con la incertidumbre del scraping).

## R9. Ciudades en 001

- **Decisión**: 001 incluye un puerto `CityCatalog` con un adaptador en memoria que contiene un listado semilla (Madrid, Barcelona, Valencia, Sevilla, Málaga, Zaragoza, Alicante, Córdoba). Se expone en `GET /v1/cities` sin búsqueda de texto. La feature 002 sustituye el adaptador (SQLite, búsqueda sin tildes, alias, códigos por operador) sin cambiar el contrato de 001.
- **Motivo**: 001 necesita elegir origen y destino; 002 es independiente.

## R10. Bus / dispatcher (CQRS)

- **Decisión**: en `ts-application`, un `Dispatcher` mínimo con traits `QueryHandler<Q>` / `CommandHandler<C>` y registro tipado (`Arc<dyn …>`) que se construye en `ts-server` (composition root). Los controladores `axum` reciben `Arc<Dispatcher>` vía `State` y nunca un handler concreto.
- **Operaciones de 001**:
  - queries: `PlanTripQuery`, `GetAbonoSettingsQuery`, `ListCitiesQuery`;
  - commands: `UpdateAbonoSettingsCommand`.
  - Login y logout son infraestructura de acceso: no son casos de uso de negocio y van como middleware y controlador de `access`.
- **Motivo**: Principio I, sin dependencias de terceros (Principio IX).
- **Alternativas**: crates de mediator genéricos (dependencia sin necesidad).

## R11. Persistencia

- **Decisión**: SQLite con `sqlx` 0.9 y migraciones en `backend/migrations/`. Tablas: `owners`, `abono_settings` y la tabla de sesiones de `tower-sessions`. Se usa `owner_id = 1` por defecto, sembrado por migración. Si no hay fila de abono, se usan los valores por defecto del dominio (31 €; AVE, Avlo, Alvia, Euromed e Intercity; disponible).
- **Motivo**: Principio VI y FR-012a.

## R12. Frontend

- **Decisión**:
  - **Base**: Angular estable actual (fijada en el scaffold), standalone components, signals, `strict` TypeScript.
  - **Tipos y llamadas**: tipos generados desde OpenAPI con `openapi-typescript`, que valida el contrato en CI, y llamadas con `HttpClient` tipado.
  - **CSRF**: un interceptor añade `X-CSRF-Token`.
  - **Sesión**: un guard redirige a `/login` si la API responde `401` y conserva el formulario en `sessionStorage` (edge case "sesión caducada").
  - **Tests**: unitarios con el runner por defecto del Angular CLI (Vitest en versiones actuales) con umbral de cobertura del 85 %; E2E con Playwright contra el backend en modo `fixture`.
- **Motivo**: constitución (Technology Constraints, Principio IV).
- **Nota**: la constitución citaba "Jasmine/Karma o Jest". Se amplía a "runner por defecto del Angular CLI (Vitest)" mediante una enmienda MINOR (v1.2.0).

## R13. Contrato y verificación

- **Decisión**: `contracts/openapi.yaml` (raíz del monorepo) es la fuente única. Este plan lo define en `specs/001-round-trip-search/contracts/openapi.yaml` y la primera tarea lo copia a la raíz. Las pruebas de contrato son dos:
  - **Backend**: los tests de componente (`tower::ServiceExt::oneshot`) validan cada respuesta contra el esquema con el crate `jsonschema`.
  - **Frontend**: compila contra los tipos generados.
- **Motivo**: Technology Constraints (contrato único, versionado `/v1`).

## R14. Cobertura y CI

- **Decisión**: GitHub Actions con filtros por ruta.
  - **Backend**: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo llvm-cov --fail-under-lines 85` y un script que comprueba el 85 % de líneas y ramas por crate/módulo desde el informe JSON.
  - **Frontend**: lint, tests con umbral del 85 % y Playwright.
- **Motivo**: Principio IV.

## R15. Despliegue en el PC de casa

- **Decisión**: un binario `ts-server` más la carpeta de estáticos y el fichero SQLite. Se instala como servicio del sistema (systemd o servicio de Windows mediante `nssm`/`sc`); se documenta en el quickstart. Docker queda como opción, no requisito.
- **Motivo**: simplicidad (Principio IX). El servidor siempre está encendido y en la LAN.

## R16. Constitución: regla de selección

- **Hallazgo**: el Principio V dice "gana el de menor precio; desempate salida más temprana". La spec aclarada define:
  - el precio efectivo, con el abono como última opción;
  - el desempate de la vuelta por cercanía a la banda 16:00–17:00;
  - la ida y la vuelta optimizadas por separado;
  - el listado ordenado por hora.
- **Decisión**: enmienda MINOR v1.2.0. El Principio V pasa a describir la selección por precio efectivo con desempate por "mejor hora" según el tramo, y añade la banda preferida de vuelta a `TimePreferences`.
