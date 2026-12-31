# Quickstart: Búsqueda de ida y vuelta (001)

Guía para validar la feature de extremo a extremo. Las referencias de detalle están en [data-model.md](./data-model.md) y [contracts/openapi.yaml](./contracts/openapi.yaml).

## Prerrequisitos

- **Rust**: estable, instalado con `rustup`, más `cargo-llvm-cov` (`cargo install cargo-llvm-cov`).
- **Node**: LTS, más el Angular CLI (`npm i -g @angular/cli`).
- **Playwright**: `npx playwright install` en `frontend/`.
- **mkcert**: para el certificado de la red local (`mkcert -install`, luego `mkcert <ip-lan> localhost`).

## Configuración (variables de entorno, nunca en el repo)

| Variable | Ejemplo | Notas |
|---|---|---|
| `TS_OWNER_PASSWORD_HASH` | salida de `cargo run -p ts-server -- hash-password` | Obligatoria; sin ella el servidor no arranca. |
| `TS_SESSION_SECRET` | 64 bytes aleatorios en base64 | Obligatoria. |
| `TS_BIND_ADDR` | `192.168.1.50:8443` | IP de la red local. |
| `TS_ALLOW_PUBLIC_BIND` | `false` | Ponerla a `true` es obligatorio para poder escuchar en `0.0.0.0`. |
| `TS_TLS_CERT` / `TS_TLS_KEY` | rutas de mkcert | |
| `TS_DATABASE_URL` | `sqlite://data/train-searcher.db` | |
| `TS_PROVIDERS` | `fixture` | 001 solo usa `fixture`. |
| `TS_PROVIDER_TIMEOUT_SECS` | `15` | |
| `TS_CACHE_TTL_SECS` | `600` | |
| `TS_STATIC_DIR` | `../frontend/dist/train-searcher/browser` | Web compilada (`ng build`); relativa a `backend/`. |

En local se copia `.env.example` a `.env`; `.env` está en `.gitignore`.

## Validación automática

```powershell
# Backend
cd backend
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo llvm-cov --workspace --fail-under-lines 85

# Frontend
cd ../frontend
npm ci
npm run lint
npm test -- --coverage   # umbral 85 %
npm run e2e              # Playwright contra el backend en modo fixture
```

Resultado esperado: todo en verde y la cobertura en 85 % o más.

## Validación manual (modo fixture)

1. Arrancar con `cargo run -p ts-server` (sirve la API y la web compilada en `https://<TS_BIND_ADDR>`).
2. **Acceso**: abrir la web, que redirige a `/login`.
   - Con una contraseña errónea, el mensaje es genérico.
   - Al 6.º intento fallido en un minuto se recibe "demasiados intentos" (SC-006).
   - Con la contraseña correcta se entra.
3. **Ajustes**:
   - Abrir "Ajustes del abono"; se ven 31,00 € y AVE, Avlo, Alvia, Euromed, Intercity.
   - Cambiar a 29,00 €, guardar, reiniciar el servidor y comprobar que se mantiene (US1-8).
   - Volver a dejar 31,00 €.
4. **Escenarios de fixture** (`backend/fixtures/trains/`, uno por caso de la spec):

| Fixture | Búsqueda | Esperado |
|---|---|---|
| `madrid-valencia-cheap-direct` | Madrid → Valencia, ida y vuelta | Ida: Ouigo ≤ 31 €, compra directa. Vuelta: Iryo directo. Total correcto. |
| `madrid-valencia-abono` | Igual | Todos los precios > 31 €. Ida con abono en Renfe a la hora más temprana; vuelta con abono a la hora más cercana a 16–17. |
| `madrid-valencia-tie-31` | Igual | Directo a 31 € gana al abono (US1-3). |
| `madrid-valencia-out-of-window` | Igual | Ida a partir de las 10:20 con aviso "fuera de horario" y como máximo 3 trenes (US3). |
| `madrid-valencia-ouigo-down` | Igual | Resultados de Renfe e Iryo y aviso "Ouigo no incluido" (US4). |
| `madrid-valencia-renfe-down` | Igual | Sin abono y con aviso de recomendación posiblemente no óptima. |
| `all-down` | Igual | Mensaje de error y botón de reintentar. |

5. **Interruptor "usar abono"**: desactivarlo con el fixture `madrid-valencia-abono`. Solo deben aparecer compras directas (US1-7).
6. **Solo un tramo**: marcar "solo un tramo", elegir "vuelta" e indicar la fecha. Solo aparece Valencia → Madrid y el total es el precio de la vuelta.
7. **Validación del formulario**:
   - origen igual al destino;
   - fecha pasada;
   - vuelta anterior a la ida.
   En los tres casos debe salir un mensaje claro.
8. **Seguridad**:
   - Petición a la API sin cookie (`curl -k https://…/v1/trip-plans?...`): `401`.
   - `PUT /v1/abono-settings` sin `X-CSRF-Token`: `403`.
   - Las cabeceras de la respuesta incluyen CSP, HSTS, `nosniff` y `Referrer-Policy`.
   - Los logs no contienen la contraseña, la cookie ni el token.

## Despliegue en el PC de casa

Se compila con `cargo build --release` y `ng build` y se instala como servicio del sistema (systemd o servicio de Windows) con las variables anteriores. La guía detallada queda en `docs/deploy.md`, que es una tarea de implementación.
