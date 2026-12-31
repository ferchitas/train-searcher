# Feature Specification: Integración con Ouigo

**Feature Branch**: `004-ouigo-provider`

**Created**: 2026-12-31

**Status**: Draft

**Input**: User description: "La búsqueda tiene que incluir los trenes de Ouigo con su precio de venta en su web."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ver los trenes de Ouigo en la búsqueda (Priority: P1)

Como viajero, al buscar quiero que aparezcan los trenes directos de Ouigo del trayecto y fecha, con su horario y el precio más bajo a la venta en su web.

**Why this priority**: Ouigo suele ofrecer los precios más bajos y a menudo es la única opción a primera hora o a media mañana (p. ej. 10:20).

**Independent Test**: Con respuestas reales de Ouigo grabadas para un trayecto y fecha, se verifica que los trenes, horarios y precios obtenidos coinciden con los que muestra la web de Ouigo.

**Acceptance Scenarios**:

1. **Given** un trayecto y fecha con trenes de Ouigo, **When** busco, **Then** obtengo cada tren directo con estaciones, hora de salida y llegada, duración y precio más bajo disponible para 1 adulto.
2. **Given** un tren agotado, **When** busco, **Then** no se incluye.
3. **Given** un tren con varias tarifas, **When** busco, **Then** se toma la más barata disponible para 1 adulto, sin extras.
4. **Given** cualquier tren de Ouigo, **When** busco, **Then** aparece como no cubierto por el abono de Renfe.

---

### User Story 2 - Fallo de Ouigo controlado (Priority: P2)

Como viajero, si la web de Ouigo no responde, bloquea la consulta o cambia de formato, quiero que la búsqueda continúe con los demás operadores y se me avise.

**Why this priority**: La web de Ouigo no es una interfaz pública y puede cambiar sin aviso.

**Independent Test**: Simulando timeouts, bloqueos y respuestas con formato desconocido, se verifica que se notifica el fallo de Ouigo sin datos inventados.

**Acceptance Scenarios**:

1. **Given** que Ouigo no responde a tiempo, **When** busco, **Then** Ouigo figura como no incluido y se avisa.
2. **Given** una respuesta con formato no reconocido, **When** busco, **Then** se trata como fallo y no se muestran trenes de Ouigo.
3. **Given** que Ouigo no sirve el trayecto o la fecha está fuera de su periodo de venta, **When** busco, **Then** no aporta trenes y no se considera fallo.

---

### Edge Cases

- Tarifas promocionales de precio muy bajo con plazas limitadas: se incluyen mientras estén a la venta.
- Precios con extras opcionales (equipaje, asiento, flexibilidad): se ignoran; se toma la tarifa base más barata.
- Consultas repetidas: se respeta un límite de frecuencia para no sobrecargar la web de Ouigo.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: El sistema MUST obtener de Ouigo los trenes directos para un origen, destino y fecha, usando las estaciones del catálogo (feature 002).
- **FR-002**: Para cada tren MUST obtener estaciones, hora de salida y llegada, duración, disponibilidad y precio más bajo a la venta para 1 adulto sin extras.
- **FR-003**: Los trenes de Ouigo MUST marcarse como no cubiertos por el abono de Renfe.
- **FR-004**: El sistema MUST excluir trenes agotados.
- **FR-005**: Un timeout, bloqueo o formato no reconocido MUST tratarse como fallo de Ouigo, sin devolver datos parciales inventados.
- **FR-006**: Trayecto no servido o fecha fuera del periodo de venta MUST devolver cero trenes sin considerarse fallo.
- **FR-007**: El sistema MUST respetar un límite de frecuencia de consultas a Ouigo y uso personal.
- **FR-008**: El comportamiento MUST poder verificarse con respuestas reales de Ouigo grabadas, sin consultar la web real en las pruebas automáticas.

### Key Entities

- **Tren de Ouigo**: estaciones, horas, duración, precio, disponibilidad.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: En el 100 % de los casos de prueba grabados, trenes, horarios y precios coinciden con la web de Ouigo.
- **SC-002**: Ante un fallo de Ouigo, la búsqueda completa responde igualmente en menos de 20 segundos en el 95 % de los casos.

## Assumptions

- Se usa la web pública de Ouigo sin iniciar sesión.
- La técnica de obtención (consulta directa o navegador) se decide en el plan; si Ouigo exige navegador, se aísla según la constitución.
- Uso personal y de baja frecuencia.
