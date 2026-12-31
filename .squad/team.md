# Squad Team

> train-searcher — Busca la ida y la vuelta más baratas en Renfe, Ouigo e Iryo con preferencias horarias y trayectos favoritos.

## Coordinator

| Name | Role | Notes |
|------|------|-------|
| Squad | Coordinator | Routes work, enforces handoffs and reviewer gates. Does not generate domain artifacts. |

## Members

| Name | Role | Charter | Status |
|------|------|---------|--------|
| Farnsworth | Lead / Architect | `.squad/agents/farnsworth/charter.md` | ✅ Active |
| Bender | Backend Developer (Rust) | `.squad/agents/bender/charter.md` | ✅ Active |
| Amy | Frontend Developer (Angular) | `.squad/agents/amy/charter.md` | ✅ Active |
| Hermes | Test Engineer | `.squad/agents/hermes/charter.md` | ✅ Active |
| Leela | Code Reviewer | `.squad/agents/leela/charter.md` | ✅ Active |
| Kif | Security Engineer | `.squad/agents/kif/charter.md` | ✅ Active |

## Built-in Support Agents

| Name | Role | Charter | Status |
|------|------|---------|--------|
| Scribe | Decision Merger | `.squad/agents/scribe/charter.md` | 📋 Silent |
| Ralph | Work Monitor | `.squad/agents/ralph/charter.md` | 🔄 Monitor |
| Rai | RAI Reviewer | `.squad/agents/Rai/charter.md` | 🛡️ RAI |
| Fact Checker | Devil's Advocate & Verification Agent | `.squad/agents/fact-checker/charter.md` | 🔍 Verifier |

## Spec Kit Source

Spec Kit es la fuente de verdad de requisitos y planificación. Squad ejecuta; no redefine requisitos.

- **Constitution (binding):** `.specify/memory/constitution.md`
- **Features:** `specs/NNN-feature-name/` → `spec.md`, `plan.md`, `research.md`, `data-model.md`, `contracts/`, `tasks.md`
- **Active feature:** `specs/001-round-trip-search/` (búsqueda: 001–005 especificadas; mejoras pendientes)

## Project Context

- **Owner:** ferchitas
- **Stack:** Backend Rust (axum, tokio, reqwest, sqlx + SQLite, tracing, thiserror) · Frontend Angular (standalone, signals, TS estricto) · Scraping híbrido por operador
- **Architecture:** Hexagonal estricta + DDD + CQRS · TDD · Cobertura ≥ 85 %
- **Work tracking:** GitHub Issues con labels `squad` / `squad:{member}`
- **Description:** Dada una fecha, origen y destino, consulta Renfe, Ouigo e Iryo y devuelve la ida (≤ 09:00, lo antes posible) y la vuelta (14:00–18:00) más baratas. Origen/destino favoritos persistidos en SQLite, preparado para usuarios/cuentas futuros.
- **Created:** 2026-12-31
