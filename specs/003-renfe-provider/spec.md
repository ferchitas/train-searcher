# Feature Specification: Integración con Renfe

**Feature Branch**: `003-renfe-provider`

**Created**: 2026-12-31

**Status**: Draft

**Input**: User description: "La búsqueda tiene que incluir los trenes de Renfe con su precio de venta en la web y saber cuáles están cubiertos por mi abono (AVE, Avlo, Alvia, Euromed, Intercity)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ver los trenes de Renfe en la búsqueda (Priority: P1)

Como viajero, al buscar quiero que aparezcan los trenes directos de Renfe del trayecto y fecha, con su horario, tipo de tren y el precio más bajo a la venta en su web.

**Why this priority**: Renfe es el operador con más frecuencias y el único sobre el que aplica el abono.

**Independent Test**: Con respuestas reales de Renfe grabadas para un trayecto y fecha, se verifica que los trenes, horarios, tipos y precios obtenidos coinciden con los que muestra la web de Renfe.

**Acceptance Scenarios**:

1. **Given** un trayecto y fecha con trenes de Renfe, **When** busco, **Then** obtengo cada tren directo con estaciones, hora de salida y llegada, duración, tipo de tren y precio más bajo disponible.
2. **Given** un tren agotado, **When** busco, **Then** no se incluye.
3. **Given** un tren con varias tarifas, **When** busco, **Then** se toma la más barata disponible para 1 adulto.

---

### User Story 2 - Saber qué trenes cubre el abono (Priority: P1)

Como viajero con abono, quiero que cada tren de Renfe indique si es de un tipo cubierto por el abono (AVE, Avlo, Alvia, Euromed, Intercity).

**Why this priority**: Es la base de la recomendación de usar el abono en la feature 001.

**Independent Test**: Con trenes de varios tipos, se verifica que solo los de tipos cubiertos aparecen como cubiertos.

**Acceptance Scenarios**:

1. **Given** un AVE, Avlo, Alvia, Euromed o Intercity, **When** busco, **Then** aparece como cubierto por el abono.
2. **Given** un tren de otro tipo (p. ej. Media Distancia, Regional), **When** busco, **Then** aparece como no cubierto.

---

### User Story 3 - Fallo de Renfe controlado (Priority: P2)

Como viajero, si la web de Renfe no responde, bloquea la consulta o cambia de formato, quiero que la búsqueda continúe con los demás operadores y se me avise.

**Why this priority**: La web de Renfe no es una interfaz pública y puede cambiar sin aviso.

**Independent Test**: Simulando timeouts, bloqueos y respuestas con formato desconocido, se verifica que se notifica el fallo de Renfe sin datos inventados.

**Acceptance Scenarios**:

1. **Given** que Renfe no responde a tiempo, **When** busco, **Then** Renfe figura como no incluido y se avisa.
2. **Given** una respuesta con formato no reconocido, **When** busco, **Then** se trata como fallo y no se muestran trenes de Renfe.
3. **Given** que Renfe no sirve el trayecto o la fecha está fuera de su periodo de venta, **When** busco, **Then** no aporta trenes y no se considera fallo.

---

### Edge Cases

- Trenes con transbordo: se excluyen (solo directos).
- Precio solo disponible con tarjeta de fidelización o descuento: se ignora; se toma el precio general para 1 adulto.
- Tipo de tren no reconocido: se muestra como no cubierto por el abono y se registra para revisión.
- Consultas repetidas: se respeta un límite de frecuencia para no sobrecargar la web de Renfe.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: El sistema MUST obtener de Renfe los trenes directos para un origen, destino y fecha, usando las estaciones del catálogo (feature 002).
- **FR-002**: Para cada tren MUST obtener estaciones, hora de salida y llegada, duración, tipo de tren, disponibilidad y precio más bajo a la venta para 1 adulto.
- **FR-003**: El sistema MUST marcar como cubiertos por el abono los tipos AVE, Avlo, Alvia, Euromed e Intercity; la lista de tipos cubiertos MUST ser configurable.
- **FR-004**: El sistema MUST excluir trenes agotados y trenes con transbordo.
- **FR-005**: Un timeout, bloqueo o formato no reconocido MUST tratarse como fallo de Renfe, sin devolver datos parciales inventados.
- **FR-006**: Trayecto no servido o fecha fuera del periodo de venta MUST devolver cero trenes sin considerarse fallo.
- **FR-007**: El sistema MUST respetar un límite de frecuencia de consultas a Renfe y uso personal.
- **FR-008**: El comportamiento MUST poder verificarse con respuestas reales de Renfe grabadas, sin consultar la web real en las pruebas automáticas.

### Key Entities

- **Tren de Renfe**: estaciones, horas, duración, tipo de tren, precio, disponibilidad, cubierto por abono.
- **Tipos de tren cubiertos por el abono**: lista configurable (AVE, Avlo, Alvia, Euromed, Intercity).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: En el 100 % de los casos de prueba grabados, trenes, horarios, tipos y precios coinciden con la web de Renfe.
- **SC-002**: El 100 % de los trenes de tipos cubiertos aparecen como cubiertos, y ninguno de otro tipo.
- **SC-003**: Ante un fallo de Renfe, la búsqueda completa responde igualmente en menos de 20 segundos en el 95 % de los casos.

## Assumptions

- Se usa la web pública de Renfe sin iniciar sesión; el estado del abono del usuario no se consulta en esta feature.
- La técnica de obtención (consulta directa o navegador) se decide en el plan; si Renfe exige navegador, se aísla según la constitución.
- Uso personal y de baja frecuencia.
