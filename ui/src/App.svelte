<script>
  import { onMount, tick } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { ACCIONES, ERRORES, ESTADOS, TIPOS, aplicar, cargarEquipos, contar, final, guardarEquipos, semilla } from './juego.js'
  import { leerEscenario } from './acabados.js'
  import Campana from './Campana.svelte'
  import Escenario from './Escenario.svelte'
  import { DEFS } from './especies.js'
  import { G, avisar, miEquipo, pedir, refrescar } from './granja.svelte.js'
  import { I } from './iconos.js'
  import { SELVA } from './selva.js'
  import { musica, sonar } from './sonido.svelte.js'
  import Arena from './Arena.svelte'
  import Botin from './Botin.svelte'
  import Crianza from './Crianza.svelte'
  import Dinos from './Dinos.svelte'
  import Ficha from './Ficha.svelte'
  import Guia from './Guia.svelte'
  import Hoja from './Hoja.svelte'
  import Inicio from './Inicio.svelte'
  import Inventario from './Inventario.svelte'
  import Mazos from './Mazos.svelte'
  import Paneles from './Paneles.svelte'
  import Paseo from './Paseo.svelte'
  import Recursos from './Recursos.svelte'
  import { BRASA, HUEVO, IC, LOSA } from './reliquias.js'
  import Trabajo from './Trabajo.svelte'
  import Mano from './Mano.svelte'

  let cat = $state(null)
  let premios = $state([]) // acabados ganados en la campaña
  const ganar = (xs) => { const n = xs.filter((x) => !premios.includes(x)); if (n.length) premios = [...premios, ...n] }
  let retales = $state(false) // si el mapa abierto es el del Modo Retales
  let escenario = $state(leerEscenario())
  let equipos = $state([])
  let modo = $state('') // '' = portada; pantallas: ver TITULOS; peleas: 'campana', 'bot', 'simulacion', 'local' (mismo PC) o 'red'
  let hoja = $state('') // ventana abierta sobre la pantalla
  let llega = $state(0) // dinosaurio con el que se abre Dinos o Crianza
  let origen = $state('') // de dónde salió la pelea
  let libre = $state(localStorage.getItem('remiendos.libre') === '1') // pelear con el equipo del Taller libre
  let rivalFijo = $state(false)
  let bot = $state('Oficial')
  let botPropio = $state('Oficial')
  let nombres = $state(['Tu equipo', 'Rival'])
  let vista = $state(null)
  let criaturas = $state([])
  let plan = $state([])
  let mira = $state(null) // carta que se está mirando: enseña a quién le sienta bien o mal
  let detalle = $state(null) // [lado, puesto] del dinosaurio cuya ficha está abierta
  let registro = $state([])
  let escena = $state(null)
  let ocupado = $state(false)
  let animando = $state(false)
  let error = $state('')
  let resumen = $state(null)
  let botin = $state(null) // recompensa de la última pelea
  let ritmo = $state(350)
  let partida = $state(0) // invalida animaciones de una partida abandonada

  // Mismo PC
  let tapa = $state(null) // lado al que hay que pasar el ordenador
  let planes = []
  // Red
  let sala = $state('')
  let enviado = $state(false)
  let rivalListo = $state(false)
  let revancha = $state('') // '', 'mia' o 'rival'
  let conexion = $state('')
  let limite = $state(0)
  let cuenta = $state(0)

  const azar = async (l) => { equipos[l] = await invoke('equipo_al_azar', { semilla: semilla() }) }

  // Botón atrás de Android: cierra lo que haya abierto. En mitad de una pelea no hace nada, para no perderla sin querer.
  window.atras = () => { if (detalle) detalle = null; else if (hoja) hoja = ''; else if (!modo) return false; else if (enMenu) salir(); return true }

  onMount(() => {
    const baja = listen('red', ({ payload }) => alRecibir(payload).catch((e) => (error = String(e))))
    intentar(async () => {
      const c = await invoke('catalogo')
      TIPOS.lista = c.tipos; TIPOS.barras = c.barras; ESTADOS.splice(0, Infinity, ...c.estados)
      const ids = new Set([...c.cartas, ...c.nucleos].map((x) => x.id))
      const previos = cargarEquipos()
      const valido = previos?.length === 2 && previos.flat().every((d) => [...d.piezas, d.nucleo].every((x) => ids.has(x)))
      if (valido) equipos = previos
      else { await azar(0); await azar(1) }
      for (const retales of [false, true]) ganar((await invoke('campana_estado', { retales }))?.progreso.premios ?? [])
      await refrescar()
      const antes = localStorage.getItem('remiendos.nombre') // nombre que se usaba en red antes de tener perfil
      if (antes && G.e?.granja.jugador === 'Entrenador') { await pedir('Jugador', { nombre: antes }); localStorage.removeItem('remiendos.nombre') }
      cat = c
    })
    return () => baja.then((f) => f())
  })
  $effect(() => { if (cat) guardarEquipos(equipos) })
  $effect(() => localStorage.setItem('remiendos.libre', libre ? '1' : '0'))
  // La energía y los puestos avanzan solos mientras se mira el menú.
  $effect(() => { if (cat && enMenu) { const t = setInterval(refrescar, 60000); return () => clearInterval(t) } })
  const equipo = $derived(!G.e ? [] : libre ? equipos[0] : miEquipo())

  const TITULOS = { mapa: 'Aventura', arena: 'Arena', dinos: 'Mis dinos', trabajo: 'Trabajo', crianza: 'Crianza', mazos: 'Mazos', inventario: 'Inventario' }
  const ir = (a, id = 0) => { llega = id; error = ''; hoja = ''; if (a === 'aventura') abrirCampana(false); else modo = a }

  async function intentar(f) {
    error = ''
    ocupado = true
    try { await f() } catch (e) { error = ERRORES[e] ?? String(e) } finally { ocupado = false }
  }

  function abrir(v, nuevoModo, quienes = ['Tu equipo', 'Rival']) {
    partida++
    if (enMenu) origen = modo
    hoja = ''; botin = null
    modo = nuevoModo
    nombres = quienes
    vista = v
    frente = v.frente ?? [0, 0]
    criaturas = structuredClone(v.criaturas)
    plan = []; planes = []; registro = []
    tapa = null; animando = false; enviado = false; rivalListo = false; revancha = ''; conexion = ''; error = ''
  }
  function salir() {
    if (enMenu) { modo = ''; error = ''; return }
    if (modo === 'red') { invoke('red_salir'); sala = '' }
    partida++
    modo = modo === 'campana' ? 'mapa' : origen
    tapa = null; animando = false; detalle = null
    refrescar()
  }

  /** Muestra lo ocurrido y deja la mesa como dice `despues`. Devuelve false si se abandonó la partida. */
  async function animar(eventos, despues) {
    const mia = partida
    animando = true
    plan = []
    if (vista) vista.mano = []
    await tick()
    for (const e of eventos) {
      if (mia !== partida) return false
      const texto = contar(e, criaturas, nombres)
      if (texto) registro.push(texto)
      if (escena) await escena.mostrar(e, () => aplicar(criaturas, e), ritmo)
      else aplicar(criaturas, e)
      if (e.tipo === 'Marea') frente = e.frente
    }
    if (mia !== partida) return false
    if (despues) { vista = despues; frente = despues.frente; criaturas = structuredClone(despues.criaturas) }
    animando = false
    if (vista?.resultado && modo !== 'simulacion') sonar(modo === 'local' || vista.resultado.Gana === vista.lado ? 'victoria' : 'derrota')
    if (vista?.resultado && modo !== 'simulacion') { await refrescar(); if (mia === partida) botin = G.e.granja.ultima }
    return true
  }

  // --- Bots ---
  const combatir = () => intentar(async () => {
    const rival = rivalFijo ? $state.snapshot(equipos[1]) : await invoke('equipo_al_azar', { semilla: semilla() })
    abrir(await invoke('nueva_partida', { equipo: $state.snapshot(equipo), rival, dificultad: bot, semilla: semilla() }), 'bot')
  })
  const entrenar = () => intentar(async () => {
    const r = await invoke('simular', { equipos: $state.snapshot([equipo, equipos[1]]), bots: [botPropio, bot], semilla: semilla() })
    abrir(r.inicial, 'simulacion')
    await animar(r.eventos)
  })
  const cien = () => intentar(async () => {
    resumen = null
    resumen = await invoke('simular_lote', { equipos: $state.snapshot([equipo, equipos[1]]), bots: [botPropio, bot], partidas: 100, semilla: semilla() })
  })

  // --- Campaña ---
  let frente = $state([0, 0]) // quién va delante en cada equipo
  let avisoCampana = $state('')
  let decorado = $state('taller')
  const abrirCampana = (r) => { retales = r; avisoCampana = ''; error = ''; modo = 'mapa' }
  const combateCampana = (rival, material) => intentar(async () => {
    const v = await invoke('campana_combatir', { retales, semilla: semilla() })
    decorado = material
    abrir(v, 'campana', ['Tu equipo', rival])
  })
  const continuar = () => intentar(async () => {
    const [gano] = await invoke('campana_terminar', { semilla: semilla() })
    avisoCampana = gano ? '' : 'Os han descosido. La caja de costura os recompone: podéis cambiar de piezas o de dinosaurios y volver a intentarlo.'
    partida++
    modo = 'mapa'
    refrescar()
  })

  // --- Mismo PC ---
  const mismoPc = () => intentar(async () => {
    const v = await invoke('nueva_partida', { equipo: $state.snapshot(equipo), rival: $state.snapshot(equipos[1]), dificultad: null, semilla: semilla() })
    v.mano = []
    abrir(v, 'local', ['Jugador 1', 'Jugador 2'])
    tapa = 0
  })
  const destapar = () => intentar(async () => { vista = await invoke('turno_de', { lado: tapa }); tapa = null })
  async function confirmarLocal() {
    planes[vista.lado] = $state.snapshot(plan)
    plan = []
    vista.mano = []
    if (vista.lado === 0) return (tapa = 1)
    const r = await invoke('jugar_local', { planes })
    r.vista.mano = []
    if (await animar(r.eventos, r.vista) && !r.vista.resultado) tapa = 0
  }

  // --- Red ---
  async function alRecibir(a) {
    switch (a.tipo) {
      case 'Inicio': limite = a.limite; sala = ''; return abrir(a.vista, 'red', ['Tú', a.rival])
      case 'Reanuda': abrir(a.vista, 'red', nombres); enviado = a.enviado; return
      case 'Ronda':
        enviado = false; rivalListo = false
        return void (await animar(a.eventos, a.vista))
      case 'RivalListo': rivalListo = true; return
      case 'RivalRevancha': revancha = 'rival'; return
      case 'RivalCaido': conexion = `${nombres[1]} ha perdido la conexión. Esperando a que vuelva…`; return
      case 'RivalVuelve': conexion = ''; return
      case 'Reconectando': conexion = 'Conexión perdida. Reconectando…'; return
      case 'PlanRechazado': enviado = false; error = ERRORES[a.error] ?? a.error; return
      case 'Cerrada': sala = ''; if (modo === 'red') salir(); avisar(a.motivo, 'mal')
    }
  }
  const pedirRevancha = () => intentar(async () => { await invoke('red_revancha'); if (vista.resultado) revancha = 'mia' })

  const puedeElegir = $derived(!!vista && !vista.resultado && !animando && !enviado && tapa === null && modo !== 'simulacion' && !enMenu)
  const confirmar = () => intentar(async () => {
    if (modo === 'local') return confirmarLocal()
    const p = $state.snapshot(plan)
    if (modo === 'red') {
      enviado = true
      try { await invoke('red_plan', { plan: p }) } catch (e) { enviado = false; throw e }
      return
    }
    const r = await invoke('jugar', { plan: p })
    await animar(r.eventos, r.vista)
  })

  // Cuenta atrás en red: al llegar a cero se envía lo que haya elegido.
  $effect(() => {
    if (modo !== 'red' || !limite || !puedeElegir || conexion) return
    cuenta = limite
    const t = setInterval(() => { if (cuenta <= 11) sonar('prisa'); if (--cuenta <= 0) { clearInterval(t); confirmar() } }, 1000)
    return () => clearInterval(t)
  })

  const enMenu = $derived(!modo || Object.hasOwn(TITULOS, modo))
  // Al terminar la pelea calla la música y suena el final.
  $effect(() => musica(enMenu ? (modo === 'mapa' ? 'mapa' : 'valle') : vista?.resultado && !animando ? '' : criaturas.flat().some((c) => c.aspecto) ? 'jefe' : 'pelea'))
  const RITMOS = [[700, '½×', 'Lento'], [350, '1×', 'Normal'], [90, '4×', 'Rápido'], [0, '»', 'Instantáneo']]
  const marcha = $derived(RITMOS.find(([r]) => r === ritmo))
  const yo = $derived(vista?.lado ?? 0)
  const gastado = $derived(vista ? vista.mano.filter((k) => plan.includes(k.id)).reduce((s, k) => s + vista.criaturas[yo][k.criatura].cartas[k.hueco].coste, 0) : 0)
</script>

<svg width="0" height="0" style="position:absolute" aria-hidden="true">{@html DEFS}</svg>

<main class={{ jugando: !enMenu, portada: !modo }}>
  {#if !cat || !G.e}
    <div class="valle">{@html SELVA}</div>
    <div class="carga"><h1>Patchosaurs</h1>{#if error || G.aviso}<p class="error" role="alert">{error || G.aviso.texto}</p>{:else}<p>Despertando a los dinosaurios…</p>{/if}</div>
  {:else if enMenu}
    <div class={['valle', { lejos: modo }]}>{@html SELVA}
      {#if !modo}<button class="trio" aria-label="Cambiar el equipo" onclick={() => ir('mazos')}>{#each equipo as d, i}<span class="d{i}"><Paseo {d} espejo={i > 0} /></span>{/each}</button>{/if}
    </div>
    {#if !modo}
      <Inicio {cat} {equipo} {ir} abrir={(x) => (hoja = x)} />
      {#if sala}<p class="aviso-sala">Sala abierta en {sala}. <button onclick={() => ir('arena')}>Ver</button></p>{/if}
    {:else}
      <header class="titulo"><button class="redondo" aria-label="Volver al inicio" onclick={salir}>{@html I('volver')}</button><h1 class="letrero">{TITULOS[modo]}</h1><Recursos tienda={() => (hoja = 'tienda')} ajustes={() => (hoja = 'ajustes')} /></header>
      <div class="cuerpo">
        {#if error}<p class="error" role="alert">{error}</p>{/if}
        {#if modo === 'mapa'}
          <div class="pestanas centro"><button class="suave" aria-pressed={!retales} onclick={() => abrirCampana(false)}>El taller sin dueña</button><button class="suave" aria-pressed={retales} onclick={() => abrirCampana(true)}>Modo Retales</button></div>
          {#key retales}<Campana {cat} aviso={avisoCampana} combatir={combateCampana} {ganar} {retales} bloqueado={!!sala} />{/key}
        {:else if modo === 'arena'}<Arena {equipo} {libre} {ocupado} {intentar} {mismoPc} {combatir} {entrenar} {cien} {resumen} {ir} bind:sala bind:bot bind:botPropio bind:rivalFijo />
        {:else if modo === 'dinos'}<Dinos {cat} {premios} {ir} inicial={llega} />
        {:else if modo === 'trabajo'}<Trabajo />
        {:else if modo === 'crianza'}<Crianza {cat} {ir} inicial={llega} />
        {:else if modo === 'mazos'}<Mazos {cat} {premios} {azar} bind:equipos bind:libre />
        {:else}<Inventario {premios} bind:escenario />{/if}
      </div>
    {/if}
  {:else}
    <nav class="mandos">
      <button aria-label="Guía" title="Guía" onclick={() => (hoja = 'guia')}>{@html IC.guia}</button>
      <button aria-label="Ritmo: {marcha[2]}" title="Ritmo: {marcha[2]}" onclick={() => (ritmo = RITMOS[(RITMOS.indexOf(marcha) + 1) % 4][0])}>{marcha[1]}</button>
      <button aria-label={modo === 'campana' ? 'Volver al mapa' : 'Salir'} title={modo === 'campana' ? 'Volver al mapa' : 'Salir'} onclick={salir}>{@html IC.salir}</button>
    </nav>
    <div class="escenario">
      {#key partida}<Escenario bind:this={escena} {criaturas} {registro} {frente} {mira} previsto={animando || modo === 'simulacion' ? null : vista.orden} ver={(l, i) => (detalle = [l, i])} ganador={!animando && vista.resultado?.Gana} fondo={modo === 'campana' ? decorado : escenario} />{/key}
      {#if tapa !== null}
        <div class="tapa">
          <h2>Turno del {nombres[tapa]}</h2>
          <p>{nombres[1 - tapa]}, no mires la pantalla.</p>
          <button disabled={ocupado} onclick={destapar}>Ver mis cartas</button>
        </div>
      {/if}
      {#if vista.resultado && !animando && modo !== 'simulacion'}
        <div class={['fin', { perdida: vista.resultado === 'Empate' || (modo !== 'local' && vista.resultado.Gana !== yo) }]}>
          <h1 class="letrero">{modo === 'local' || vista.resultado === 'Empate' ? final(vista.resultado, nombres) : vista.resultado.Gana === yo ? '¡Victoria!' : 'Derrota'}</h1>
          {#if botin}<p><b>Recompensa</b> <Botin {botin} /></p>{#if !G.e.granja.energia}<small>Sin energía, la recompensa es la mitad.</small>{/if}{/if}
        </div>
      {/if}
    </div>
    {@const fin = vista.resultado && !animando}
    {@const accion = modo === 'simulacion' ? entrenar : !fin ? confirmar : modo === 'campana' ? continuar : modo === 'red' ? pedirRevancha : modo === 'local' ? mismoPc : combatir}
    {@const rotulo = modo === 'simulacion' ? 'Otra pelea' : fin ? (modo === 'campana' ? 'Continuar' : revancha === 'mia' ? 'Esperando…' : 'Revancha') : enviado ? 'Esperando…' : modo === 'local' ? 'Confirmar' : plan.length ? '¡A pelear!' : 'Pasar ronda'}
    <div class="avisos">
      {#if error || conexion}<span class="error" role="alert">{error || conexion}</span>{/if}
      {#if modo !== 'simulacion' && !fin}
        {#if modo === 'local' && tapa === null && !animando}<strong>{nombres[yo]}</strong>{/if}
        <span>Ronda {vista.ronda}</span>
        <span title="Energía y cartas del rival">Rival: {vista.energia[1 - yo]} <i class="brasita">{@html BRASA}</i> {vista.cartas_rival} cartas</span>
        {#if vista.presion}<strong class={{ prisa: vista.presion[0] === vista.presion[1] - 1 }}>Presión {vista.presion[0]}/{vista.presion[1]}</strong>{/if}
        {#if vista.viento != null}<strong class={{ prisa: vista.viento }}>{vista.viento ? 'Viento en contra: primero los lentos' : 'Viento a favor'}</strong>{/if}
        {#if vista.calma != null}<strong class={{ prisa: !vista.calma }}>{vista.calma ? 'Calma intacta' : 'Calma rota: ¡ataca!'}</strong>{/if}
        {#if vista.nudos}<strong>Haz {vista.nudos} combos distintos</strong>{/if}
        {#if modo === 'red' && rivalListo && !enviado}<span>{nombres[1]} ya está listo.</span>{/if}
        {#if modo === 'red' && limite && puedeElegir}<strong class={{ prisa: cuenta <= 10 }}>{cuenta} s</strong>{/if}
      {/if}
      {#if fin && modo === 'red' && revancha === 'rival'}<span>{nombres[1]} quiere la revancha.</span>{/if}
    </div>
    {#if modo !== 'simulacion' && !vista.resultado}
      <div class="fogon" role="img" aria-label="Energía {vista.energia[yo] - gastado} de {vista.energia[yo]}" title="Energía">
        <div class={['brasas', { muchas: vista.energia[yo] > 5 }]}>{#each { length: vista.energia[yo] } as _, k}<span class={{ usada: k >= vista.energia[yo] - gastado }}>{@html BRASA}</span>{/each}</div>
        {@html LOSA}<b>{vista.energia[yo] - gastado}/{vista.energia[yo]}</b>
      </div>
    {/if}
    <button class={['nido', { listo: plan.length || fin }]} data-suena={fin ? undefined : 'confirmar'} disabled={ocupado || (modo === 'simulacion' ? animando : fin ? revancha === 'mia' : !puedeElegir)} onclick={accion}>
      <span class="huevo">{@html HUEVO}</span>{@html LOSA}<b>{rotulo}</b>
    </button>
    {#if modo !== 'simulacion' && !vista.resultado}
      <Mano {vista} bind:plan bind:error bind:mira bloqueada={ocupado || !puedeElegir} />
    {/if}
  {/if}
  {#if hoja === 'guia'}<Guia cerrar={() => (hoja = '')} />{:else if hoja}{#key hoja}<Paneles cual={hoja} cerrar={() => (hoja = '')} guia={() => (hoja = 'guia')} />{/key}{/if}
  {#if detalle && vista && !enMenu}{@const c = criaturas[detalle[0]][detalle[1]]}
    <Hoja titulo={c.nombre} cerrar={() => (detalle = null)}>
      <p><b>{c.barras ? `Last stand: ${c.barras} ${c.barras === 1 ? 'barra' : 'barras'}` : `Vida ${c.vida} de ${c.vida_max}`}</b>{c.escudo ? ` · Escudo ${c.escudo}` : ''}</p>
      <Ficha cuerpo={c.cuerpo} ahora={vista.atributos[detalle[0]][detalle[1]]} />
      {#if c.estados.some((n) => n)}<p>{#each c.estados as n, k}{#if n}<span class={['estado', { malo: ESTADOS[k].negativo }]}><b>{ESTADOS[k].nombre} {n}</b> {ESTADOS[k].explica}</span>{/if}{/each}</p>{/if}
      <p><b>{c.nucleo.nombre}:</b> {c.nucleo.texto}</p>
      <ul>{#each c.cartas as k}<li><b>{k.nombre}</b> ({k.material}, {ACCIONES[k.accion].toLowerCase()}, coste {k.coste}): ataque {k.ataque}, escudo {k.escudo}. {k.texto}</li>{/each}</ul>
    </Hoja>
  {/if}
  {#if G.aviso && cat}<div class={['tostada', G.aviso.tipo]} role={G.aviso.tipo === 'mal' ? 'alert' : 'status'}>{G.aviso.texto} <Botin botin={G.aviso.botin} /></div>{/if}
</main>

<style>
  .estado { display: block; margin-bottom: .2rem; padding: .15rem .5rem; border-radius: 8px; border-left: 5px solid #5fae3c; background: #fffaf0; } .estado.malo { border-color: #c43f2c; }
  main { position: relative; height: 100vh; overflow: hidden; display: grid; grid-template-rows: auto 1fr; }
  /* El valle conserva la proporción del dibujo para que el equipo pise siempre el círculo. */
  .valle { position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%); width: max(100vw, 177.8vh); aspect-ratio: 1344 / 756; will-change: transform; }
  .valle > :global(svg) { display: block; width: 100%; height: 100%; } .valle.lejos > :global(svg) { filter: blur(7px) brightness(.86) saturate(.9); transform: scale(1.04); }
  .trio { position: absolute; inset: 0; background: none; border: 0; box-shadow: none; padding: 0; border-radius: 0; pointer-events: none; } .trio:active { translate: none; }
  .trio span { position: absolute; width: 22.5%; pointer-events: auto; will-change: transform; }
  .d0 { left: 20.5%; top: 39.5%; } .d1 { left: 38.7%; top: 31%; } .d2 { left: 56.8%; top: 39.5%; }
  .carga { position: relative; grid-row: 1 / -1; display: grid; place-content: center; justify-items: center; gap: .6rem; } .carga h1 { font-size: 4.5rem; -webkit-text-stroke-width: 14px; } .carga p { margin: 0; font: 400 1.4rem var(--titular); color: #fff; -webkit-text-stroke: 5px var(--tinta); paint-order: stroke fill; } .carga .error { color: #8f2415; -webkit-text-stroke: 0; }
  .titulo { position: relative; z-index: 3; display: flex; align-items: center; gap: 1rem; padding: 1rem 1.5rem .7rem; } .titulo h1 { margin-right: auto; }
  .cuerpo { position: relative; z-index: 2; overflow-y: auto; padding: .7rem 1.5rem 1.6rem; } .cuerpo > :global(*) { max-width: 1320px; margin-inline: auto; } .cuerpo > .error { margin-bottom: .8rem; } .centro { justify-content: center; }
  .aviso-sala { position: absolute; z-index: 4; left: 50%; top: 17.2rem; transform: translateX(-50%); margin: 0; padding: .4rem .9rem; border-radius: 12px; border: 3px solid var(--tinta); background: var(--tela); font-weight: 800; }
  .tostada { position: fixed; z-index: 60; left: 50%; top: 5.1rem; transform: translateX(-50%); display: flex; align-items: center; gap: .8rem; max-width: 90vw; padding: .5rem 1.3rem; border: 3px solid var(--tinta); border-radius: 16px; background: linear-gradient(#e6f8c4, #b9e07f); box-shadow: 0 5px 0 #0003; font: 400 1.15rem var(--titular); animation: caer .25s ease-out; pointer-events: none; } .tostada.mal { background: linear-gradient(#ffe1d6, #f7ae98); }
  @keyframes caer { from { transform: translate(-50%, -1.5rem); opacity: 0; } }
  /* Combate: el escenario llena la ventana y lo demás flota encima. */
  main.jugando { display: block; position: relative; max-width: none; height: 100vh; padding: 0; overflow: hidden; }
  .mandos { position: absolute; right: 1rem; top: .8rem; z-index: 9; display: flex; gap: .45rem; }
  .mandos button { width: 2.9rem; height: 2.9rem; padding: .5rem; display: grid; place-items: center; border-radius: 12px; color: #f3ead2; font-size: 1.05rem; -webkit-text-stroke: 0; background: linear-gradient(#8f8a78, #57544a); box-shadow: inset 0 2px 0 #ffffff55, 0 3px 0 #0005; } .mandos :global(svg) { width: 100%; }
  .escenario { position: absolute; inset: 0; }
  .avisos { position: absolute; left: 50%; top: min(8.6rem, 17.5vh); transform: translateX(-50%); z-index: 8; display: flex; flex-wrap: wrap; justify-content: center; gap: .35rem; width: 60%; pointer-events: none; }
  .avisos > span:not(.error), .avisos > strong { display: flex; align-items: center; gap: .3rem; padding: .1rem .8rem; border: 2.5px solid var(--tinta); border-radius: 99px; background: #f1e4c2; font-weight: 800; font-size: .92rem; } .avisos .error { order: 1; } .brasita { width: .9rem; } .brasita :global(svg) { display: block; }
  .fogon, .nido { position: absolute; bottom: .6rem; z-index: 9; width: clamp(9.5rem, 15vw, 13.5rem); } .fogon { left: 1.2rem; } .nido { right: 1.2rem; }
  .fogon > :global(svg), .nido > :global(svg) { display: block; width: 100%; height: 5.2rem; } .fogon > b, .nido > b { position: absolute; left: 0; right: 0; bottom: .55rem; text-align: center; font: 400 1.35rem/1 var(--titular); color: #fff; -webkit-text-stroke: 5px var(--tinta); paint-order: stroke fill; }
  .brasas { position: relative; z-index: 1; display: flex; flex-wrap: wrap; justify-content: center; margin: 0 .4rem -1.9rem; } .brasas span { width: 2.9rem; margin: 0 -.12rem; filter: drop-shadow(0 0 7px #ff9a2ecc); transition: filter .2s, opacity .2s, transform .2s; } .brasas.muchas span { width: 2.05rem; margin-bottom: -.25rem; } .brasas :global(svg) { display: block; width: 100%; }
  .brasas .usada { filter: grayscale(.9) brightness(.6); opacity: .75; transform: scale(.82); }
  .nido { padding: 0; border: 0; background: none; box-shadow: none; } .nido:hover:not(:disabled) { filter: brightness(1.08); } .nido:disabled { opacity: 1; filter: saturate(.55) brightness(.8); }
  .huevo { position: relative; z-index: 1; display: block; width: 58%; margin: 0 auto -2.1rem; transform-origin: 50% 95%; } .huevo :global(svg) { display: block; width: 100%; filter: drop-shadow(0 0 5px #ffe49a); } .huevo :global(.grieta) { opacity: 0; transition: opacity .2s; }
  .nido.listo:not(:disabled) .huevo { animation: latir 1.5s ease-in-out infinite; } .nido.listo .huevo :global(svg) { filter: drop-shadow(0 0 13px #ffc23c); } .nido.listo .huevo :global(.grieta) { opacity: 1; }
  @keyframes latir { 0%, 60%, 100% { transform: none; } 70% { transform: rotate(-5deg); } 80% { transform: rotate(5deg); } 90% { transform: rotate(-3deg); } }
  .jugando :global(.mano) { position: absolute; left: clamp(11.2rem, calc(15vw + 1.6rem), 15.6rem); right: clamp(11.2rem, calc(15vw + 1.6rem), 15.6rem); bottom: 1rem; z-index: 9; }
  .fin { position: absolute; left: 50%; top: 25%; transform: translateX(-50%); z-index: 12; display: grid; justify-items: center; background: var(--pergamino); border: 6px solid #8a5430; border-radius: 22px; box-shadow: 0 0 0 3px var(--tinta), 0 10px 0 #0004; padding: 0 2rem 1rem; min-width: 22rem; animation: brotar .3s ease-out; } .fin h1 { margin-top: -1.6rem; background: linear-gradient(#93d452, #4e9f36); white-space: nowrap; } .fin.perdida h1 { background: linear-gradient(#a99b89, #7d7266); } .fin p { margin: .8rem 0 0; display: flex; gap: .8rem; align-items: center; font-size: 1.15rem; }
  @keyframes brotar { from { transform: translateX(-50%) scale(.7); opacity: 0; } }
  .tapa { position: absolute; inset: 0; z-index: 20; display: grid; place-content: center; justify-items: center; gap: .6rem; background: #2c4a2fe6; color: #fff; }
  .tapa h2 { font-size: 1.8rem; } .tapa p { margin: 0; }
  .prisa { color: #b8301c; }
  @media (max-height: 600px) { .avisos { top: 5.6rem; } .huevo { width: 50%; } .brasas span { width: 2.5rem; } }
</style>
