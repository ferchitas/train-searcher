# Implementation Plan: Búsqueda de ida y vuelta

**Branch**: `001-round-trip-search` | **Date**: 2026-12-31 | **Spec**: [spec.md](./spec.md)

## Summary

Es la primera feature vertical del monorepo. Incluye:
- un backend Rust hexagonal (`axum`) que consulta en paralelo los proveedores de trenes, con timeout, caché y límite por operador, y calcula en el dominio la recomendación de cada tramo: precio efectivo con el abono como última opción, desempate por "mejor hora" y franjas con fallback fuera de horario;
- una web Angular con acceso por contraseña única, ajustes del abono persistidos en SQLite, formulario de búsqueda (ida y vuelta o un solo tramo, interruptor de abono) y resultados por tramo ordenados por hora, con la recomendación destacada.

En 001 los proveedores son *fixtures*; los adaptadores reales llegan en 003–005. Las decisiones técnicas están en [research.md](./research.md).

## Technical Context

| Aspecto | Valor |
|---|---|
| **Language/Version** | Rust estable (edición 2024); TypeScript estricto con Angular estable actual (se fija en el scaffold). |
| **Primary Dependencies** | **Backend:** `axum` 0.8, `tokio`, `axum-server` + `rustls`, `tower-http`, `tower_governor`, `tower-sessions` + store `sqlx`, `sqlx` 0.9 (SQLite), `argon2`, `serde`, `jiff`, `tracing`, `thiserror`, `futures` (solo en application). **Frontend:** Angular (standalone, signals), `openapi-typescript`. |
| **Storage** | SQLite (`sqlx migrate`): `owners`, `abono_settings` y sesiones. |
| **Testing** | **Backend:** `cargo test`, `wiremock` (reservado para 003–005), `jsonschema` (contrato), `cargo llvm-cov`. **Frontend:** runner del Angular CLI (Vitest) y Playwright. |
| **Target Platform** | PC doméstico siempre encendido (Linux o Windows) que sirve HTTPS en la red local; navegadores modernos de escritorio y móvil. |
| **Project Type** | Aplicación web: monorepo con `backend/`, `frontend/` y `contracts/`. |
| **Performance Goals** | p95 < 20 s por búsqueda con los 3 operadores (SC-001); timeout de 15 s por operador. Respuesta servida desde caché en < 300 ms. |
| **Constraints** | Dinero en céntimos; horas de `Europe/Madrid`; sin llamadas reales en los tests; cobertura del 85 % o más; sin secretos en el repo; escucha solo en la red local por defecto. |
| **Scale/Scope** | 1 usuario y una decena de búsquedas al día. Pantallas: login, búsqueda y resultados, ajustes del abono. |

## Constitution Check

*GATE: debe pasar antes de la Fase 0 y se vuelve a revisar tras la Fase 1.*

| Principio | Cumplimiento | Estado |
|---|---|---|
| I. Hexagonal estricta | Un crate por capa (R1). El dominio usa solo `std` (R2). Hay un puerto por operación. Los controladores despachan con el `Dispatcher` (R10). | ✅ |
| II. Proveedores aislados | El puerto `TrainProvider` sirve a los 3 operadores. Timeout, límite y caché son decoradores en infraestructura (R7). El fallo parcial se refleja como aviso. Nunca se inventan datos. | ✅ |
| III. Test-First | Las tareas siguen el ciclo Red→Green→Refactor (en `/speckit-tasks`). | ✅ |
| IV. Cobertura y niveles | `cargo llvm-cov` al 85 %. Hay tests unitarios, de componente (`tower::ServiceExt`), de contrato (`jsonschema`), de integración (SQLite temporal) y E2E con Playwright. | ✅ |
| V. Reglas configurables | `TimePreferences` y `AbonoSettings` son value objects con valores por defecto. La selección por precio efectivo con desempate por mejor hora requiere la **enmienda v1.2.0** (R16), aplicada en este plan. | ✅ tras la enmienda |
| VI. Persistencia | SQLite con `owner_id` y migraciones versionadas (R11). Los favoritos quedan para una feature posterior. | ✅ |
| VII. Asincronía | Proveedores en paralelo con timeout individual. Los puertos devuelven `BoxFuture`. | ✅ |
| VIII. Errores y seguridad | Errores tipados `DOM_`/`IN_`/`OUT_` mapeados a HTTP en un único punto. Logs con `tracing` sin secretos. Secretos solo por variables de entorno. CORS cerrado al mismo origen (R3–R6). | ✅ |
| IX. Simplicidad | Un solo binario que sirve web y API. Sin proxy ni Docker obligatorios. `Dispatcher` propio y mínimo. | ✅ |

**Resultado: PASA** (con la enmienda v1.2.0 aplicada). Revisión tras la Fase 1: el diseño ([data-model.md](./data-model.md) y [contracts/](./contracts/openapi.yaml)) no introduce violaciones.

## Project Structure

### Documentation (this feature)

```text
specs/001-round-trip-search/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/openapi.yaml   # se promueve a /contracts/openapi.yaml en la primera tarea
└── tasks.md                 # /speckit-tasks
```

### Source Code (repository root)

```text
contracts/
└── openapi.yaml                       # fuente única del contrato /v1

backend/
├── Cargo.toml                         # workspace
├── migrations/                        # sqlx migrate
├── fixtures/trains/{renfe,ouigo,iryo}/ # escenarios del quickstart
└── crates/
    ├── ts-domain/src/
    │   ├── shared/                    # Money, ServiceDate, ClockTime, Operator, TrainType, CityId, OwnerId, BoxFuture, DomainError
    │   ├── search/
    │   │   ├── model/                 # TrainOffer, Candidate, LegResult, TripPlan, Warning
    │   │   ├── valueobject/           # Route, TripType, TripRequest, DepartureWindow, PreferredBand, TimePreferences, LegKind
    │   │   ├── service/               # LegPlanner
    │   │   └── port/out/              # TrainProvider, CityCatalog, Clock
    │   └── abono/
    │       ├── model/                 # AbonoSettings, AbonoPolicy
    │       └── port/out/              # LoadAbonoSettings, SaveAbonoSettings
    ├── ts-application/src/
    │   ├── shared/dispatcher.rs       # Dispatcher, QueryHandler, CommandHandler
    │   ├── search/query/              # PlanTripQuery + handler, ListCitiesQuery + handler
    │   └── abono/{query,command}/     # GetAbonoSettings / UpdateAbonoSettings + handlers
    ├── ts-infrastructure/src/
    │   ├── shared/{config,error_mapping,security_headers,tracing}/
    │   ├── access/                    # login/logout, sesión, CSRF, rate limit de login, hash-password
    │   ├── search/adapter/
    │   │   ├── in/{controller,request,response,mapper}/
    │   │   └── out/{fixture_provider,provider_decorators,city_catalog,clock}/
    │   └── abono/adapter/{in,out/sqlite}/
    └── ts-server/src/main.rs          # composition root, CLI (serve | hash-password), TLS, ServeDir

frontend/
└── src/app/
    ├── core/                          # api (tipos generados), interceptores (CSRF, 401), guard de sesión
    ├── features/login/
    ├── features/search/               # formulario, resultados por tramo, avisos
    ├── features/abono-settings/
    └── shared/                        # formato de dinero y hora
frontend/e2e/                          # Playwright

.github/workflows/
├── backend.yml                        # paths: backend/**, contracts/**
└── frontend.yml                       # paths: frontend/**, contracts/**
```

**Structure Decision**: monorepo web según la constitución (v1.1.0+). La regla de dependencia la garantiza el compilador gracias a los crates por capa. Dentro de cada crate se organiza por bounded context (`search`, `abono`, `access`) y `shared`.

## Complexity Tracking

| Elemento | Por qué se necesita | Alternativa más simple descartada |
|---|---|---|
| 4 crates en lugar de 1 | La regla de dependencia (Principio I) queda verificada por el compilador. | Un único crate: la regla solo se protegería en revisión. |
| Decoradores de proveedor (timeout, límite, caché) | FR-004a y FR-005, y aislar la lógica común de 003–005. | Repetir la lógica en cada adaptador. |
| Sesión + CSRF + límites + TLS | Aclaración 3 / FR-023–028 (seguridad completa en la red local). | Basic Auth sin TLS: inseguro y sin logout. |
