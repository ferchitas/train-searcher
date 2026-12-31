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
