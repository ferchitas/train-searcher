# Feature Specification: Catálogo de ciudades y estaciones

**Feature Branch**: `002-station-catalog`

**Created**: 2026-12-31

**Status**: Draft

**Input**: User description: "Poder elegir origen y destino por ciudad, considerando todas sus estaciones, y que la búsqueda funcione en Renfe, Ouigo e Iryo aunque cada uno identifique las estaciones a su manera."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Elegir origen y destino escribiendo el nombre de la ciudad (Priority: P1)

Como viajero, escribo parte del nombre de una ciudad y el sistema me sugiere las ciudades con servicio de al menos uno de los tres operadores, para elegir origen y destino sin conocer códigos ni nombres exactos de estación.

**Why this priority**: Sin origen y destino válidos no hay búsqueda posible.

**Independent Test**: Escribiendo fragmentos de nombres (con y sin tildes, en mayúsculas o minúsculas) se comprueba que aparecen las ciudades esperadas.

**Acceptance Scenarios**:

1. **Given** el catálogo cargado, **When** escribo "mad", **Then** aparece "Madrid".
2. **Given** el catálogo cargado, **When** escribo "cordoba" sin tilde, **Then** aparece "Córdoba".
3. **Given** el catálogo cargado, **When** escribo un texto que no coincide con ninguna ciudad, **Then** se indica que no hay coincidencias.
4. **Given** una ciudad con varias estaciones, **When** la sugiero, **Then** se muestra una sola entrada de ciudad (no una por estación).

---

### User Story 2 - Buscar en todas las estaciones de la ciudad y en todos los operadores (Priority: P1)

Como viajero, al elegir una ciudad quiero que la búsqueda considere todas sus estaciones y que cada operador reciba la estación que él conoce, para no perder trenes por diferencias de nombres o códigos.

**Why this priority**: Ouigo, Iryo y Renfe usan estaciones y códigos distintos (p. ej. Madrid Puerta de Atocha vs. Chamartín); sin esto se perderían ofertas.

**Independent Test**: Para una ciudad con varias estaciones y operadores con códigos distintos, se verifica que cada operador recibe sus estaciones correspondientes.

**Acceptance Scenarios**:

1. **Given** Madrid con estaciones Puerta de Atocha y Chamartín, **When** busco desde Madrid, **Then** se consideran trenes que salen de cualquiera de ellas.
2. **Given** una ciudad que un operador no sirve, **When** busco, **Then** ese operador no se consulta para esa ciudad y no se considera un fallo.
3. **Given** un resultado, **When** lo veo, **Then** se muestra la estación concreta de salida y llegada.

---

### Edge Cases

- Ciudades con nombres compuestos o variantes (p. ej. "Alicante/Alacant"): se encuentran por cualquiera de sus variantes.
- Estaciones con nombres distintos en cada operador para el mismo lugar físico: se agrupan en la misma estación.
- Un operador añade o elimina una estación: el catálogo se puede actualizar sin afectar a las búsquedas en curso.
- Par origen–destino sin ningún operador común: se informa al usuario de que no hay servicio directo entre esas ciudades.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: El sistema MUST mantener un catálogo de ciudades con servicio de al menos uno de Renfe, Ouigo o Iryo.
- **FR-002**: Cada ciudad MUST agrupar una o varias estaciones; cada estación MUST tener su identificación propia en cada operador que la sirve.
- **FR-003**: Los usuarios MUST poder buscar ciudades por texto parcial, sin distinguir mayúsculas, minúsculas ni tildes, y por nombres alternativos.
- **FR-004**: Al buscar trenes entre dos ciudades, el sistema MUST traducir cada ciudad a las estaciones correspondientes de cada operador.
- **FR-005**: El sistema MUST no consultar a un operador para un trayecto en el que no sirve el origen o el destino.
- **FR-006**: El sistema MUST indicar cuando no hay ningún operador que sirva ambas ciudades.
- **FR-007**: El catálogo MUST poder actualizarse sin cambiar el comportamiento de la búsqueda.
- **FR-008**: El catálogo inicial MUST cubrir al menos todas las ciudades servidas por Ouigo e Iryo y las ciudades de alta velocidad y larga distancia de Renfe (AVE, Avlo, Alvia, Euromed, Intercity).

### Key Entities

- **Ciudad**: nombre, nombres alternativos, estaciones.
- **Estación**: nombre, ciudad a la que pertenece, identificación en cada operador que la sirve.
- **Correspondencia operador–estación**: qué operador sirve qué estación y cómo la identifica.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: El usuario encuentra su ciudad escribiendo como máximo 4 caracteres en el 95 % de los casos.
- **SC-002**: El 100 % de las ciudades servidas por Ouigo e Iryo están en el catálogo.
- **SC-003**: Para ciudades con varias estaciones, el 100 % de las estaciones servidas por cada operador se consideran en la búsqueda.
- **SC-004**: Las sugerencias aparecen de forma instantánea para el usuario mientras escribe.

## Assumptions

- El catálogo se construye a partir de la información pública de los operadores y se revisa manualmente; no es necesario que se actualice solo en esta versión.
- Alcance: estaciones de España servidas por los tres operadores; las conexiones internacionales quedan fuera.
- La búsqueda de trenes (feature 001) usa este catálogo; la integración con cada operador (003–005) usa las identificaciones de estación de este catálogo.
