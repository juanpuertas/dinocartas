# PATCHOSAURS

*Patch* (remiendo) + *dinosaurs*. Por dentro, los crates, la carpeta de datos (`local.remiendos.juego`) y las claves guardadas conservan el nombre antiguo, Remiendos: cambiarlos perdería las partidas.

Juego de cartas táctico 3 contra 3. Armas criaturas pieza a pieza; cada pieza aporta una carta o una pasiva.
Es un juego original: nombre, criaturas, cartas, textos, arte y música propios.

## 1. Concepto

Los **Patchosaurs** son dinosaurios de juguete, hechos a mano, que cobraron vida en un taller abandonado. Se desarman y rearman a voluntad, así que construir tu criatura es parte del mundo y no solo un menú.

Pilares:
1. **Constructor libre**: en multijugador, todas las piezas están disponibles desde el primer minuto.
2. **Leer al rival**: ambos jugadores planifican en secreto y los turnos se resuelven a la vez.
3. **Premios solo cosméticos**: la campaña nunca da ventaja contra tus amigos.

## 2. Diseño de juego

### 2.1 Materiales (clases)

| Material | Estilo | Vida | Velocidad | Skill | Moral |
|---|---|---|---|---|---|
| Tierra | Tanque, escudos | 52 | 31 | 37 | 40 |
| Rayo | Daño constante, energía | 44 | 38 | 42 | 36 |
| Agua | Daño explosivo, frágil | 40 | 45 | 37 | 38 |
| Aire | Velocidad, robo de cartas | 40 | 55 | 38 | 27 |
| Insecto | Control, combos | 43 | 42 | 47 | 28 |
| Planta | Curación, desgaste | 49 | 33 | 41 | 37 |

Todos suman 160. *Skill* potencia los combos y la ventaja de tipo; *Moral* da probabilidad de crítico y barras de last stand.

**Rueda de ventajas:** Tierra > Rayo > Agua > Aire > Insecto > Planta > (Tierra).
Cada material es fuerte contra los **dos siguientes**, débil contra los **dos anteriores**, y neutro contra sí mismo y el opuesto. Cuenta el tipo de la carta contra el tipo del dinosaurio que la recibe. La diferencia es de `8 + skill / 5` puntos (15-17 % de base, máximo 30 %): con ventaja se suma usando el skill del atacante, y con desventaja se resta usando el del defensor.

Materiales secretos (se desbloquean en campaña, con estadísticas equivalentes): **Tinta**, **Sal** y **Eco**. Solo cambian el cuerpo; no tienen piezas propias.

### 2.2 Piezas

Cada Remiendo tiene un cuerpo (material) y 5 piezas de cualquier material:

| Hueco | Aporta |
|---|---|
| Cabeza | Carta, tiende a control |
| Manos | Carta, tiende a daño |
| Lomo | Carta, tiende a defensa |
| Cola | Carta, tiende a utilidad |
| Núcleo | Habilidad pasiva |

- Contenido: 22 cartas por material (6 de Cabeza, 4 de Manos, 6 de Lomo y 6 de Cola) = **132 cartas**, más 6 x 4 = **24 núcleos**. Total: **156 piezas**.
- Hay 36 opciones de Cabeza, Lomo y Cola, y 24 de Manos y de núcleo: 36^3 x 24^2 x 6 cuerpos = unos **161 millones** de combinaciones.

### 2.3 Combate

- 3 contra 3. Cada criatura ocupa una fila: frente, medio o retaguardia. Por defecto se ataca a la más adelantada.
- Mazo de 24 cartas: 2 copias de cada una de las 4 cartas de cada criatura.
- Inicio: 6 cartas y 3 de energía. Cada ronda: +3 cartas y +2 de energía. Máximo 10 de cada una.
- Fases: robar > planificar en secreto (45 s, configurable) > revelar > resolver por velocidad > efectos finales.
- Máximo 4 cartas por criatura y ronda.
- Desde la ronda 10, el **Desgaste** daña a todos para evitar partidas eternas.

**Daño** (en enteros, sin decimales, para que sea reproducible):
`base x ventaja (≈116% / 100% / ≈84%, ver 2.1) x afinidad (110% si la carta es del material del cuerpo) x combo x crítico (150%)`, y después se resta el escudo.

**Last stand:**
- Un golpe tumba del todo si llega al 120 % de la vida que queda. Si la agota sin llegar, el dinosaurio se queda en last stand con sus barras.
- Barras: `moral / 10 - 1`, entre 1 y 6. De base salen de 1 a 3; las suben el estado Animado (+15 de moral) y los núcleos de moral.
- Un golpe recibido quita 2 barras (ninguna si el escudo lo para entero). Cada carta jugada, y cada daño que no es un golpe, quita 1. Sin barras, cae.
- En last stand no hay curación.
- `REGLAS`, en `crates/core/src/lib.rs`, forma parte de la huella de red: hay que cambiarla cada vez que cambien las reglas, para que dos versiones distintas no jueguen entre sí.

### 2.4 Combos

| Combo | Condición | Efecto |
|---|---|---|
| Puntada | 2+ cartas de la misma criatura (las gratis no cuentan) | Daño extra según Skill |
| Costura | 2 criaturas usan el mismo material en la ronda | Escudo para ambas |
| Contraste | Una criatura usa 3 materiales distintos | Roba 1 carta |
| Relevo | Atacas al objetivo que acaba de golpear un aliado | +15% de daño |
| Obra maestra | Cabeza, Manos, Lomo y Cola en la misma ronda | Activa el efecto especial del Núcleo |

### 2.5 Estados

Hay 26. La lista y su explicación salen de `Estado`, en `crates/core/src/tipos.rs`; la guía del juego las toma de ahí.

- **Buenos:** Pulido, Acolchado, Provocar, Oculto, Ligero, Animado y Fortalecido.
- **Malos:** Deshilachado, Agrietado, Empapado, Oxidado, Desanimado, Maldito (sin críticos), Envenenado (10 por ronda y acumulación, hasta 5), Apestado (los golpes van a otro), Helado (sin last stand), Dormido (el próximo golpe ignora su escudo), Marcado (el próximo golpe es crítico), Quebradizo (su escudo se gasta el doble) y Reseco (sin curación).
- **Hacen fallar el próximo ataque:** Asustado y Aturdido; con Aturdido, además, el escudo no protege.
- **Bloquean cartas en la ronda siguiente:** Mareado (Cabeza), Enredado (Manos), Entumecido (cuerpo a cuerpo) y Cegado (a distancia). No afectan a las cartas ya elegidas.

### 2.6 Bots y entrenamiento

| Dificultad | Cómo juega |
|---|---|
| Aprendiz | Casi al azar |
| Oficial | Busca el mejor golpe inmediato |
| Maestra | Compara 12 planes en 3 futuros imaginados |
| Relojera | Compara 42 planes en 8 futuros imaginados |

Ningún bot ve tu mano. En **Entrenamiento**, dos bots pelean con los equipos que elijas: una pelea paso a paso o 100 de golpe con el porcentaje de victorias.

## 3. Campaña: "El taller sin dueña"

La Relojera desapareció y los Patchosaurs se están descosiendo. Recorres seis salas del taller para averiguar por qué. Las decisiones llevan a 3 finales.

| Sala | Enseña | Jefe |
|---|---|---|
| 1. La Cantera (Tierra) | Bases, escudos | La Vasija Hueca, un cangrejo ermitaño |
| 2. El Cuarto de Máquinas (Rayo) | Gestión de energía | Don Remache, un rinoceronte caldera |
| 3. El Invernadero (Planta) | Estados y curación | Madre Liquen, una babosa con jardín |
| 4. El Altillo de los Vientos (Aire) | Velocidad, robo | La Veleta, un gallo de tejado |
| 5. La Cisterna (Agua) | Críticos, posición | La Marea Quieta, un pulpo |
| 6. El Insectario (Insecto) | Combos avanzados | La Reina de los Nudos, una araña costurera |

**Duración prevista de la primera partida** (se valida jugando):

| Por sala | Minutos |
|---|---|
| 7 combates x 7 min | 49 |
| 1 élite | 9 |
| 1 jefe | 12 |
| Eventos, taller y diálogos | 15 |
| **Total** | **85** |

85 min x 6 salas = **8,5 horas** y 54 combates.

**Cómo funciona una sala** (La Cantera)
- 12 pisos con rutas ramificadas: combates, un piso con élite, 2 de eventos, un banco de trabajo y el jefe.
- La vida se conserva entre combates; al ganar se recupera un 25%. Si pierdes, reintentas con la vida completa.
- Ganar da a elegir 1 de 3 piezas; la élite da un núcleo y vida máxima. Entre combates se rehace el equipo.
- La Vasija Hueca se agrieta a 2/3 y 1/3 de vida y recompone a sus compañeros caídos.
- El progreso se guarda solo en cada paso.

**Reglas propias del Cuarto de Máquinas**
- Don Remache: su presión sube cada ronda y a la tercera suelta vapor sobre todo tu equipo. Terminar la ronda con 2 de energía abre la válvula: se gasta y la presión no sube.
- La Dinamo Loca: quien guarde más de 3 de energía recibe una descarga.
- El Relevo Fantasma: cada 3 rondas, los dos equipos pierden 2 de energía.
- Las decisiones de una sala cambian la introducción de la siguiente.

**Reglas propias del Invernadero**
- Madre Liquen: cada 2 rondas deshilacha a tu dinosaurio más sano y se cura 35 por cada uno de los tuyos con estados negativos.
- El Aspersor: cada 2 rondas cura 40 a todas las criaturas de los dos equipos.
- La Nube de Polen: cada 2 rondas oxida a los que van delante.

**Reglas propias del Altillo de los Vientos**
- La Veleta: el viento gira cada ronda. A favor, sopla sobre tu dinosaurio más lento; en contra, actúan primero los lentos y sopla sobre el más rápido. Se lleva las cartas que guardes por encima de 6.
- El Coleccionista de Corrientes: ráfaga sobre las manos de más de 5 cartas. Las Cometas Gemelas: solo el viento que gira.

**Reglas propias de la Cisterna**
- La Marea Quieta: empieza cada ronda con 80 de escudo, salvo que en la anterior recibiera un crítico. Cada 2 rondas, el que va delante en cada equipo pasa al fondo.
- El Remolino: solo el cambio de filas. El Agua Cristalina: +25% de crítico para todos.

**Reglas propias del Insectario**
- La Reina de los Nudos: si no logras 2 combos distintos en la ronda, se cura 45 y enreda a tu dinosaurio más sano.
- El Telar: cada combo distinto quita 20 de vida al que va delante en el otro equipo. La Tejedora Ciega: cada 2 rondas enreda a los que van delante.

**Finales**

| Final | Se abre con |
|---|---|
| El último hilo | Siempre disponible |
| El jardín del taller | Aceptar la raíz o cantarle a la maceta (Invernadero) |
| Un día más de cuerda | Dar cuerda a los relojes o pedir la pieza de la caldera (Máquinas), o arreglar el cuco (Altillo) |

Los finales vistos se conservan al empezar otra campaña.

**Rejugabilidad**
- Mapa con rutas ramificadas y eventos generados por semilla.
- 3 finales según tus decisiones.
- **10 niveles de dificultad** (hechos), cada uno suma su regla a las anteriores: más vida rival, menos recuperación, rivales que anticipan, banco más flojo, energía extra para los rivales que no son jefes, 2 premios en vez de 3, más vida, jefes con aún más vida, reintentos al 70% y élites y jefes con el bot Relojera. Todos disponibles desde el principio.
- **Modo Retales** (hecho): viaje de 10 pisos con equipo al azar y rivales de todas las salas. Tras cada victoria se elige una mejora acumulable de entre 10 o una pieza. A la tercera derrota se acaba. Se guarda aparte de la campaña.
- Retos: un solo material, sin curación, equipo de 2.

**Premios para el multijugador** (solo cosméticos)
- **Acabados** (hechos): uno por sala (Porcelana, Latón, Musgo, Origami, Vitral, Luciérnaga) , uno por final (Hilo de oro, Jardín, Relojería), Retales (completar un viaje) y Medianoche (completar la historia en dificultad 5 o más). El rival los ve en red.
- **Escenarios** (hechos): la Playa de los Fósiles, el Valle Helado, el Patio de los Carretes y el Taller están abiertos desde el principio; cada sala superada abre el suyo para jugar con bots y amigos. Cada jugador ve el que haya elegido.
- Los premios se conservan al empezar otra campaña. Se ven todos en «Colección».
- Pendiente: accesorios, dorsos de carta, títulos y los 3 cuerpos secretos.

## 4. Tecnología

| Capa | Elección | Motivo |
|---|---|---|
| Escritorio | Tauri 2 | Ejecutable ligero, backend en Rust |
| Reglas | Crate de Rust puro | Testeable y sin depender de la interfaz |
| Combate | SVG animado (Web Animations) | Nítido a cualquier tamaño y sin otra dependencia; PixiJS solo si faltara rendimiento |
| Menús y constructor | Svelte 5 + JavaScript | Poco código y ligero |
| Red | TCP y UDP de la biblioteca estándar | Partidas en LAN con detección automática y sin dependencias |
| Contenido | Archivos RON | Añadir cartas sin tocar código |
| Guardado | JSON con versión | Fácil de migrar y copiar |

**¿Por qué no Bevy?** Es la mejor opción si se prescinde de Tauri. Usar los dos juntos obliga a coordinar dos sistemas de ventana, y este juego tiene mucha interfaz (constructor, cartas, colección), que es donde la web resulta más cómoda.

**Rendimiento:** en pantalla hay 6 criaturas, unas 20 cartas y partículas. Debería ir a 60 FPS con gráfica integrada. Lo que puede pesar son las texturas y el audio, no la lógica.

### 4.1 Estructura

```
juego-axie/
  crates/
    core/       reglas, combate, combos, RNG con semilla
    content/    carga y validación de piezas y campaña
    ai/         rivales de campaña
    campana/    mapa, progreso, eventos y premios
    net/        anfitrión, cliente, descubrimiento LAN
    sim/        simulador masivo para equilibrar
    puente/     todas las órdenes que la interfaz puede pedir, y el guardado; lo usan la app y la web
    web/        el juego en WebAssembly para el navegador
  data/         piezas, estados, enemigos, salas, skins (RON)
  src-tauri/    ventana, ficheros y partidas en red
  ui/           Svelte + SVG
  assets/       arte y audio propios
```

### 4.2 Reglas de arquitectura

1. `core` no conoce ni la interfaz ni la red: recibe acciones y devuelve una lista de eventos.
2. La interfaz solo **anima eventos**; nunca calcula daño.
3. Misma semilla + mismas acciones = misma partida. Eso permite repeticiones y reproducir errores.
4. El anfitrión manda. A cada cliente se le envía solo lo que puede ver; nunca la mano rival.

### 4.3 Multijugador

- **LAN**: uno crea sala y el otro la ve en la lista o entra por IP (puertos TCP 47616 y UDP 47615). El firewall de Windows pedirá permiso al anfitrión la primera vez.
- **Mismo PC**: por turnos, con pantalla de "pasa el mando" para ocultar la mano.
- **A distancia**: sin servidor propio, mediante una VPN tipo Tailscale.
- Si alguien se cae, se reconecta solo durante 60 s y retoma la ronda.
- Pendiente: compartir equipos con un código de texto.
- Al conectar se compara la versión del contenido para evitar desajustes.

### 4.4 Arte

Estilo: dinosaurios rechonchos de ojos grandes y brillantes, con mofletes, colores suaves y contorno teñido del color de cada elemento. Siluetas, piezas y escenarios propios. El combate ocupa toda la ventana, con las cartas sobre el escenario; el de serie es el Claro de los Helechos. Los acabados son tramas SVG en `ui/src/acabados.js`.

Piezas en SVG por capas con puntos de anclaje comunes, para que cualquier pieza encaje en cualquier cuerpo. Las skins cambian paleta, textura y accesorios, sin redibujar las 156 piezas.

Cada material es una especie: Tierra, anquilosaurio; Rayo, triceratops; Agua, espinosaurio; Aire, pterosaurio; Insecto, bicho con branquias de ajolote; Planta, estegosaurio. Siguen los dibujos de `inspiracion/`: una bolita con la cara de frente, patitas de botón, colores pastel, ojos pequeños y boca de gatito. Sus gestos (`anda`, `salta`, `festeja`, `ataca`, `golpe`) son clases de `estilo.css` que se piden a `Dino.svelte`; `Paseo.svelte` los suelta por la portada. Los cuerpos están en `ui/src/especies.js`, las piezas de lomo en `lomos.js`, las demás en `dibujos.js` y `variantes.js`, y los jefes, que no son dinosaurios, en `jefes.js`.

Los seis jefes (`ui/src/jefes.js`) salen del mismo molde redondo y del mismo lienzo que las especies: cara grande de frente, patas de botón, luz arriba y sombra abajo. Sus partes llevan las mismas clases que mueve `estilo.css` (`torso`, `cola`, `pata`, `garra`, `ala`, `copete`, `ojo`), así que andan, atacan, encajan golpes y festejan como los dinosaurios. Lo que va en `suelo` (la veleta, la espuma) no salta con ellos y desaparece al caer vencidos.

### 4.5 Sonido

No hay archivos de audio: todo se calcula con WebAudio al momento. `ui/src/canciones.js` tiene la música escrita nota a nota (`valle`, `mapa`, `pelea` y `jefe`), `sintetizador.js` los instrumentos y los efectos, y `sonido.svelte.js` los volúmenes, el cambio de canción y el arranque tras el primer clic. Cada elemento golpea con un sonido distinto. Se ajusta en Ajustes, y se calla al minimizar la ventana.

## 5. Plan de orquestación

**Estado:** fases 0 a 4 implementadas. Fase 5 completa en contenido: las seis salas y los tres finales, en `data/` y `crates/campana`. De la fase 6 están hechos los acabados, los escenarios, la colección, los niveles de dificultad y el Modo Retales; faltan los retos. Falta medir con personas cuánto dura la campaña y probar la red entre dos PC reales.

- Desarrollo: `pnpm tauri dev`
- Instalador de Windows: `pnpm tauri build` (sale en `target/release/bundle/nsis`). Al publicar otro, subir `version` en `tauri.conf.json`; todos deben tener la misma versión para jugar en red
- APK de Android: `pnpm tauri android build --apk --target aarch64 --target armv7`, con `ANDROID_HOME`, `NDK_HOME` y `JAVA_HOME` apuntando a `%LOCALAPPDATA%\Android`. El proyecto está en `src-tauri/gen/android`. La firma son `patchosaurs.jks` y `firma.properties`, en esa misma carpeta: sin ellos no se puede publicar una actualización que se instale encima, así que hay que guardar copia
- Navegador (iPhone): `pnpm dev-web` para probar y `pnpm build-web` para generar `dist-web` (una vez: `rustup target add wasm32-unknown-unknown`). Al subir a `main`, `.github/workflows/web.yml` lo publica en https://juanpuertas.github.io/dinocartas/. El motor corre en un hilo aparte (`ui/src/puente-obrero.js`), la partida se guarda en IndexedDB y funciona sin conexión. No tiene partidas en red. `$puente` es `puente-app.js` o `puente-web.js` según la versión (`vite.config.js`)
- App de iPhone sin firmar: `.github/workflows/iphone.yml`, a mano. Caduca a los 7 días con un Apple ID gratuito
- En el móvil la página mide 540 px de alto (`ui/src/main.js`) y `window.atras` (`App.svelte`) atiende el botón atrás
- Pruebas: `cargo test --release`
- Equilibrio: `cargo run --release -p remiendos-sim -- 10000 1 1` (partidas, bot A, bot B)

Un orquestador define los contratos (tipos, eventos, formato de datos) y reparte el trabajo. Solo van en paralelo las tareas que tocan carpetas distintas.

| Fase | Trabajo | En paralelo | Se cierra cuando |
|---|---|---|---|
| 0. Contratos | Workspace, tipos, eventos, esquema RON | No | Compila y Tauri abre una ventana |
| 1. Motor | Combate, combos, estados; 24 cartas y 6 núcleos | No | Tests en verde; 10.000 partidas simuladas sin fallos |
| 2. Primer jugable | A: escena de combate. B: constructor. C: IA básica | A, B, C | Armas un equipo y ganas o pierdes contra la IA |
| 3. Multijugador | A: mismo PC. B: LAN, reconexión | A, B | Partida completa entre 2 PC |
| 4. Contenido | A: 132 cartas y 24 núcleos. B: arte. C: equilibrio | A, B; luego C | Ningún material fuera del 45-55% de victorias |
| 5. Campaña | A: mapa, eventos, guardado. B: guion, enemigos, jefes. C: IA avanzada | A, B, C | Se completa de principio a fin |
| 6. Premios | Skins, logros, dificultades, Modo Retales | Parcial | Una skin ganada se ve en el PC del rival |
| 7. Pulido | Audio, tutorial, accesibilidad, instalador | Sí | Se instala y funciona en un PC limpio |

**Punto de decisión tras la fase 2:** si el combate no divierte con 24 cartas, se ajustan las reglas antes de crear las demás.

### Papeles

| Aire | Carpetas |
|---|---|
| Orquestador | Contratos, integración, revisión |
| Motor | `crates/core`, `crates/sim` |
| Contenido | `data`, `crates/content` |
| IA | `crates/ai` |
| Red | `crates/net` |
| Interfaz | `ui`, `src-tauri`, `crates/puente`, `crates/web` |
| Arte | `assets` |
| Persona (tú y tus amigos) | Probar, decidir qué divierte, aprobar el estilo |

## 6. Riesgos

| Riesgo | Respuesta |
|---|---|
| 156 piezas de arte es lo más costoso | Empezar con 30 piezas y silueta simple |
| Combinaciones demasiado fuertes | Simulador y límites por carta |
| Campaña repetitiva | Cada sala introduce una mecánica y un jefe con reglas propias |
| Alcance excesivo | Cada fase, desde la 2, deja algo jugable |

## 7. Decisiones pendientes

- [ ] Nombre definitivo
- [x] Estilo visual: dinosaurios de juguete
- [x] Materiales: Tierra, Rayo, Agua, Aire, Insecto y Planta
- [ ] Multijugador: solo 1 contra 1, o también torneos de 4 a 8

## Las 132 cartas

Salen de `inspiracion/Nuevas_cartas.xlsx` y sustituyen a las 96 anteriores. Coste, ataque, escudo y efecto son los del Excel; los nombres son propios, porque los del Excel son de Axie Infinity. Cada línea de `data/piezas.ron` termina con el número de su fila en el Excel.

Se reparten así: Cuerno → Cabeza, Boca → Manos, Espalda → Lomo, Cola → Cola.

**Cómo se ha leído el Excel**
- *Combo*: otras cartas de la misma criatura. *Cadena*: un aliado juega una carta del mismo elemento.
- *Familias*: Embestida, Molinillo, Tuerca, Antena y Anémona se buscan por nombre.
- *Salta a…*: ese blanco no se elige si hay otro.
- «Ataca en defensa» (1): ya la han golpeado en la ronda.
- «2 acumulaciones de Moral+» (38): Animado durante 4 rondas.
- «Mech» (106) no existe en el juego y se ignora.
- El robo de vida cura solo la vida quitada, no el escudo. Los reflejos cuentan el golpe entero.

La vida de casi todos los rivales de la campaña se ha reajustado a estas cartas con los bots de `crates/campana`.

| N.º | Nombre en el Excel | Carta | Elemento y hueco |
|---|---|---|---|
| 1 | Balloon Pop (Balloon) | Reventón de Globo | Aire · Lomo |
| 2 | Heart Break (Cupid) | Nube Rompecorazones | Aire · Lomo |
| 3 | Ill-omened (Raven) | Alas de Mal Agüero | Aire · Lomo |
| 4 | Blackmail (Pigeon Post) | Correo con Sorpresa | Aire · Lomo |
| 5 | Patient Hunter (Kingfisher) | Planeador Cazador | Aire · Lomo |
| 6 | Triple Threat (Tri Feather) | Ráfaga de Plumas | Aire · Lomo |
| 7 | Eggbomb (Eggshell) | Cascarón Explosivo | Aire · Cabeza |
| 8 | Cockadoodledoo (Cuckoo) | Silbato de Aliento | Aire · Cabeza |
| 9 | Air Force One (Trump) | Molinillo en Bandada | Aire · Cabeza |
| 10 | Headshot (Kestrel) | Visera de Halcón | Aire · Cabeza |
| 11 | Smart Shot (Wing Horn) | Penacho Esquivo | Aire · Cabeza |
| 12 | Feather Lunge (Feather Spear) | Embestida Emplumada | Aire · Cabeza |
| 13 | Soothing Song (Doubletalk) | Nana del Abanico | Aire · Manos |
| 14 | Peace Treaty (Peace Maker) | Pluma de la Paz | Aire · Manos |
| 15 | Insectivore (Hungry Bird) | Pico Insectívoro | Aire · Manos |
| 16 | Dark Swoop (Little Owl) | Caza Aérea | Aire · Manos |
| 17 | Early Bird (Swallow) | Cometa Madrugadora | Aire · Cola |
| 18 | Sunder Armor (Feather Fan) | Abanico Remendado | Aire · Cola |
| 19 | Risky Feather (The Last One) | La Última Pluma | Aire · Cola |
| 20 | Puffy Smack (Cloud) | Nubarrón Mullido | Aire · Cola |
| 21 | Cool Breeze (Granma's Fan) | Veleta del Norte | Aire · Cola |
| 22 | All-out Shot (Post Fight) | Tornado Temerario | Aire · Cola |
| 23 | Single Combat (Ronin) | Filo Solitario | Rayo · Lomo |
| 24 | Heroic Reward (Hero) | Pararrayos Heroico | Rayo · Lomo |
| 25 | Nitro Leap (Jaguar) | Motor de Emergencia | Rayo · Lomo |
| 26 | Revenge Arrow (Risky Beast) | Última Tormenta | Rayo · Lomo |
| 27 | Woodman Power (Timber) | Blindaje de Cobre | Rayo · Lomo |
| 28 | Juggling Balls (Furball) | Descarga Triple | Rayo · Lomo |
| 29 | Branch Charge (Little Branch) | Rama Electrizada | Rayo · Cabeza |
| 30 | Ivory Stab (Imp) | Bombilla Eureka | Rayo · Cabeza |
| 31 | Merry Legion (Merry) | Bobina en Cadena | Rayo · Cabeza |
| 32 | Sugar Rush (Pocky) | Piruleta Eléctrica | Rayo · Cabeza |
| 33 | Sinister Strike (Dual Blade) | Rayos Gemelos | Rayo · Cabeza |
| 34 | Acrobatic (Arco) | Cresta Relámpago | Rayo · Cabeza |
| 35 | Nut Crack (Nut Cracker) | Taladro a Rosca | Rayo · Manos |
| 36 | Piercing Sound (Goda) | Imán Cortacorriente | Rayo · Manos |
| 37 | Death Mark (Axie Kiss) | Sentencia Estática | Rayo · Manos |
| 38 | Self Rally (Confident) | Puño en Alto | Rayo · Manos |
| 39 | Luna Absorb (Cottontail) | Luna de Bolsillo | Rayo · Cola |
| 40 | Night Steal (Rice) | Enchufe Ladrón | Rayo · Cola |
| 41 | Rampant Howl (Shiba) | Aullido Magnético | Rayo · Cola |
| 42 | Hare Dagger (Hare) | Chispa Madrugadora | Rayo · Cola |
| 43 | Nut Throw (Nut Cracker) | Tuerca Voladora | Rayo · Cola |
| 44 | Gerbil Jump (Gerbil) | Ruedecilla Saltarina | Rayo · Cola |
| 45 | Sticky Goo (Snail Shell) | Capullo Pegajoso | Insecto · Lomo |
| 46 | Barb Strike (Garish Worm) | Púas de Oruga | Insecto · Lomo |
| 47 | Bug Noise (Buzz Buzz) | Zumbido Molesto | Insecto · Lomo |
| 48 | Bug Splat (Sandal) | Matamoscas | Insecto · Lomo |
| 49 | Scarab Curse (Scarab) | Mal de Mariquita | Insecto · Lomo |
| 50 | Buzzing Wind (Spiky Wing) | Alas de Vitral | Insecto · Lomo |
| 51 | Mystic Rush (Lagging) | Baba Lenta | Insecto · Cabeza |
| 52 | Grub Surprise (Caterpillars) | Orugas Sorpresa | Insecto · Cabeza |
| 53 | Bug Signal (Antenna) | Antenas en Sintonía | Insecto · Cabeza |
| 54 | Third Glance (Parasite) | Mirada Compuesta | Insecto · Cabeza |
| 55 | Dull Grip (Pliers) | Tenaza Abrescudos | Insecto · Cabeza |
| 56 | Disguise (Leaf Bug) | Disfraz de Hoja | Insecto · Cabeza |
| 57 | Blood Taste (Mosquito) | Enjambre Sediento | Insecto · Manos |
| 58 | Sunder Claw (Pincer) | Fauces Rateras | Insecto · Manos |
| 59 | Terror Chomp (Cute Bunny) | Guadañas del Terror | Insecto · Manos |
| 60 | Mite Bite (Square Teeth) | Patas Inquietas | Insecto · Manos |
| 61 | Chemical Warfare (Ant) | Peste Rayada | Insecto · Cola |
| 62 | Twin Needle (Twin Tail) | Aguijones Gemelos | Insecto · Cola |
| 63 | Anesthetic Bait (Fish Snack) | Farol Cebo | Insecto · Cola |
| 64 | Numbing Lecretion (Gravel Ant) | Hilo Adormecedor | Insecto · Cola |
| 65 | Grub Explode (Pupae) | Pupa Explosiva | Insecto · Cola |
| 66 | Allergic Reaction (Thorny Caterpillar) | Reacción Alérgica | Insecto · Cola |
| 67 | Ivory Chop (Bone Sail) | Coraza Quebrada | Tierra · Lomo |
| 68 | Spike Throw (Tri Spikes) | Lluvia de Espolones | Tierra · Lomo |
| 69 | Vine Dagger (Green Thorns) | Espinas con Raíz | Tierra · Lomo |
| 70 | Bulwark (Indian Star) | Baluarte Estrellado | Tierra · Lomo |
| 71 | Slippery Shield (Red Ear) | Caparazón Compartido | Tierra · Lomo |
| 72 | Nile Strike (Croc) | Zarpazo de Duna | Tierra · Lomo |
| 73 | Poo Fling (Unko) | Montón Apestoso | Tierra · Cabeza |
| 74 | Scaly Lunge (Scaly Spear) | Embestida de Roca | Tierra · Cabeza |
| 75 | Surprise Invasion (Cerastes) | Cuernos Emboscados | Tierra · Cabeza |
| 76 | Tiny Catapult (Scaly Spoon) | Corona de Cuarzo | Tierra · Cabeza |
| 77 | Disarm (Incisor) | Colmillo de Fósil | Tierra · Cabeza |
| 78 | Overgrow Keratin (Bumpy) | Casco de Pizarra | Tierra · Cabeza |
| 79 | Sneaky Raid (Toothless Bite) | Túnel Subterráneo | Tierra · Manos |
| 80 | Kotaro Bite (Kotaro) | Guantes de Gravilla | Tierra · Manos |
| 81 | Why So Serious (Razor Bite) | Trituradora Sedienta | Tierra · Manos |
| 82 | Chomp (Tiny Turtle) | Martillo de Cantera | Tierra · Manos |
| 83 | Critical Escape (Wall Gecko) | Cortina de Polvo | Tierra · Cola |
| 84 | Scale Dart (Iguana) | Avalancha Codiciosa | Tierra · Cola |
| 85 | Tiny Swing (Tiny Dino) | Maza Paciente | Tierra · Cola |
| 86 | Jar Barrage (Snake Jar) | Vasija Blindada | Tierra · Cola |
| 87 | Venom Spray (Gila) | Cola de Escorpión | Tierra · Cola |
| 88 | Venom Bite (Grass Snake) | Pedrada Ponzoñosa | Tierra · Cola |
| 89 | Turnip Rocket (Turnip) | Nabo Cohete | Planta · Lomo |
| 90 | Shroom's Grace (Shiitake) | Setas Curativas | Planta · Lomo |
| 91 | Cleanse Scent (Bidens) | Lianas Purificantes | Planta · Lomo |
| 92 | Aqua Stock (Watering Can) | Regadera Generosa | Planta · Lomo |
| 93 | Refresh (Mint) | Manto de Menta | Planta · Lomo |
| 94 | October Treat (Pumpkin) | Corteza Dura | Planta · Lomo |
| 95 | Bamboo Clan (Bamboo Shoot) | Bosque de Bambú | Planta · Cabeza |
| 96 | Wooden Stab (Beech) | Piña Testaruda | Planta · Cabeza |
| 97 | Healing Aroma (Rose Bud) | Aroma Curativo | Planta · Cabeza |
| 98 | Sweet Party (Strawberry Shortcake) | Fresón Festivo | Planta · Cabeza |
| 99 | Prickly Trap (Cactus) | Espina Paciente | Planta · Cabeza |
| 100 | Seed Bullet (Watermelon) | Semillero Certero | Planta · Cabeza |
| 101 | Vegetal Bite (Serious) | Enredadera Ladrona | Planta · Manos |
| 102 | Drain Bite (Zigzag) | Raíz Hambrienta | Planta · Manos |
| 103 | Vegan Diet (Herbivore) | Mordisco Herbívoro | Planta · Manos |
| 104 | Forest Spirit (Silence Whisper) | Caldo de Calabaza | Planta · Manos |
| 105 | Carrot Hammer (Carrot) | Brote Energético | Planta · Cola |
| 106 | Cattail Slap (Cattail) | Latigazo de Espadaña | Planta · Cola |
| 107 | Leek Leak (Hatsune) | Puerro Cegador | Planta · Cola |
| 108 | Gas Unleash (Yam) | Polen Tóxico | Planta · Cola |
| 109 | Aqua Deflect (Potato Leaf) | Tronco Impermeable | Planta · Cola |
| 110 | Spicy Surprise (Hot Butt) | Hiedra Amordazante | Planta · Cola |
| 111 | Shelter (Hermit) | Refugio de Conchas | Agua · Lomo |
| 112 | Scale Dart (Blue Moon) | Diluvio Final | Agua · Lomo |
| 113 | Swift Escape (Goldfish) | Escape Acuático | Agua · Lomo |
| 114 | Shipwreck (Sponge) | Fuente Quebrada | Agua · Lomo |
| 115 | Aqua Vitality (Anemone) | Jardín de Anémonas | Agua · Lomo |
| 116 | Spinal Tap (Perch) | Aletas Espinosas | Agua · Lomo |
| 117 | Shell Jab (Babylonia) | Caracola al Acecho | Agua · Cabeza |
| 118 | Deep Sea Gore (Teal Shell) | Surtidor Protector | Agua · Cabeza |
| 119 | Clam Slash (Clamshell) | Colmillo Abisal | Agua · Cabeza |
| 120 | Aquaponics (Anemone) | Corona de Anémona | Agua · Cabeza |
| 121 | Hero's Bane (Oranda) | Ola Definitiva | Agua · Cabeza |
| 122 | Star Shuriken (Shoal Star) | Estrella Fugaz de Mar | Agua · Cabeza |
| 123 | Angry Lam (Lam) | Burbuja Furiosa | Agua · Manos |
| 124 | Swallow (Catfish) | Succión Hidráulica | Agua · Manos |
| 125 | Fish Hook (Risky Fish) | Anzuelo de Corriente | Agua · Manos |
| 126 | Crimson Water (Piranha) | Garras de Piraña | Agua · Manos |
| 127 | Upstream Swim (Koi) | Remo a Contracorriente | Agua · Cola |
| 128 | Tail Slap (Nimo) | Coletazo de Corriente | Agua · Cola |
| 129 | Black Bubble (Tadpole) | Tinta Maldita | Agua · Cola |
| 130 | Water Sphere (Ranchu) | Esfera Glacial | Agua · Cola |
| 131 | Flanking Smack (Navaga) | Torbellino Súbito | Agua · Cola |
| 132 | Chasing Shell (Shrimp) | Ancla Lejana | Agua · Cola |

## La granja

Es el centro del juego. Cada jugador tiene la suya en su PC (`granja.json`). Reglas en `crates/granja` (`lib.rs`: dinosaurios y genes; `economia.rs`: trabajos, monedas, misiones).

- **Al empezar:** 20 dinosaurios puros de cada elemento (120), mitad machos y mitad hembras, con todas las variantes de cada pieza repartidas al azar. Las granjas antiguas se completan hasta 20 sin perder a nadie, y si no tienen las variantes 5 y 6 reciben una vez una pareja por elemento que las lleva.
- **Genes:** cuerpo, cuatro piezas y núcleo. Cada uno tiene un gen visible y otro oculto. Cada progenitor pasa uno de cada: el visible el 60 % de las veces. En las piezas hay un 7 % de mutación.
- **Comida:** da cariño (doble si es la de su elemento) y hace crecer. Lo último que coma sube al 80 % la probabilidad de pasar los genes de ese elemento.
- **Criar:** macho y hembra adultos con 3 de cariño, que no sean familia directa ni estén trabajando. El huevo se abre tras 2 peleas, o antes con el Nido templado.
- **Pelear:** tres de la granja forman el equipo para bots, mismo PC y red. El Taller libre permite cualquier combinación.
- **Campaña y Modo Retales:** se elige entre los propios y el equipo de la historia. Con los propios se empieza con 60 de vida extra, se puede traer a otro desde el mapa y en la historia cada derrota suma 15 de vida. Un equipo de puros al azar pierde de 3 a 7 veces por sala, parecido al de la historia.

### Trabajo

Cuatro plazas por puesto. Un dinosaurio del elemento del puesto rinde 1,5; el evento del día dobla un puesto. Se acumula con el juego cerrado, hasta 8 horas.

| Puesto | Elemento | Da | Por hora con cuatro de su elemento |
|---|---|---|---|
| Mina de ámbar | Tierra | Ámbar | 3,6 |
| Dinamo | Rayo | Energía | 18 |
| Playa de conchas | Agua | Conchas | 180 |
| Nido templado | Aire | Calor para los huevos | 18 |
| Colmena | Insecto | Experiencia | 72 |
| Huerto | Planta | Comida | 18 |

### Monedas y progreso

Todo se gana jugando: no hay dinero real.

- **Energía:** 20, y un punto cada 6 minutos. Una pelea gasta 1. Sin energía se puede pelear, con la mitad de recompensa.
- **Conchas y ámbar:** de peleas, trabajo, misiones y cartas. Se gastan en la Tienda: comida, energía, calor y huevos puros.
- **Misiones:** tres al día. **Eventos:** un elemento por día. **Buzón:** regalo diario y llegadas de la campaña. **Pase:** un premio por nivel, gratis. **Tabla:** récords propios.

## Interfaz

La portada sigue la imagen de referencia de la selva: el equipo sobre el círculo de piedra, madera, piedra y pergamino. La escena está en `ui/src/selva.js`, los iconos en `iconos.js` y el tema en `estilo.css`. Letras: Lilita One y Nunito, incluidas en el juego.

El combate sigue la imagen del claro de selva. Arriba, un hueso con un medallón por dinosaurio en orden de turno: mientras se elige es el orden previsto por velocidad (`Vista.orden`, del motor) y durante la ronda, el real. Aro claro, los tuyos; aro rojizo, los del rival. Cada dinosaurio pisa una peana con su vida en arco (verde o roja), el escudo en azul por fuera y las barras de last stand en segmentos; el número de la peana es el de su medallón. Abajo, las brasas son la energía, la mano es un abanico de lápidas y el huevo resuelve la ronda. Las piezas están en `ui/src/reliquias.js` y el escenario, que es el de serie, en `ui/src/claro.js`.

Los cuerpos (`ui/src/especies.js`) llevan colores vivos, volumen con brillo y un rasgo por especie: caparazón con púas y ceño (Tierra), gola (Rayo), aletas (Agua), alas de plumas y pico (Aire), abanicos (Insecto) y púas de estegosaurio (Planta).

Los ataques se dibujan en un lienzo (`ui/src/ataques.js`). Los de distancia cambian con el elemento: pedrusco, relámpago, chorro, cuchillas de viento, enjambre u hojas. Los de cuerpo a cuerpo, con la parte: cabezazo, tres zarpazos, rueda de púas o coletazo. El impacto lo remata cada elemento a su manera. El crítico oscurece la escena, rotula «¡CRÍTICO!» y tiene sonido propio (`critazo`, en `sintetizador.js`).
