# Feature Specification: Búsqueda de ida y vuelta

**Feature Branch**: `001-round-trip-search`

**Created**: 2026-12-31

**Status**: Draft

**Input**: User description: "Una web que, dada una fecha, un origen y un destino, consulte Renfe, Ouigo e Iryo y saque la ida y la vuelta más baratas. Ida lo antes posible y como muy tarde a las 9; vuelta entre las 14 y las 18. Si no hay nada en franja, mostrar lo más cercano con un aviso. Tengo un abono de Renfe con el que cada trayecto me cuesta 31 €; si comprar en Ouigo, Iryo o la web de Renfe es más barato hay que indicar el precio y dónde comprar, y si es más caro, indicar que hay que usar el abono. Lo más importante es el precio, pero los resultados se ordenan por hora de salida."

## Clarifications

### Session 2026-12-31

- Q: ¿Los resultados aparecen progresivamente por operador o de una vez? → A: De una vez, con indicador de carga y tiempo máximo de espera por operador.
- Q: ¿Dónde se configura el abono? → A: En una pantalla de ajustes de la web, guardada por el backend en la base de datos, más un interruptor "usar abono" en cada búsqueda. El contador de billetes queda para la mejora de seguimiento del abono.
- Q: ¿Dónde se ejecuta la app y cómo se protege el acceso? → A: En un PC de casa siempre encendido (front y back), accesible desde la red local; más adelante posiblemente desde fuera vía VPN. Se aplican todas las medidas de seguridad necesarias: acceso con contraseña única, sesiones seguras, límites de intentos y de búsquedas, cabeceras de seguridad, HTTPS y secretos fuera del repositorio.
- Q: ¿Se puede buscar un solo tramo? → A: Por defecto ida y vuelta; un check "solo un tramo" permite buscar solo la ida o solo la vuelta.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Saber qué ida y qué vuelta comprar y dónde (Priority: P1)

Como viajero con abono de Renfe, indico fecha de ida, ciudad de origen y ciudad de destino (y opcionalmente una fecha de vuelta distinta). El sistema consulta Renfe, Ouigo e Iryo y, para la ida (salida ≤ 09:00) y para la vuelta (salida 14:00–18:00), me recomienda el tren con menor precio efectivo y me dice cómo comprarlo: en la web del operador con su precio, o con el abono si todas las compras directas son más caras que el abono.

**Why this priority**: Es el valor central: ahorrar dinero sin consultar tres webs a mano ni hacer cuentas con el abono.

**Independent Test**: Con datos conocidos de los tres operadores para una fecha y trayecto, se lanza una búsqueda y se verifica la recomendación de cada tramo (tren, forma de compra y precio) y el total.

**Acceptance Scenarios**:

1. **Given** trenes en franja de varios operadores y alguno con precio directo ≤ 31 €, **When** busco, **Then** se recomienda el tren con menor precio directo, indicando operador y precio, con la indicación de comprarlo en la web de ese operador.
2. **Given** que todos los trenes en franja de un tramo tienen precio directo > 31 € y existe al menos un tren de Renfe cubierto por el abono en franja, **When** busco, **Then** se recomienda usar el abono en el tren de Renfe cubierto con mejor hora, con precio efectivo 31 €.
3. **Given** un tren con precio directo exactamente 31 € y un tren cubierto por el abono, **When** busco, **Then** se recomienda la compra directa (el abono es la última opción).
4. **Given** dos opciones con el mismo precio efectivo, **When** busco, **Then** en la ida se recomienda la de salida más temprana y en la vuelta la de salida más cercana a la banda 16:00–17:00.
5. **Given** que la mejor ida se compra en Ouigo y la mejor vuelta requiere el abono, **When** busco, **Then** se recomiendan ambas formas de compra por separado y se muestra el coste total.
6. **Given** que no indico fecha de vuelta, **When** busco, **Then** la vuelta se busca el mismo día de la ida; **Given** que indico una fecha de vuelta, **Then** la vuelta se busca en esa fecha.
7. **Given** que el abono está marcado como no disponible en los ajustes, o que desactivo "usar abono" en la búsqueda, **When** busco, **Then** solo se recomiendan compras directas.
8. **Given** que cambio en la pantalla de ajustes el precio del abono o los tipos de tren cubiertos, **When** vuelvo a buscar (incluso tras reiniciar la aplicación), **Then** la recomendación usa los valores guardados.
9. **Given** que marco "solo un tramo" y elijo solo vuelta, **When** busco, **Then** solo se muestra la vuelta (franja 14:00–18:00) con su recomendación y su precio como total.

---

### User Story 2 - Ver todas las opciones de cada tramo ordenadas por hora (Priority: P1)

Como viajero, además de la recomendación, veo todos los trenes candidatos de cada tramo ordenados por hora de salida, con la recomendación destacada, para poder elegir otro si me interesa.

**Why this priority**: La recomendación sola no basta para decidir; el usuario quiere ver el panorama completo ordenado por hora.

**Independent Test**: Con varios trenes en franja, se verifica que el listado de cada tramo está ordenado por hora de salida ascendente y que la recomendación aparece destacada en su posición.

**Acceptance Scenarios**:

1. **Given** varios trenes en franja, **When** busco, **Then** cada tramo muestra sus candidatos ordenados por hora de salida ascendente, con la recomendación destacada.
2. **Given** un candidato, **When** lo veo en el listado, **Then** muestro operador, tipo de tren, estaciones, hora de salida y llegada, duración, precio directo, si está cubierto por el abono, precio efectivo y forma de compra recomendada.
3. **Given** que dos trenes salen a la misma hora, **When** busco, **Then** aparece primero el de menor precio efectivo.

---

### User Story 3 - Aviso cuando no hay trenes en mi horario (Priority: P1)

Como viajero, si para un tramo no hay ningún tren dentro de mi franja, quiero ver igualmente los trenes más cercanos con un aviso claro de que están fuera de horario (p. ej. cuando solo queda Ouigo a las 10:20).

**Why this priority**: Ocurre con frecuencia y sin este comportamiento la búsqueda parecería vacía o engañosa.

**Independent Test**: Con datos sin trenes en franja para un tramo, se verifica que aparecen los más cercanos marcados como fuera de horario y un aviso visible.

**Acceptance Scenarios**:

1. **Given** que no hay ninguna ida con salida ≤ 09:00 y sí una de Ouigo a las 10:20, **When** busco, **Then** se muestra la de las 10:20 (y las siguientes más cercanas) marcadas como fuera de horario, con aviso visible, y la recomendación se calcula entre ellas.
2. **Given** que no hay vueltas entre 14:00 y 18:00 y sí a las 13:00 y a las 19:30, **When** busco, **Then** se muestran como fuera de horario, ordenadas por hora de salida, con aviso visible.
3. **Given** que existe al menos un tren en franja para un tramo, **When** busco, **Then** no se muestran trenes fuera de franja para ese tramo.
4. **Given** que no hay ningún tren para un tramo en todo el día, **When** busco, **Then** se indica claramente que no hay opciones para ese tramo.

---

### User Story 4 - Resultados aunque falle un operador (Priority: P2)

Como viajero, si un operador no responde o falla, quiero ver los resultados de los demás y saber cuál falta.

**Why this priority**: Las webs de los operadores cambian y fallan; la herramienta debe seguir siendo útil.

**Independent Test**: Simulando el fallo de un operador, se verifica que se muestran los resultados del resto y un aviso con el operador excluido.

**Acceptance Scenarios**:

1. **Given** que un operador falla o no responde a tiempo, **When** busco, **Then** veo los resultados de los demás y un aviso indicando qué operador no está incluido.
2. **Given** que Renfe falla, **When** busco, **Then** no se ofrece el abono (no hay trenes cubiertos que mostrar) y se avisa de que la recomendación puede no ser la óptima.
3. **Given** que fallan los tres operadores, **When** busco, **Then** se informa de que no se ha podido obtener ningún resultado y puedo reintentar.

---

### Edge Cases

- Trenes que salen exactamente a las 09:00, 14:00 o 18:00: dentro de franja (límites inclusivos).
- Trenes agotados: no se muestran.
- Origen igual a destino, fecha de ida pasada o fecha de vuelta anterior a la de ida: búsqueda rechazada con mensaje claro.
- Fecha de hoy: no se muestran trenes que ya han salido.
- Vuelta el mismo día: no se recomienda una vuelta que salga antes de la llegada de la ida recomendada.
- Fuera de franja: "más cercanos" se mide por la distancia en minutos al límite de la franja más próximo; se muestran como máximo 3 por tramo.
- Precio directo no disponible para un tren cubierto por el abono (p. ej. agotado en venta normal): el tren no se muestra, al no poder confirmarse disponibilidad.
- Ciudad con varias estaciones: se consideran todas (resolución de estaciones según la feature 002).
- Fecha fuera del periodo de venta de un operador o trayecto no cubierto por un operador: ese operador no aporta resultados y no se considera un fallo.
- El formato de respuesta de un operador cambia: se trata como fallo de ese operador; nunca se muestran precios u horarios inventados.
- Búsqueda repetida con los mismos datos en poco tiempo: se pueden reutilizar resultados recientes (máximo 10 minutos), indicando su antigüedad.
- Sesión caducada durante el uso: la siguiente acción redirige a la pantalla de acceso sin perder los datos introducidos en el formulario de búsqueda.
- Primer arranque sin contraseña configurada: la aplicación no expone ninguna funcionalidad hasta que se configure.

## Requirements *(mandatory)*

### Functional Requirements

**Entrada y validación**

- **FR-001**: Los usuarios MUST poder buscar indicando fecha de ida, ciudad de origen y ciudad de destino, y opcionalmente fecha de vuelta; sin fecha de vuelta, la vuelta es el mismo día que la ida.
- **FR-001a**: Por defecto la búsqueda es de ida y vuelta. Un check "solo un tramo" MUST permitir elegir buscar solo la ida o solo la vuelta, con una única fecha; en ese caso solo se calcula, muestra y suma el tramo elegido, con sus franjas y reglas, y no aplica FR-017. La vuelta siempre va de la ciudad de destino a la de origen, también en "solo vuelta".
- **FR-002**: El sistema MUST rechazar búsquedas con origen igual a destino, fecha de ida pasada o fecha de vuelta anterior a la de ida, explicando el motivo.

**Consulta**

- **FR-003**: El sistema MUST consultar Renfe, Ouigo e Iryo en cada búsqueda y combinar sus resultados.
- **FR-004**: El sistema MUST seguir devolviendo resultados cuando uno o dos operadores fallen o no respondan a tiempo, indicando qué operadores no se han incluido.
- **FR-004a**: El sistema MUST consultar los operadores en paralelo y devolver el resultado completo de una sola vez; mientras tanto la interfaz MUST mostrar un indicador de carga. Cada operador tiene un tiempo máximo de espera configurable (por defecto 15 s); superado, se trata como fallo de ese operador.
- **FR-005**: El sistema MUST limitar la frecuencia de consultas a cada operador y puede reutilizar resultados de hasta 10 minutos de antigüedad, indicando la antigüedad de los datos.
- **FR-006**: El sistema MUST interpretar todas las horas en la hora oficial peninsular española.

**Franjas**

- **FR-007**: Son candidatos de ida en franja los trenes con salida ≤ 09:00.
- **FR-008**: Son candidatos de vuelta en franja los trenes con salida entre 14:00 y 18:00, ambos inclusive.
- **FR-009**: Si un tramo no tiene candidatos en franja, el sistema MUST mostrar hasta 3 trenes disponibles más cercanos a la franja, marcados como fuera de horario y con un aviso visible; la recomendación de ese tramo se calcula entre ellos.
- **FR-010**: Si existe al menos un candidato en franja para un tramo, el sistema MUST NOT mostrar trenes fuera de franja para ese tramo.
- **FR-011**: Si no hay ningún tren para un tramo, el sistema MUST indicarlo explícitamente.

**Precio efectivo y abono**

- **FR-012**: El abono MUST tener un precio fijo por trayecto (por defecto 31 €), un conjunto de tipos de tren de Renfe cubiertos (por defecto AVE, Avlo, Alvia, Euromed, Intercity) y un estado disponible/no disponible.
- **FR-012a**: Los usuarios MUST poder ver y modificar la configuración del abono en una pantalla de ajustes de la web; el backend MUST validarla (precio > 0, al menos un tipo cubierto) y guardarla en la base de datos asociada al propietario, de forma que persista entre reinicios.
- **FR-012b**: Cada búsqueda MUST incluir un interruptor "usar abono" (activado por defecto si el abono está disponible); desactivado, la búsqueda solo recomienda compras directas.
- **FR-013**: Para cada tramo, el sistema MUST calcular la recomendación así: si el menor precio directo entre los candidatos es ≤ precio del abono, se recomienda ese tren con compra directa en su operador; si es > precio del abono y existe un candidato cubierto por el abono y el abono está disponible y "usar abono" está activado en la búsqueda, se recomienda usar el abono en el candidato cubierto con mejor hora; en otro caso, se recomienda el tren de menor precio directo.
- **FR-014**: El precio efectivo de una recomendación MUST ser el precio directo si se compra directo, o el precio del abono si se usa el abono.
- **FR-015**: A igual precio efectivo, MUST ganar la mejor hora: en la ida, la salida más temprana; en la vuelta, la salida más cercana a la banda 16:00–17:00 (distancia 0 dentro de la banda; si persiste el empate, la más temprana).
- **FR-016**: La ida y la vuelta MUST optimizarse de forma independiente, permitiendo combinar operadores y formas de compra distintas.
- **FR-017**: En vuelta el mismo día, el sistema MUST NOT recomendar una vuelta que salga antes de la hora de llegada de la ida recomendada.

**Presentación**

- **FR-018**: El sistema MUST mostrar la recomendación de cada tramo con: operador, tipo de tren, estaciones, hora de salida y llegada, duración, forma de compra (web de operador o abono) y precio efectivo; y el coste total ida + vuelta.
- **FR-019**: El sistema MUST mostrar todos los candidatos de cada tramo ordenados por hora de salida ascendente (desempate por menor precio efectivo), con la recomendación destacada.
- **FR-020**: Cada candidato MUST mostrar precio directo, si está cubierto por el abono y precio efectivo.
- **FR-021**: Los precios MUST mostrarse en euros con dos decimales y calcularse sin errores de redondeo.
- **FR-022**: El sistema MUST NOT mostrar precios u horarios que no provengan de los operadores; un formato no reconocido se trata como fallo del operador.

**Acceso y seguridad**

- **FR-023**: Toda la aplicación (web y API, salvo la pantalla de acceso) MUST requerir autenticación con una contraseña única de propietario; la contraseña MUST guardarse solo como hash robusto (Argon2) y definirse fuera del repositorio mediante variable de entorno (sin asistente de primer arranque).
- **FR-024**: Tras autenticarse, la sesión MUST mantenerse con una cookie `HttpOnly`, `Secure` y `SameSite=Strict`, con caducidad por inactividad (por defecto 7 días) y opción de cerrar sesión; las operaciones que modifican datos MUST estar protegidas frente a CSRF.
- **FR-025**: El sistema MUST limitar los intentos de acceso fallidos a 5 por minuto por IP (al superarse, bloqueo de 15 minutos) y las búsquedas a 10 por minuto por sesión, respondiendo con un error claro al superarse.
- **FR-026**: El sistema MUST servirse por HTTPS (certificado configurable) y aplicar cabeceras de seguridad (CSP, HSTS, `X-Content-Type-Options`, `Referrer-Policy`, `frame-ancestors 'none'`); CORS MUST limitarse al origen de la propia web.
- **FR-027**: El backend MUST validar todas las entradas (fechas, ciudades, configuración del abono) y MUST NOT incluir en logs ni en respuestas de error contraseñas, cookies de sesión, secretos ni trazas internas.
- **FR-028**: Por defecto, el sistema MUST escuchar solo en la red local; exponerlo fuera (p. ej. vía VPN) MUST requerir una configuración explícita.

### Key Entities

- **Franja horaria**: límites de salida de ida (≤ 09:00) y de vuelta (14:00–18:00), y banda preferida de vuelta (16:00–17:00).
- **Tren (oferta)**: operador, tipo de tren, estaciones de origen y destino, fecha, hora de salida y llegada, duración, precio directo, disponibilidad.
- **Abono**: propietario, precio fijo por trayecto, tipos de tren cubiertos, disponible sí/no. Persistido; uno por propietario.
- **Búsqueda**: tipo (ida y vuelta / solo ida / solo vuelta), fecha de ida, fecha de vuelta (por defecto la misma), ciudad de origen, ciudad de destino, usar abono sí/no.
- **Candidato**: tren dentro del tramo, con indicación de en franja/fuera de horario, cubierto por abono y precio efectivo.
- **Recomendación**: candidato elegido para un tramo, forma de compra (directa en operador X / abono) y precio efectivo.
- **Resultado**: recomendación y candidatos de ida y de vuelta, coste total, avisos (fuera de horario, operadores excluidos) y antigüedad de los datos.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: En el 95 % de las búsquedas con los tres operadores disponibles, el resultado se muestra en menos de 20 segundos.
- **SC-002**: En el 100 % de los casos de prueba, la recomendación de cada tramo (tren, forma de compra y precio efectivo) coincide con la calculada manualmente aplicando las reglas de abono y desempate.
- **SC-003**: El 100 % de los trenes fuera de franja que se muestran llevan aviso, y ninguno se muestra cuando hay opciones en franja.
- **SC-004**: Cuando un operador falla, la búsqueda devuelve resultados de los demás en el 100 % de los casos, con aviso visible.
- **SC-005**: El usuario decide qué comprar y dónde sin abrir las webs de los operadores salvo para la compra final.
- **SC-006**: El 100 % de las peticiones a la API o a la web sin sesión válida son rechazadas o redirigidas a la pantalla de acceso, y tras 5 intentos fallidos en un minuto desde la misma IP se bloquean temporalmente los siguientes.

## Assumptions

- Uso personal, un único usuario autenticado con contraseña única (sin registro ni cuentas); los datos persistidos (configuración del abono) se asocian a un propietario por defecto para permitir múltiples usuarios en el futuro.
- Despliegue: un PC doméstico siempre encendido ejecuta frontend y backend, accesible desde la red local; el acceso externo vía VPN es una posible evolución posterior.
- 1 pasajero adulto, sin descuentos; se toma el precio más bajo publicado para cada tren, sin extras.
- Solo trenes directos de Renfe (tipos de alta velocidad y larga distancia vendidos en su web), Ouigo e Iryo.
- El abono vale para cualquier tren cubierto con plazas a la venta; no se modela un cupo específico de plazas de abono.
- Billetes restantes y caducidad del abono, ahorro visible, estancia mínima, enlace de compra preseleccionado, favoritos, franjas personalizadas y alertas de precio quedan fuera de esta feature (mejoras posteriores).
- La resolución de ciudades y estaciones la aporta la feature 002-station-catalog; la integración real con cada operador, las features 003, 004 y 005. Esta feature se valida con datos de prueba de los operadores y usa un listado semilla de ciudades (sin estaciones) que 002 sustituirá.
- La compra no se realiza en la aplicación.
- Interfaz en español, navegadores modernos de escritorio y móvil.
