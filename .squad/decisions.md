# Squad Decisions

## Active Decisions

### 2026-12-31: Spec Kit es la fuente de verdad; Squad ejecuta
**By:** ferchitas
**What:** Requisitos, plan y tareas viven en Spec Kit (`.specify/memory/constitution.md`, `specs/NNN-*/`). Squad no redefine requisitos: implementa tareas `T###` de `tasks.md`. Cualquier cambio de alcance vuelve a Spec Kit antes de implementarse.
**Why:** Una única fuente de verdad trazable (requisito → tarea → issue → PR).

### 2026-12-31: La constitución es vinculante
**By:** ferchitas
**What:** Hexagonal estricta + DDD + CQRS, TDD obligatorio, cobertura ≥ 85 %, backend Rust, frontend Angular, SQLite, scraping híbrido por operador tras el puerto `TrainProvider`. Toda revisión cita la regla de la constitución.
**Why:** Decisiones de arquitectura acordadas en la fase de configuración.

### 2026-12-31: Seguimiento en GitHub Issues
**By:** ferchitas
**What:** Cada tarea de `tasks.md` se convierte en una issue con labels `squad` y `squad:{member}`. Ramas `feat/NNN-T###-slug`, Conventional Commits, PR con `Closes #N`. @copilot no forma parte del equipo.
**Why:** Trazabilidad y visibilidad del trabajo.

### 2026-12-31: Monorepo
**By:** ferchitas
**What:** Un único repositorio con `backend/` (Rust), `frontend/` (Angular), `contracts/` (OpenAPI) y `specs/`. CI con filtros por ruta.
**Why:** Specs verticales, contrato compartido, PRs atómicos back+front, un solo desarrollador.

### 2026-12-31: Casting Futurama
**By:** ferchitas
**What:** Farnsworth (Lead/Architect), Bender (Backend Rust), Amy (Frontend Angular), Hermes (Tester), Leela (Reviewer), Kif (Security).
**Why:** Preferencia del usuario: nombres de Futurama con rol descriptivo.

## Governance

- All meaningful changes require team consensus
- Document architectural decisions here
- Keep history focused on work, decisions focused on direction

## 2026-12-31 — Plan 001 y constitución v1.2.0

- Plan de `specs/001-round-trip-search` aprobado para tareas: 4 crates (`ts-domain`, `ts-application`, `ts-infrastructure`, `ts-server`), un único binario que sirve la API y la web por HTTPS en la red local, proveedores fixture en 001 (los reales en 003–005), y sesión + CSRF + límites + cabeceras de seguridad.
- Constitución v1.2.0 (MINOR):
  - Principio V: selección por precio efectivo, con el abono como última opción y desempate por la mejor hora de cada tramo; la vuelta prefiere la banda 16:00–17:00.
  - Principio IV: los tests unitarios del frontend usan el runner por defecto del Angular CLI (Vitest).

## 2026-12-31 — Analyze 001, issues y flujo de PR

- /speckit-analyze de 001 resuelto: logging por adaptador (T051, T052, T077), citas de campos, VO `Timestamp`, `not_before` calculado en el handler y contrato más estricto. Constitución v1.2.1 (PATCH, redacción de favoritos).
- Issues #1–#87 creadas (issue #N = tarea T0NN), milestone "001 Round-trip search".
- Flujo: una rama y un PR por fase o historia, un commit por tarea, `Closes #N` en el PR.
- Entorno local Windows sin admin: Rust con toolchain GNU (rustup en el perfil de usuario) y MinGW (WinLibs) como compilador de C. La CI usa Linux.
