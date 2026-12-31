# Project Context

- **Project:** train-searcher
- **Owner:** ferchitas
- **Description:** Web personal que consulta Renfe, Ouigo e Iryo para una fecha, origen y destino y devuelve la ida y la vuelta más baratas (ida como muy tarde 09:00, lo antes posible; vuelta entre 14:00 y 18:00). Origen/destino favoritos persistidos.
- **Stack:** Backend Rust (axum, tokio, reqwest, sqlx + SQLite, tracing, thiserror). Frontend Angular (standalone, signals, TS estricto). Scraping híbrido por operador (HTTP primero, navegador headless si es imprescindible).
- **Architecture:** Hexagonal estricta + DDD + CQRS. TDD obligatorio. Cobertura mínima 85 % líneas/ramas.
- **Source of truth:** `.specify/memory/constitution.md` (vinculante) y `specs/NNN-*/{spec,plan,tasks}.md` (Spec Kit).
- **Created:** 2026-12-31

## Core Context

Agent Amy (Frontend Developer (Angular)) initialized and ready for work.

## Recent Updates

📌 Team initialized on 2026-12-31

## Learnings

Initial setup complete.
