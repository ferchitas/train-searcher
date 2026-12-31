# Data Model: Búsqueda de ida y vuelta (001)

Dominio en Rust puro (`ts-domain`). Todos los value objects (VO) son inmutables y se validan al construirse; un error de validación es `DomainError` con código `DOM_*`.

## Shared kernel (`ts-domain::shared`)

| VO / Enum | Campos | Reglas |
|---|---|---|
| `Money` | `cents: i64` | ≥ 0. Solo EUR. Suma y comparación sin `f64`. Se presenta con 2 decimales. |
| `ServiceDate` | `year, month, day` | Fecha de calendario válida (bisiestos incluidos). `Ord`. |
| `ClockTime` | `minutes: u16` | 0..=1439. Hora local de `Europe/Madrid`. `Ord`. |
| `Minutes` | `u32` | Duración. |
| `Timestamp` | `epoch_seconds: i64` | ≥ 0. Instante UTC. `Ord`. Se serializa como RFC 3339. |
| `Operator` | `Renfe \| Ouigo \| Iryo` | `from(&str)` → `DOM_SHARED_001` si es desconocido. |
| `TrainType` | `String` normalizado (mayúsculas, sin tildes) | No vacío. Ejemplos: `AVE`, `AVLO`, `ALVIA`, `EUROMED`, `INTERCITY`, `OUIGO`, `IRYO`. El dominio usa la forma normalizada; la UI muestra el nombre comercial (p. ej. "Avlo"). |
| `CityId` | `String` slug | No vacío, `[a-z0-9-]+`. |
| `OwnerId` | `i64` | > 0. Valor por defecto: `1`. |
| `BoxFuture<'a, T>` | alias | `Pin<Box<dyn Future<Output = T> + Send + 'a>>`. |

## Contexto `search`

### Value objects

| VO | Campos | Reglas |
|---|---|---|
| `Route` | `origin: CityId`, `destination: CityId` | `origin != destination` → si no, `DOM_SEARCH_001`. `reversed()` devuelve la ruta de vuelta. |
| `TripType` | `RoundTrip \| OutboundOnly \| ReturnOnly` | Por defecto `RoundTrip`. |
| `TripRequest` | `route`, `trip_type`, `outbound_date: Option<ServiceDate>`, `return_date: Option<ServiceDate>`, `use_abono: bool` | Ver la tabla "Validación de `TripRequest`". |
| `DepartureWindow` | `from: Option<ClockTime>`, `to: ClockTime` | Límites inclusivos. `contains(t)`. `distance_to(t)` en minutos (0 si está dentro). |
| `PreferredBand` | `from: ClockTime`, `to: ClockTime` | Banda de vuelta preferida. `distance_to(t)`. |
| `TimePreferences` | `outbound: DepartureWindow`, `return_window: DepartureWindow`, `return_band: PreferredBand`, `max_out_of_window: u8` | Valores por defecto: ida `≤ 09:00`; vuelta `14:00–18:00`; banda `16:00–17:00`; `3`. |
| `LegKind` | `Outbound \| Return` | Define la ventana y el criterio de "mejor hora". |

**Validación de `TripRequest`:**

| Tipo de viaje | Regla | Error |
|---|---|---|
| `RoundTrip` | Requiere `outbound_date`. `return_date` es opcional; si falta, es igual a `outbound_date`. `return_date` no puede ser anterior a `outbound_date`. | `return_date < outbound_date` → `DOM_SEARCH_003` |
| `OutboundOnly` | Requiere solo `outbound_date`. | — |
| `ReturnOnly` | Requiere solo `return_date`. | — |
| Cualquiera | Ninguna fecha puede ser anterior a hoy. "Hoy" llega desde el puerto `Clock`. | `DOM_SEARCH_002` |
| Cualquiera | Si falta una fecha obligatoria. | `DOM_SEARCH_004` |

### Entidades y modelos

**`TrainOffer`** (lo que devuelve un proveedor, ya normalizado):

| Campo | Tipo | Regla |
|---|---|---|
| `operator` | `Operator` | |
| `train_type` | `TrainType` | |
| `train_number` | `String` | No vacío. |
| `origin_station` | `String` | |
| `destination_station` | `String` | |
| `date` | `ServiceDate` | |
| `departure` | `ClockTime` | |
| `arrival` | `ClockTime` | |
| `arrival_day_offset` | `u8` | 0 o 1. |
| `duration` | `Minutes` | > 0. |
| `direct_price` | `Money` | Las ofertas sin precio o agotadas no se construyen (edge cases). |

Identidad: `(operator, train_number, date, departure)`. Sirve para deduplicar ofertas.

**`Candidate`** (una oferta dentro de un tramo):

| Campo | Tipo |
|---|---|
| `offer` | `TrainOffer` |
| `in_window` | `bool` |
| `abono_covered` | `bool` |
| `effective_price` | `Money` |
| `purchase` | `PurchaseMethod` |
| `recommended` | `bool` |

`PurchaseMethod` es `Direct(Operator)` o `Abono`.

**`LegResult`**:

| Campo | Tipo |
|---|---|
| `kind` | `LegKind` |
| `date` | `ServiceDate` |
| `route` | `Route` |
| `status` | `InWindow \| OutOfWindow \| NoTrains` |
| `candidates` | `Vec<Candidate>` |
| `recommendation` | `Option<Candidate>` |

`candidates` se ordena por salida ascendente y, en empate, por `effective_price` ascendente (FR-019).

**`TripPlan`** (agregado de lectura que devuelve `PlanTripQuery`):

| Campo | Tipo | Notas |
|---|---|---|
| `outbound` | `Option<LegResult>` | |
| `return_leg` | `Option<LegResult>` | |
| `total` | `Option<Money>` | Suma de los `effective_price` recomendados de los tramos pedidos. |
| `warnings` | `Vec<Warning>` | |
| `data_fetched_at` | `Vec<(Operator, Timestamp)>` | Antigüedad de los datos por operador (`Timestamp` del shared kernel). |

`Warning` puede ser:
- `OutOfWindow(LegKind)`;
- `NoTrains(LegKind)`;
- `ProviderUnavailable(Operator)`;
- `AbonoUnavailableRenfeDown`;
- `AllProvidersFailed`.

### Servicio de dominio `LegPlanner` (reglas puras)

Entrada:
- las ofertas del tramo;
- `LegKind`;
- `TimePreferences`;
- `AbonoPolicy` (VO derivado de `AbonoSettings` y `use_abono`);
- `not_before: Option<ClockTime>`, que se usa para FR-017 y para la hora actual si la fecha es hoy. `LegPlanner` no consulta ningún puerto: el handler calcula `not_before` (ver "Orquestación").

Pasos:
1. Descartar las ofertas con `departure < not_before`.
2. Filtrar las que están en ventana. Si no queda ninguna, tomar las `max_out_of_window` más cercanas por `window.distance_to(departure)`; en empate, la más temprana. Marcar el resultado como `OutOfWindow`. Si no hay ninguna oferta, `NoTrains`.
3. Por cada candidato: `abono_covered = policy.is_active() && offer.operator == Renfe && policy.covers(train_type)`.
4. Recomendación (FR-013 y FR-014). `min_direct` es el menor `direct_price` entre los candidatos.
   - Si la política está activa, `min_direct > policy.price` y hay al menos un candidato cubierto: entre los cubiertos, se elige el de mejor hora, con `purchase = Abono` y `effective_price = policy.price`.
   - En otro caso: entre los candidatos con `direct_price == min_direct`, se elige el de mejor hora, con `purchase = Direct(operator)` y `effective_price = direct_price`.
   - "Mejor hora" (FR-015) es `best_time_key`:
     - en la ida, `departure`;
     - en la vuelta, `(band.distance_to(departure), departure)`.
5. El `effective_price` que se muestra en cada candidato (FR-020) se calcula con la misma regla aplicada a ese candidato:
   - si `direct_price <= abono` o no está cubierto, es `direct_price`;
   - en otro caso, es `abono`.

### Orquestación (`ts-application::search`)

`PlanTripHandler` (query `PlanTripQuery { owner, request }`):
1. Validar `TripRequest`.
2. Cargar `AbonoSettings`.
3. Consultar los proveedores en paralelo, por cada tramo pedido. La vuelta usa `route.reversed()`.
4. Juntar las ofertas y deduplicar.
5. Planificar la ida con `not_before = Clock::now_time()` si `outbound_date == Clock::today()`; si no, `None`.
6. Calcular `not_before` de la vuelta como el máximo de:
   - `Clock::now_time()` si `return_date == Clock::today()`;
   - la llegada de la ida recomendada, si es `RoundTrip` en el mismo día (FR-017).
   Si la ida recomendada llega al día siguiente (`arrival_day_offset = 1`) y la vuelta es el mismo día, no hay vuelta posible: el tramo queda en `NoTrains`.
7. Planificar la vuelta.
8. Añadir los avisos y calcular el total.

### Puertos de salida (`ts-domain::search::port::out`)

| Puerto | Firma (resumen) |
|---|---|
| `TrainProvider` | `operator() -> Operator`; `find_trains(&Route, ServiceDate) -> BoxFuture<Result<FetchedOffers, ProviderError>>` |
| `CityCatalog` | `list() -> BoxFuture<Result<Vec<City>, CatalogError>>`; `exists(&CityId) -> BoxFuture<Result<bool, CatalogError>>` |
| `Clock` | `today() -> ServiceDate`; `now_time() -> ClockTime`; `now() -> Timestamp` |

- `FetchedOffers` (campos `FetchedOffers.offers: Vec<TrainOffer>` y `FetchedOffers.fetched_at: Timestamp`) es el resultado de una consulta a un proveedor.
- `ProviderError` puede ser `Timeout`, `Unavailable`, `UnrecognizedFormat` o `RateLimited`.
- Si el operador no cubre la ruta o la fecha, el proveedor devuelve `Ok` con una lista vacía; no es un error.

`City` tiene `id: CityId` y `name: String`.

## Contexto `abono`

`AbonoSettings` (raíz de agregado, una por propietario):

| Campo | Tipo | Regla |
|---|---|---|
| `owner_id` | `OwnerId` | Identidad. |
| `price_per_leg` | `Money` | > 0. Si no, `DOM_ABONO_001`. |
| `covered_types` | `BTreeSet<TrainType>` | No vacío. Si no, `DOM_ABONO_002`. |
| `available` | `bool` | |

Valores por defecto: `31,00 €`; `{AVE, AVLO, ALVIA, EUROMED, INTERCITY}`; `available = true`.

`AbonoPolicy::from(settings, use_abono)` está activa si `available && use_abono`.

Puertos:
- `LoadAbonoSettings::load(OwnerId)`: si no hay fila guardada, devuelve los valores por defecto.
- `SaveAbonoSettings::save(&AbonoSettings)`.

Casos de uso:
- `GetAbonoSettingsQuery`;
- `UpdateAbonoSettingsCommand { owner, price_per_leg, covered_types, available }`.

## Contexto `access` (infraestructura)

No tiene modelo de dominio de negocio.

- La sesión guarda `owner_id` y `csrf_token`.
- El limitador de intentos vive en memoria.

## Esquema SQLite (`backend/migrations/`)

```text
owners(
  id INTEGER PRIMARY KEY,
  created_at TEXT NOT NULL
)
-- seed: id = 1

abono_settings(
  owner_id INTEGER PRIMARY KEY REFERENCES owners(id),
  price_cents INTEGER NOT NULL CHECK (price_cents > 0),
  covered_types TEXT NOT NULL,   -- JSON array, no vacío
  available INTEGER NOT NULL CHECK (available IN (0, 1)),
  updated_at TEXT NOT NULL
)

tower_sessions   -- migración 0002 (esquema de tower-sessions-sqlx-store)
```

## Mapa de errores

| Código | Capa | HTTP |
|---|---|---|
| `DOM_SHARED_001` | Operador desconocido | 400 |
| `DOM_SHARED_002`–`DOM_SHARED_008` | VO del shared kernel inválido (dinero, fecha, hora, instante, tipo de tren, ciudad, propietario) | 400 |
| `DOM_SEARCH_001` | Origen igual a destino | 400 |
| `DOM_SEARCH_002` | Fecha pasada | 400 |
| `DOM_SEARCH_003` | Vuelta anterior a la ida | 400 |
| `DOM_SEARCH_004` | Falta una fecha obligatoria | 400 |
| `DOM_ABONO_001` / `DOM_ABONO_002` | Configuración de abono inválida | 400 |
| `IN_SEARCH_001` | Parámetro mal formado (fecha, tipo, ciudad desconocida) | 400 |
| `IN_ACCESS_001` | Credenciales inválidas (mensaje genérico) | 401 |
| `IN_ACCESS_002` | Sin sesión | 401 |
| `IN_ACCESS_003` | CSRF inválido | 403 |
| `IN_ACCESS_004` | Demasiadas peticiones | 429 |
| `IN_ACCESS_005` | Cuerpo de login mal formado | 400 |
| `OUT_PERSIST_001` | Error de persistencia | 500 (mensaje genérico) |
| `OUT_INTERNAL_001` | Fallo interno inesperado (p. ej. handler sin registrar) | 500 (mensaje genérico) |
