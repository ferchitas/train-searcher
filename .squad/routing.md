# Work Routing

How to decide who handles what.

## Routing Table

| Work Type | Route To | Examples |
|-----------|----------|----------|
| Specification & planning | Farnsworth | spec, specify, plan, tasks, clarify, analyze, speckit, requisito, requirement, architecture, arquitectura, design, diseño, adr, openapi, contrato, contract, bounded context, puerto, port |
| Backend (Rust) | Bender | rust, cargo, axum, tokio, backend, api, endpoint, dominio, domain, handler, command, query, sqlx, sqlite, migration, migración, favorito, favorite |
| Train provider adapters | Bender | renfe, ouigo, iryo, scraping, scraper, provider, operador, adaptador, adapter, headless, chromium, reqwest |
| Frontend (Angular) | Amy | angular, frontend, ui, ux, component, componente, formulario, form, pantalla, page, css, signal |
| Testing & coverage | Hermes | test, tests, tdd, coverage, cobertura, llvm-cov, wiremock, fixture, e2e, playwright, flaky, jest, karma |
| Code review | Leela | review, revisión, pr review, code review, approve, refactor |
| Security | Kif | security, seguridad, vulnerability, vulnerabilidad, cve, audit, secret, secreto, token, cookie, cors, auth, login, usuario, cuenta, rate limit, dependabot |

## Spec Kit → Squad Flow

1. **Farnsworth** conduce Spec Kit para la feature: `/speckit-specify` → `/speckit-clarify` → `/speckit-plan` → `/speckit-tasks` → `/speckit-analyze`. El usuario aprueba spec y plan.
2. **Farnsworth** crea una GitHub Issue por tarea (o grupo coherente de tareas `[P]`) de `tasks.md`:
   - Título: `[T###] {descripción}` · Cuerpo: enlace a `specs/NNN-*/tasks.md`, criterios de aceptación de `spec.md`, dependencias (`Depends on #N`).
   - Labels: `squad` + `squad:{member}` según la tabla anterior.
3. Se trabaja **una rama y un PR por fase o historia** de `tasks.md` (`feat/NNN-{fase}`, p. ej. `feat/001-phase1-setup`, `feat/001-us1`), con **un commit por tarea** (`... (T###)`). Al completar cada tarea se marca `[X]` en `tasks.md`; el PR incluye `Closes #N` de todas sus tareas.
4. **Hermes** escribe/valida tests en paralelo desde los criterios de aceptación.
5. **Leela** revisa todo PR; **Kif** revisa además los que tocan adaptadores, persistencia, configuración, auth o dependencias.
6. Al cerrar la feature, **Farnsworth** ejecuta `/speckit-converge` para detectar trabajo restante.

## Issue Routing

| Label | Action | Who |
|-------|--------|-----|
| `squad` | Triage: analyze issue, assign `squad:{member}` label | Farnsworth |
| `squad:{name}` | Pick up issue and complete the work | Named member |

### How Issue Assignment Works

1. When a GitHub issue gets the `squad` label, the **Lead** (Farnsworth) triages it — analyzing content, assigning the right `squad:{member}` label, and commenting with triage notes.
2. When a `squad:{member}` label is applied, that member picks up the issue in their next session.
3. Members can reassign by removing their label and adding another member's label.
4. The `squad` label is the "inbox" — untriaged issues waiting for Lead review.
5. Issues not traced to a Spec Kit task go back to Farnsworth to be incorporated into `spec.md`/`tasks.md` first.

## Rules

1. **Spec Kit first** — no implementation without an approved `spec.md`, `plan.md` and a task in `tasks.md`.
2. **Eager by default** — spawn all agents who could usefully start work, including anticipatory downstream work.
3. **Scribe always runs** after substantial work, always as `mode: "background"`. Never blocks.
4. **Quick facts → coordinator answers directly.** Don't spawn an agent for "what port does the server run on?"
5. **When two agents could handle it**, pick the one whose domain is the primary concern.
6. **"Team, ..." → fan-out.** Spawn all relevant agents in parallel as `mode: "background"`.
7. **Anticipate downstream work.** If a feature is being built, spawn Hermes to write test cases from requirements simultaneously.
8. **Reviewer gate** — nothing merges without Leela's approval; Kif's approval too for security-sensitive changes.
9. **Issue-labeled work** — when a `squad:{member}` label is applied to an issue, route to that member. Farnsworth handles all `squad` (base label) triage.
