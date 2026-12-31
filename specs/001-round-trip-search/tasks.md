---
description: "Task list for 001-round-trip-search"
---

# Tasks: Búsqueda de ida y vuelta

**Input**: documentos de diseño en `specs/001-round-trip-search/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/openapi.yaml, quickstart.md

**Tests**: OBLIGATORIOS. La constitución (Principio III, Test-First) exige que en cada tarea de test se escriba primero el test, se confirme que **falla** y solo después se implemente. Commits: `test:` → `feat:` → `refactor:`.

**Organization**: por historia de usuario (US1–US4 de spec.md). La seguridad (FR-023–028) es transversal y bloqueante, por eso va en Foundational.

**Squad**: la columna "Owner" de las issues se deriva del prefijo de ruta:
- `backend/` → Bender
- `frontend/` → Amy
- tests E2E y de contrato → Hermes
- seguridad → Kif
- CI y contrato → Farnsworth

## Format: `[ID] [P?] [Story] Description`

- **[P]**: paralelizable (ficheros distintos, sin dependencias pendientes)
- **[Story]**: US1–US4
- Rutas: `backend/crates/<crate>/src/...`, `frontend/src/app/...`, `contracts/`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: esqueleto del monorepo, toolchains y CI.

- [X] T001 Crear el workspace Cargo `backend/Cargo.toml` con los crates `ts-domain`, `ts-application`, `ts-infrastructure` y `ts-server` en `backend/crates/` (edición 2024, `[workspace.lints]` con `clippy::all = deny`). `ts-domain` no tiene dependencias externas (plan.md, R1).
- [X] T002 [P] Copiar `specs/001-round-trip-search/contracts/openapi.yaml` a `contracts/openapi.yaml` (fuente única, R13) y añadir `contracts/README.md` con la regla de versionado `/v1`.
- [X] T003 [P] Hacer el scaffold de Angular en `frontend/`: standalone, `strict`, routing, SCSS, runner de tests por defecto (Vitest) con umbral de cobertura del 85 % en `frontend/angular.json` o en la configuración del runner, ESLint (`ng add @angular-eslint/schematics`) y Playwright en `frontend/e2e/`.
- [X] T004 [P] Añadir el script `npm run api:types` en `frontend/package.json`, que genere `frontend/src/app/core/api/schema.d.ts` desde `contracts/openapi.yaml` con `openapi-typescript`, y el script `npm run api:check` que falle si el fichero generado difiere del que está en el repo.
- [X] T005 [P] Configurar `backend/rustfmt.toml`, `backend/clippy.toml` y `backend/.cargo/config.toml` (alias `cov = "llvm-cov --workspace --fail-under-lines 85"`).
- [X] T006 [P] Crear `.env.example` en la raíz con las variables de quickstart.md (sin valores secretos) y ampliar `.gitignore` con `.env`, `backend/target/`, `backend/data/`, `frontend/dist/`, `frontend/node_modules/`, `*.pem` y `*.key`.
- [X] T007 [P] Crear el workflow `.github/workflows/backend.yml`, con filtro de rutas `backend/**` y `contracts/**`. Pasos: fmt, clippy `-D warnings`, test y `cargo llvm-cov --fail-under-lines 85`.
- [X] T008 [P] Crear el workflow `.github/workflows/frontend.yml`, con filtro de rutas `frontend/**` y `contracts/**`. Pasos: `npm ci`, `api:check`, lint, test con cobertura y Playwright (este último después del build del backend en modo fixture).
- [X] T009 [P] Crear el script `backend/scripts/check-coverage-per-module.py`, que lea el JSON de `cargo llvm-cov --json` y falle si algún módulo queda por debajo del 85 % de líneas o de ramas. Añadirlo a `.github/workflows/backend.yml`.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: shared kernel, dispatcher, errores, configuración, persistencia, servidor HTTPS y acceso seguro. Ninguna historia empieza antes de que esta fase termine.

### Shared kernel (`ts-domain::shared`)

- [X] T010 [P] Test y luego implementación de `Money` en `backend/crates/ts-domain/src/shared/money.rs` (data-model.md `Money.cents`): rechaza negativos; suma y comparación; formato `"31,00 €"`.
- [X] T011 [P] Test y luego implementación de `ServiceDate` en `backend/crates/ts-domain/src/shared/service_date.rs` (data-model.md `ServiceDate.year/month/day`): fechas inválidas, bisiestos, `Ord`, parseo `YYYY-MM-DD`.
- [X] T012 [P] Test y luego implementación de `ClockTime` y `Minutes` en `backend/crates/ts-domain/src/shared/clock_time.rs` (data-model.md `ClockTime.minutes`, `Minutes`): rango 0..=1439, parseo `HH:MM`, diferencia en minutos. Igual para `Timestamp` en `backend/crates/ts-domain/src/shared/timestamp.rs` (data-model.md `Timestamp.epoch_seconds`): rechaza negativos, `Ord`, formato RFC 3339.
- [X] T013 [P] Test y luego implementación de `Operator`, `TrainType`, `CityId` y `OwnerId` en `backend/crates/ts-domain/src/shared/identifiers.rs` (data-model.md `Operator`, `TrainType`, `CityId`, `OwnerId`): `Operator::from` desconocido → `DOM_SHARED_001`; normalización de `TrainType`; patrón de `CityId`; `OwnerId > 0`.
- [X] T014 [P] Definir `DomainError` (código y mensaje, sin HTTP) y el alias `BoxFuture` en `backend/crates/ts-domain/src/shared/{error.rs,future.rs}` (data-model.md "Mapa de errores").

### Aplicación e infraestructura común

- [X] T015 Test y luego implementación de `Dispatcher` con `QueryHandler<Q>` y `CommandHandler<C>` en `backend/crates/ts-application/src/shared/dispatcher.rs` (R10): registro tipado, despacho y error si falta un handler.
- [X] T016 [P] Test y luego implementación de la carga de configuración por entorno en `backend/crates/ts-infrastructure/src/shared/config.rs`, con las variables de quickstart.md. Falla si faltan `TS_OWNER_PASSWORD_HASH` o `TS_SESSION_SECRET`. Rechaza el bind `0.0.0.0` sin `TS_ALLOW_PUBLIC_BIND=true` (FR-028).
- [X] T017 [P] Test y luego implementación del mapeo de errores a HTTP en `backend/crates/ts-infrastructure/src/shared/error_mapping.rs`. Es el punto único que convierte `DOM_`/`IN_`/`OUT_` en el código HTTP y el cuerpo `ErrorResponse` (contracts/openapi.yaml). Un `5xx` devuelve mensaje genérico (FR-027).
- [X] T018 [P] Configurar `tracing` en `backend/crates/ts-infrastructure/src/shared/tracing.rs` con redacción de campos (`password`, `cookie`, `csrf`, `*_secret`). Un test comprueba que no aparecen en la salida capturada (FR-027).
- [X] T019 [P] Test y luego implementación del middleware de cabeceras de seguridad (CSP, HSTS, `nosniff`, `Referrer-Policy`, `frame-ancestors`) en `backend/crates/ts-infrastructure/src/shared/security_headers.rs` (FR-026, R6).
- [X] T020 [P] Test y luego implementación del adaptador `SystemClock` (puerto `Clock`, con `jiff` y `Europe/Madrid`) en `backend/crates/ts-infrastructure/src/search/adapter/out/clock.rs` (FR-006). El puerto se declara en `backend/crates/ts-domain/src/search/port/out/clock.rs`.
- [X] T021 Crear el pool SQLite y las migraciones `backend/migrations/0001_owners.sql` (con la semilla `id = 1`) y `0002_sessions.sql` en `backend/crates/ts-infrastructure/src/shared/db.rs` (data-model.md "Esquema SQLite"). Test de integración con SQLite temporal.

### Acceso seguro (FR-023–FR-028)

- [X] T022 Test y luego implementación del subcomando `hash-password` (Argon2id, salida PHC) en `backend/crates/ts-infrastructure/src/access/password.rs`, con verificación en tiempo constante (R4).
- [X] T023 Test de componente (fallido) en `backend/crates/ts-infrastructure/tests/access_component.rs`. Cubre:
  - `POST /v1/sessions` correcto → `204` con cookie `HttpOnly`, `Secure` y `SameSite=Strict`;
  - contraseña errónea → `401` `IN_ACCESS_001`;
  - `GET /v1/sessions/current` → `csrfToken`;
  - `DELETE` sin CSRF → `403`;
  - ruta protegida sin cookie → `401` `IN_ACCESS_002`.
- [X] T024 Implementar las sesiones (`tower-sessions` con store SQLite, caducidad por inactividad de 7 días y rotación del id al hacer login) y el controlador de `/v1/sessions` en `backend/crates/ts-infrastructure/src/access/{session.rs,controller.rs}` hasta que T023 pase (FR-023, FR-024).
- [X] T025 Implementar el middleware de autenticación y el de CSRF (`X-CSRF-Token` en toda petición no-GET salvo el login) en `backend/crates/ts-infrastructure/src/access/guard.rs` (FR-024).
- [X] T026 Test y luego implementación de los límites con `tower_governor` en `backend/crates/ts-infrastructure/src/access/rate_limit.rs` (R5, SC-006): login, 5 fallos por minuto por IP → `429` con `Retry-After` y bloqueo de 15 min; búsquedas, 10 por minuto por sesión.
- [X] T027 Crear el composition root en `backend/crates/ts-server/src/main.rs`:
  - CLI con los subcomandos `serve` y `hash-password`;
  - TLS con `axum-server` y `rustls`, usando `TS_TLS_CERT`/`TS_TLS_KEY`;
  - `ServeDir` para `frontend/dist` con fallback a `index.html`;
  - capas de seguridad, router `/v1`, `Dispatcher` en `State`.
  - El servidor no arranca si la configuración es inválida (edge case "primer arranque").

### Frontend común

- [ ] T028 [P] Test y luego implementación de `csrfInterceptor` (añade `X-CSRF-Token` en peticiones no-GET) y `authErrorInterceptor` (un `401` redirige a `/login` y guarda el formulario de búsqueda en `sessionStorage`) en `frontend/src/app/core/http/`.
- [ ] T029 [P] Test y luego implementación de `SessionService` (signals: autenticado y token CSRF) y `authGuard` en `frontend/src/app/core/auth/`.
- [ ] T030 Test y luego implementación de la pantalla de login en `frontend/src/app/features/login/` (contraseña, error genérico, mensaje de "demasiados intentos" ante un `429`) y de las rutas en `frontend/src/app/app.routes.ts`.
- [ ] T031 [P] Test y luego implementación de los pipes `money` (céntimos → `"31,00 €"`) y `clockTime` en `frontend/src/app/shared/format/` (FR-021).

**Checkpoint**: el servidor arranca por HTTPS, se puede entrar y salir, y las rutas protegidas responden `401` sin sesión.

---

## Phase 3: User Story 1 - Saber qué ida y qué vuelta comprar y dónde (Priority: P1) 🎯 MVP

**Goal**: recomendación por tramo (directa o abono) y coste total, con ajustes del abono persistidos, interruptor "usar abono" y modo "solo un tramo".

**Independent Test**: con los fixtures `madrid-valencia-cheap-direct`, `madrid-valencia-abono` y `madrid-valencia-tie-31` (quickstart.md), la recomendación, la forma de compra, el precio y el total de cada tramo coinciden con el cálculo manual (SC-002).

### Tests for User Story 1 ⚠️ (escribir primero, deben fallar)

- [ ] T032 [P] [US1] Tests unitarios de `Route` y `TripType` en `backend/crates/ts-domain/src/search/valueobject/route.rs` (data-model.md `Route.origin`, `Route.destination`, `TripType`): origen igual a destino → `DOM_SEARCH_001`; `reversed()`.
- [ ] T033 [P] [US1] Tests unitarios de `TripRequest` en `backend/crates/ts-domain/src/search/valueobject/trip_request.rs` (data-model.md `TripRequest.trip_type`, `TripRequest.outbound_date`, `TripRequest.return_date`, `TripRequest.use_abono`): fechas obligatorias según el tipo (`DOM_SEARCH_004`), fecha pasada (`DOM_SEARCH_002`), vuelta anterior a la ida (`DOM_SEARCH_003`), vuelta el mismo día por defecto.
- [ ] T034 [P] [US1] Tests unitarios de `DepartureWindow`, `PreferredBand` y `TimePreferences` en `backend/crates/ts-domain/src/search/valueobject/time_preferences.rs` (data-model.md `DepartureWindow.from/to`, `PreferredBand.from/to`, `TimePreferences.*`): límites inclusivos 09:00, 14:00 y 18:00; `distance_to`; valores por defecto.
- [ ] T035 [P] [US1] Tests unitarios de `AbonoSettings` y `AbonoPolicy` en `backend/crates/ts-domain/src/abono/model/abono_settings.rs` (data-model.md `AbonoSettings.price_per_leg`, `AbonoSettings.covered_types`, `AbonoSettings.available`): precio ≤ 0 → `DOM_ABONO_001`; tipos vacíos → `DOM_ABONO_002`; valores por defecto; `is_active` y `covers`.
- [ ] T036 [P] [US1] Tests unitarios de `TrainOffer` en `backend/crates/ts-domain/src/search/model/train_offer.rs` (data-model.md `TrainOffer.train_number`, `TrainOffer.arrival_day_offset`, `TrainOffer.duration`, `TrainOffer.direct_price`): validación e identidad para deduplicar.
- [ ] T037 [US1] Tests unitarios de la recomendación de `LegPlanner` (solo en franja) en `backend/crates/ts-domain/src/search/service/leg_planner.rs`, cubriendo:
  - directo ≤ 31 → `Direct`;
  - todos > 31 con tren cubierto → `Abono` en el de mejor hora;
  - empate a 31 → `Direct`;
  - empate de precio → mejor hora de ida o de vuelta (banda 16–17);
  - política inactiva → solo `Direct`;
  - sin tren cubierto → el directo más barato;
  - `not_before` (FR-013–FR-017).
- [ ] T038 [P] [US1] Tests de `PlanTripHandler` con proveedores y repositorios falsos en `backend/crates/ts-application/src/search/query/plan_trip.rs`:
  - la vuelta usa `route.reversed()`;
  - la vuelta el mismo día respeta la llegada de la ida (FR-017);
  - `OutboundOnly`/`ReturnOnly` solo calculan su tramo (FR-001a);
  - el total es la suma de los tramos;
  - deduplicación;
  - `not_before` se calcula en el handler con `Clock` (hora actual si la fecha es hoy; máximo con la llegada de la ida en mismo día) y se pasa a `LegPlanner`;
  - si la ida recomendada llega al día siguiente, la vuelta del mismo día queda en `NoTrains`.
- [ ] T039 [P] [US1] Tests de `GetAbonoSettingsHandler` y `UpdateAbonoSettingsHandler` en `backend/crates/ts-application/src/abono/{query,command}/`.
- [ ] T040 [P] [US1] Test de integración del repositorio SQLite de abono en `backend/crates/ts-infrastructure/tests/abono_sqlite.rs`: sin fila devuelve los valores por defecto; guardar y leer; persiste tras reabrir la base de datos (US1-8).
- [ ] T041 [P] [US1] Test de integración de `FixtureTrainProvider` en `backend/crates/ts-infrastructure/tests/fixture_provider.rs`: lee `backend/fixtures/trains/{operator}/{scenario}.json`; un escenario inexistente devuelve una lista vacía.
- [ ] T042 [P] [US1] Tests de componente y contrato en `backend/crates/ts-infrastructure/tests/search_component.rs` para `GET /v1/trip-plans`, `GET /v1/cities`, `GET` y `PUT /v1/abono-settings`. Las respuestas se validan contra `contracts/openapi.yaml` con `jsonschema`; la entrada inválida da `400` `IN_SEARCH_001`/`DOM_*`.

### Implementation for User Story 1

- [ ] T043 [P] [US1] Implementar `Route` y `TripType` hasta que T032 pase, en `backend/crates/ts-domain/src/search/valueobject/route.rs` (data-model.md `Route.origin`, `Route.destination`, `TripType`).
- [ ] T044 [P] [US1] Implementar `TripRequest` hasta que T033 pase, en `backend/crates/ts-domain/src/search/valueobject/trip_request.rs` (data-model.md `TripRequest.route`, `TripRequest.trip_type`, `TripRequest.outbound_date`, `TripRequest.return_date`, `TripRequest.use_abono`, tabla "Validación de `TripRequest`").
- [ ] T045 [P] [US1] Implementar `DepartureWindow`, `PreferredBand`, `TimePreferences` y `LegKind` hasta que T034 pase, en `backend/crates/ts-domain/src/search/valueobject/time_preferences.rs` (data-model.md `DepartureWindow.from/to`, `PreferredBand.from/to`, `TimePreferences.outbound/return_window/return_band/max_out_of_window`, `LegKind`).
- [ ] T046 [P] [US1] Implementar `AbonoSettings` y `AbonoPolicy` hasta que T035 pase, en `backend/crates/ts-domain/src/abono/model/abono_settings.rs` (data-model.md `AbonoSettings.*`, `AbonoPolicy`), y los puertos `LoadAbonoSettings` y `SaveAbonoSettings` en `backend/crates/ts-domain/src/abono/port/out/`.
- [ ] T047 [P] [US1] Implementar `TrainOffer`, `Candidate`, `PurchaseMethod`, `LegResult`, `TripPlan` y `Warning` en `backend/crates/ts-domain/src/search/model/` (data-model.md `TrainOffer.*`, `Candidate.*`, `PurchaseMethod`, `LegResult.*`, `TripPlan.*`, `Warning`), y los puertos `TrainProvider`, `CityCatalog` y `FetchedOffers` en `backend/crates/ts-domain/src/search/port/out/` (data-model.md "Puertos de salida", `FetchedOffers.offers`, `FetchedOffers.fetched_at`).
- [ ] T048 [US1] Implementar la recomendación de `LegPlanner` hasta que T037 pase, en `backend/crates/ts-domain/src/search/service/leg_planner.rs` (data-model.md "Servicio de dominio `LegPlanner`", pasos 1, 3, 4 y 5; `Candidate.abono_covered`, `Candidate.effective_price`, `Candidate.purchase`, `LegResult.recommendation`).
- [ ] T049 [US1] Implementar `PlanTripQuery` y `PlanTripHandler` (proveedores en paralelo con `futures::join_all`; cálculo de `not_before` con el puerto `Clock`) hasta que T038 pase, en `backend/crates/ts-application/src/search/query/plan_trip.rs` (data-model.md "Orquestación").
- [ ] T050 [P] [US1] Implementar `GetAbonoSettingsQuery`, `UpdateAbonoSettingsCommand`, sus handlers y `ListCitiesQuery` con su handler hasta que T039 pase, en `backend/crates/ts-application/src/{abono,search}/`.
- [ ] T051 [P] [US1] Crear la migración `backend/migrations/0003_abono_settings.sql` y el adaptador SQLite en `backend/crates/ts-infrastructure/src/abono/adapter/out/sqlite.rs` hasta que T040 pase (data-model.md `AbonoSettings.*`). El adaptador registra con `tracing` la petición, el éxito y el fallo de cada operación (Principio VIII); un test captura la salida y comprueba los tres eventos.
- [ ] T052 [P] [US1] Implementar `FixtureTrainProvider` en `backend/crates/ts-infrastructure/src/search/adapter/out/fixture_provider.rs` y el adaptador en memoria `InMemoryCityCatalog`, con las 8 ciudades semilla, en `backend/crates/ts-infrastructure/src/search/adapter/out/city_catalog.rs` (R8, R9). Hasta que T041 pase. Ambos adaptadores registran con `tracing` la petición (operador, ruta, fecha), el éxito (nº de ofertas, duración) y el fallo (código `OUT_*`) (Principio VIII); un test captura la salida y comprueba los tres eventos.
- [ ] T053 [P] [US1] Crear los fixtures `backend/fixtures/trains/{renfe,ouigo,iryo}/madrid-valencia-{cheap-direct,abono,tie-31}.json` con ida y vuelta de cada escenario de quickstart.md.
- [ ] T054 [US1] Implementar los controladores, DTO de request/response (`deny_unknown_fields`) y mappers de `/v1/trip-plans`, `/v1/cities` y `/v1/abono-settings` en `backend/crates/ts-infrastructure/src/{search,abono}/adapter/in/`. Registrar los handlers en el `Dispatcher` de `ts-server`. Hasta que T042 pase.
- [ ] T055 [P] [US1] Test y luego implementación de `TripPlanApi` y `AbonoSettingsApi` (`HttpClient` tipado con `schema.d.ts`) en `frontend/src/app/core/api/`.
- [ ] T056 [P] [US1] Test y luego implementación de la pantalla de ajustes del abono en `frontend/src/app/features/abono-settings/`:
  - precio en euros (se convierte a céntimos);
  - casillas de tipos cubiertos (al menos uno);
  - disponible sí/no;
  - errores `400` visibles (FR-012a).
- [ ] T057 [US1] Test y luego implementación del formulario de búsqueda en `frontend/src/app/features/search/search-form/`:
  - origen y destino desde `/v1/cities`;
  - fecha de ida y fecha de vuelta opcional;
  - check "solo un tramo" con selector ida/vuelta (FR-001a);
  - interruptor "usar abono", activado si el abono está disponible (FR-012b);
  - validaciones de FR-002;
  - restauración desde `sessionStorage`.
- [ ] T058 [US1] Test y luego implementación del componente de recomendación por tramo y total en `frontend/src/app/features/search/recommendation/`: operador, tipo, estaciones, horas, duración, forma de compra ("Comprar en Ouigo" / "Usar abono") y precio efectivo (FR-018). Incluye el indicador de carga mientras la petición está en curso (FR-004a).
- [ ] T059 [US1] E2E en `frontend/e2e/us1-recommendation.spec.ts` con los fixtures `cheap-direct`, `abono` y `tie-31`, el interruptor desactivado y el modo solo vuelta.

**Checkpoint**: MVP. Login, ajustes y búsqueda con recomendación correcta en todos los escenarios de US1.

---

## Phase 4: User Story 2 - Ver todas las opciones ordenadas por hora (Priority: P1)

**Goal**: listado completo de candidatos por tramo, ordenado por salida, con la recomendación destacada.

**Independent Test**: con varios trenes en franja, el listado sale ordenado por hora ascendente (en empate, por precio efectivo) y cada fila muestra precio directo, cobertura del abono y precio efectivo (FR-019, FR-020).

### Tests for User Story 2 ⚠️

- [ ] T060 [P] [US2] Tests unitarios de la ordenación y del precio efectivo por candidato de `LegPlanner` en `backend/crates/ts-domain/src/search/service/leg_planner.rs` (data-model.md `Candidate.effective_price`, `Candidate.abono_covered`, `Candidate.recommended`, `LegResult.candidates`): orden por salida y luego por precio; exactamente un `recommended`.
- [ ] T061 [P] [US2] Test de componente que comprueba que `GET /v1/trip-plans` devuelve `candidates` ordenados y `recommended` marcado, en `backend/crates/ts-infrastructure/tests/search_component.rs`.

### Implementation for User Story 2

- [ ] T062 [US2] Implementar la ordenación y el marcado de candidatos en `LegPlanner` (paso 5 de data-model.md) hasta que T060 y T061 pasen, en `backend/crates/ts-domain/src/search/service/leg_planner.rs`.
- [ ] T063 [US2] Test y luego implementación de la tabla o lista de candidatos por tramo en `frontend/src/app/features/search/candidate-list/`: orden de la API, fila recomendada destacada y columnas de FR-018 y FR-020; adaptable a móvil.
- [ ] T064 [US2] E2E en `frontend/e2e/us2-candidate-list.spec.ts`: orden, resaltado y columnas.

**Checkpoint**: US1 y US2 funcionan juntas e independientemente.

---

## Phase 5: User Story 3 - Aviso cuando no hay trenes en mi horario (Priority: P1)

**Goal**: si un tramo no tiene trenes en franja, mostrar hasta 3 cercanos marcados "fuera de horario" con aviso; si no hay ninguno, indicarlo.

**Independent Test**: con el fixture `madrid-valencia-out-of-window` aparecen como máximo 3 trenes de ida a partir de las 10:20 con aviso, y nunca aparecen trenes fuera de franja si hay alguno dentro (SC-003).

### Tests for User Story 3 ⚠️

- [ ] T065 [P] [US3] Tests unitarios del fallback de `LegPlanner` en `backend/crates/ts-domain/src/search/service/leg_planner.rs` (data-model.md `TimePreferences.max_out_of_window`, `LegResult.status`, `Candidate.in_window`). Cubren:
  - sin trenes en franja → los 3 más cercanos por distancia (empate: el más temprano), estado `OutOfWindow`;
  - vuelta con trenes a las 13:00 y a las 19:30;
  - hay trenes en franja → ninguno fuera de franja;
  - sin ofertas → `NoTrains`;
  - con `not_before` informado → se excluyen los trenes que salen antes.
- [ ] T066 [P] [US3] Test de `PlanTripHandler` que comprueba que se emiten los avisos `OutOfWindow(leg)` y `NoTrains(leg)` (data-model.md `TripPlan.warnings`), en `backend/crates/ts-application/src/search/query/plan_trip.rs`.

### Implementation for User Story 3

- [ ] T067 [US3] Implementar el paso 2 de `LegPlanner` (filtro por franja y fallback) y el descarte de trenes con `departure < not_before` (valor que calcula el handler; `LegPlanner` no usa el puerto `Clock`) hasta que T065 pase, en `backend/crates/ts-domain/src/search/service/leg_planner.rs` (data-model.md `TimePreferences.max_out_of_window`, `LegResult.status`).
- [ ] T068 [US3] Emitir los avisos de tramo en `PlanTripHandler` hasta que T066 pase, en `backend/crates/ts-application/src/search/query/plan_trip.rs`.
- [ ] T069 [P] [US3] Crear los fixtures `backend/fixtures/trains/*/madrid-valencia-out-of-window.json` y `.../madrid-valencia-no-trains.json`.
- [ ] T070 [US3] Test y luego implementación del banner de aviso por tramo ("Fuera de tu horario" / "No hay trenes") y la marca en cada candidato en `frontend/src/app/features/search/warnings/`.
- [ ] T071 [US3] E2E en `frontend/e2e/us3-out-of-window.spec.ts`.

**Checkpoint**: US1–US3 completas.

---

## Phase 6: User Story 4 - Resultados aunque falle un operador (Priority: P2)

**Goal**: fallo parcial con aviso, tiempo máximo de espera, límite por operador, caché de 10 minutos con antigüedad visible y reintento si fallan todos.

**Independent Test**: con `madrid-valencia-ouigo-down`, `madrid-valencia-renfe-down` y `all-down` se cumplen los escenarios US4-1, US4-2 y US4-3 (SC-004).

### Tests for User Story 4 ⚠️

- [ ] T072 [P] [US4] Tests de `TimeoutProvider` (15 s configurable → `ProviderError::Timeout`; se usa el tiempo pausado de tokio) en `backend/crates/ts-infrastructure/src/search/adapter/out/provider_decorators/timeout.rs`.
- [ ] T073 [P] [US4] Tests de `RateLimitedProvider` (1 petición cada 3 s por operador) en `backend/crates/ts-infrastructure/src/search/adapter/out/provider_decorators/rate_limit.rs`.
- [ ] T074 [P] [US4] Tests de `CachedProvider` en `backend/crates/ts-infrastructure/src/search/adapter/out/provider_decorators/cache.rs` (data-model.md `TripPlan.data_fetched_at`, `FetchedOffers.fetched_at`): acierto dentro de 10 minutos con `fetched_at` original; expira pasado ese tiempo; los errores no se cachean.
- [ ] T075 [P] [US4] Tests de `PlanTripHandler` en `backend/crates/ts-application/src/search/query/plan_trip.rs`:
  - un operador falla → resultados de los demás y `ProviderUnavailable(op)`;
  - Renfe falla → sin abono y `AbonoUnavailableRenfeDown`;
  - fallan todos → `AllProvidersFailed` con tramos vacíos;
  - `data_fetched_at` por operador.
- [ ] T076 [P] [US4] Test de `FixtureTrainProvider` que comprueba que un escenario marcado `"fail": "timeout" | "unavailable" | "unrecognized"` devuelve el `ProviderError` correspondiente, en `backend/crates/ts-infrastructure/tests/fixture_provider.rs`.

### Implementation for User Story 4

- [ ] T077 [P] [US4] Implementar `TimeoutProvider`, `RateLimitedProvider` y `CachedProvider` hasta que T072–T074 pasen, y componerlos en ese orden (exterior a interior: caché, límite, timeout, adaptador) en `backend/crates/ts-server/src/main.rs` (R7). Cada decorador registra con `tracing` sus eventos (acierto/fallo de caché, espera por límite, timeout con operador y duración) (Principio VIII); un test captura la salida y comprueba que se registra el timeout.
- [ ] T078 [US4] Implementar en `PlanTripHandler` la gestión de `ProviderOutcome`, los avisos y la antigüedad de los datos hasta que T075 pase, en `backend/crates/ts-application/src/search/query/plan_trip.rs`.
- [ ] T079 [P] [US4] Implementar la simulación de fallos en `backend/crates/ts-infrastructure/src/search/adapter/out/fixture_provider.rs` hasta que T076 pase, y crear los fixtures `backend/fixtures/trains/*/{madrid-valencia-ouigo-down,madrid-valencia-renfe-down,all-down}.json`.
- [ ] T080 [US4] Test y luego implementación, en `frontend/src/app/features/search/warnings/`, de:
  - el aviso "No se ha podido consultar Ouigo";
  - el aviso de recomendación no óptima si falla Renfe;
  - un estado de error total con botón "Reintentar";
  - "Datos de hace N min" por operador (FR-005).
- [ ] T081 [US4] E2E en `frontend/e2e/us4-provider-failure.spec.ts`.

**Checkpoint**: las 4 historias completas.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [ ] T082 [P] Test de componente de seguridad en `backend/crates/ts-infrastructure/tests/security_component.rs`. Comprueba:
  - las cabeceras de FR-026 en todas las respuestas, incluidos los estáticos;
  - que no hay CORS para otros orígenes;
  - que un `5xx` no filtra detalles;
  - que los logs no contienen contraseña, cookie ni token (SC-006, FR-027).
- [ ] T083 [P] Crear `docs/deploy.md`: build release, mkcert en la red local, servicio systemd o Windows, copia de seguridad del SQLite y rotación de `TS_SESSION_SECRET`.
- [ ] T084 [P] Actualizar `README.md` con la descripción, la estructura del monorepo, los comandos de desarrollo y el enlace a quickstart.md.
- [ ] T085 Revisión de seguridad completa de la feature por Kif (`squad:kif`): dependencias (`cargo audit`, `npm audit`), configuración de sesión y CSRF, límites y logs. Las incidencias se corrigen en la propia tarea y el informe se deja en `docs/security-review-001.md`.
- [ ] T086 Comprobar el rendimiento de SC-001 con los proveedores fixture y un retardo artificial: p95 por debajo de 20 s; una respuesta desde caché por debajo de 300 ms. Test en `backend/crates/ts-infrastructure/tests/performance_component.rs`.
- [ ] T087 Ejecutar la validación completa de `specs/001-round-trip-search/quickstart.md` (automática y manual) y registrar el resultado en el PR.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (1)**: sin dependencias.
- **Foundational (2)**: depende de Setup y bloquea todas las historias. T027 depende de T015–T026; T030 depende de T028 y T029.
- **US1 (3)**: depende de Foundational. Es el MVP.
- **US2 (4)**: depende de US1 (comparte `LegPlanner` y el componente de resultados).
- **US3 (5)**: depende de US1. Puede ir en paralelo con US2 salvo en `leg_planner.rs` (mismo fichero, se hace en serie).
- **US4 (6)**: depende de US1. Es independiente de US2 y US3 salvo en `plan_trip.rs` y `warnings/` (compartido con US3).
- **Polish (7)**: depende de las historias que se vayan a entregar.

### Within Each User Story

Primero el test (en rojo), luego la implementación (en verde) y luego el refactor. Orden: VOs y modelos, después servicio de dominio, handler, adaptadores, controlador, frontend y por último E2E.

### Parallel Opportunities

- Setup: T002–T009 en paralelo después de T001.
- Foundational: T010–T014 en paralelo; T016–T020 en paralelo; T028, T029 y T031 en paralelo.
- US1: tests T032–T036 y T038–T042 en paralelo; implementaciones T043–T047 en paralelo; T050–T053 en paralelo; T055 y T056 en paralelo.
- US4: T072–T076 en paralelo.
- Bender (backend) y Amy (frontend) trabajan en paralelo dentro de cada historia una vez fijado el contrato (T002).

---

## Parallel Example: User Story 1

```text
Bender: T032, T033, T034, T035, T036  (VOs: tests en rojo)
Bender: T043, T044, T045, T046, T047  (VOs: en verde)
Hermes: T042                          (contrato y componente)
Amy:    T055, T056                    (cliente API y ajustes)
```

---

## Implementation Strategy

### MVP First

1. Fase 1 y Fase 2. Validar login y HTTPS.
2. Fase 3 (US1). Validar con los fixtures de US1. Desplegar en el PC de casa.

### Incremental Delivery

US1, luego US2, luego US3, luego US4, y al final Polish. Cada historia se valida con su E2E y su sección de quickstart.md.

### Squad

Farnsworth crea una issue `[T###]` por tarea, con etiqueta `squad:<owner>` (issue #N = tarea T0NN). Se trabaja una rama y un PR por fase o historia (`feat/001-phase1-setup`, `feat/001-foundational`, `feat/001-us1`…), con un commit por tarea y `Closes #N` de todas sus tareas en el PR. Leela aprueba todo PR; Kif revisa T022–T027, T082 y T085.

---

## Notes

- `[P]` significa ficheros distintos sin dependencias pendientes.
- Nunca se escribe código de producción sin un test previo en rojo.
- Los tests nunca llaman a operadores reales.
- Commit por tarea o grupo lógico (Conventional Commits).
