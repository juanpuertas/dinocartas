<script>
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { semilla } from './juego.js'
  import { ACABADOS } from './acabados.js'
  import Dino from './Dino.svelte'
  import Taller from './Taller.svelte'
  import Carta from './Carta.svelte'
  import Selector from './Selector.svelte'
  import { PUESTOS, miEquipo } from './granja.svelte.js'
  let { cat, aviso, combatir, ganar, retales = false, bloqueado = false } = $props()

  let e = $state(null) // lo que devuelve campana_estado
  let cargado = $state(false)
  let ocupado = $state(false)
  let error = $state('')
  let relato = $state('')
  let equipo = $state(null) // copia en edición
  let reiniciar = $state(false)
  let propios = $state(true) // empezar con los dinosaurios de la granja
  let trae = $state(-1)

  const TIPOS = { Combate: ['⚔', 'Combate'], Elite: ['★', 'Élite'], Evento: ['?', 'Suceso'], Taller: ['✚', 'Banco de trabajo'], Jefe: ['♛', 'Jefe'] }
  const FINALES = { final_hilo: 'El último hilo', final_raiz: 'El jardín del taller', final_cuerda: 'Un día más de cuerda' }
  const p = $derived(e?.progreso)
  $effect(() => { if (p) ganar(p.premios) })
  let ayuda = $state({ niveles: [], retales: [] })
  let nivel = $state(0)
  const retal = (id) => ayuda.retales.find((r) => 'retal:' + r.id === id)
  const HILOS = 3
  const ganado = $derived(p?.superada && !retales && ['porcelana', 'laton', 'musgo', 'origami', 'vitral', 'luciernaga'][p.sala])
  const DE_FINAL = { final_hilo: 'hilo_de_oro', final_raiz: 'jardin', final_cuerda: 'relojeria' }
  const final = $derived(p?.decisiones.findLast((d) => FINALES[d]) ?? 'final_hilo')
  const puede = (o) => !o.requiere.length || o.requiere.some((d) => p.decisiones.includes(d))
  const mios = $derived(p && { cartas: cat.cartas.filter((c) => p.piezas.includes(c.id)), nucleos: cat.nucleos.filter((n) => p.piezas.includes(n.id)) })
  const pieza = (id) => cat.cartas.find((c) => c.id === id) ?? cat.nucleos.find((n) => n.id === id)

  async function pedir(orden, args, leer = (r) => r) {
    error = ''; relato = ''; ocupado = true
    try { e = leer(await invoke(orden, { retales, ...args })) } catch (x) { error = String(x) } finally { ocupado = false; cargado = true }
  }
  onMount(async () => { ayuda = await invoke('campana_ayuda') })
  onMount(() => pedir('campana_estado', {}))
  const nueva = () => { reiniciar = false; pedir('campana_nueva', { nivel, propios, semilla: semilla() }) }
  const decidir = async (indice) => {
    let texto = ''
    await pedir('campana_decidir', { indice, semilla: semilla() }, ([t, x]) => ((texto = t), x))
    relato = texto
  }
  const guardarEquipo = async () => { await pedir('campana_equipar', { equipo: $state.snapshot(equipo) }); if (!error) equipo = null }

  const X = (i) => 4 + (i * 92) / (p.mapa.length - 1)
  const Y = (i, c) => (100 * (c + 1)) / (p.mapa[i].length + 1)
</script>

{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if aviso && !relato}<p class="aviso">{aviso}</p>{/if}

{#snippet elegirNivel()}
  <div class="quienes" role="group" aria-label="Con quién juegas">
    <button class="suave" aria-pressed={propios} onclick={() => (propios = true)}>Con mis dinosaurios<span class="tres">{#each miEquipo() as d}<Dino {...d} />{/each}</span><small>{retales ? 'Tu equipo de la granja, con 60 de vida extra. Puedes traer a otros por el camino.' : 'Tu equipo de la granja, con 60 de vida extra. Puedes traer a otros por el camino y cada derrota os hace más fuertes.'}</small></button>
    <button class="suave" aria-pressed={!propios} onclick={() => (propios = false)}>{retales ? 'Con tres al azar' : 'Con el equipo de la historia'}<small>{retales ? 'Te tocan dinosaurios sorpresa.' : 'Los tres Patchosaurs del taller, con sus piezas de siempre.'}</small></button>
  </div>
  {#if !retales}
    <label class="nivel">Dificultad <select bind:value={nivel}><option value={0}>0 · Normal</option>{#each ayuda.niveles as _, i}<option value={i + 1}>{i + 1}</option>{/each}</select></label>
    {#if nivel}<ul class="reglas">{#each ayuda.niveles.slice(0, nivel) as t}<li>{t}</li>{/each}</ul>{#if nivel >= 5}<p>Completar la historia desde el nivel 5 da el acabado Medianoche.</p>{/if}{/if}
  {/if}
{/snippet}

{#if !cargado}
  <p>Abriendo la puerta del taller…</p>
{:else if !e}
  <section class="panel">
    {#if retales}
      <h2>Modo Retales</h2>
      <p>Un viaje corto con rivales de todas las salas. Después de cada victoria eliges una mejora que dura hasta el final.</p>
      <p>A la tercera derrota se acaba el viaje. Completar uno da el acabado Retales.</p>
      {@render elegirNivel()}
    {:else}
      <h2>El taller sin dueña</h2>
      <p>La Relojera ha desaparecido y los Patchosaurs se están descosiendo. Alguien tiene que ir a buscarla.</p>
      {@render elegirNivel()}
    {/if}
    <button class="grande" disabled={ocupado} onclick={nueva}>Empezar</button>
  </section>
{:else if equipo}
  <Taller cat={mios} titulo="Tu equipo de campaña" premios={p.premios} bind:equipo />
  <div class="fila"><button disabled={ocupado} onclick={guardarEquipo}>Guardar equipo</button><button class="suave" onclick={() => (equipo = null)}>Cancelar</button></div>
{:else}
  <section class="mapa" style="background:color-mix(in oklab, var(--{e.material}) 48%, #8a6a48)" aria-label="Mapa de {e.sala}">
    <h2>{retales ? e.sala : `${e.numero}. ${e.sala}`}{p.nivel ? ` · Dificultad ${p.nivel}` : ''}{retales ? ` · Hilos: ${HILOS - p.derrotas} de ${HILOS}` : ''}</h2>
    <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
      {#each p.mapa as fila, i}{#each fila as n, c}{#each n.sigue as s}
        <line x1={X(i)} y1={Y(i, c)} x2={X(i + 1)} y2={Y(i + 1, s)} class={{ hecho: p.camino[i] === c && p.camino[i + 1] === s }} />
      {/each}{/each}{/each}
    </svg>
    {#each p.mapa as fila, i}{#each fila as n, c}
      <button class={['nodo', n.tipo, { hecho: p.camino[i] === c, abierto: i === p.camino.length && e.opciones.includes(c) }]}
        style="left:{X(i)}%;top:{Y(i, c)}%" title={TIPOS[n.tipo][1]} aria-label="{TIPOS[n.tipo][1]}, piso {i + 1}"
        disabled={ocupado || i !== p.camino.length || !e.opciones.includes(c)} onclick={() => pedir('campana_entrar', { columna: c })}>{TIPOS[n.tipo][0]}</button>
    {/each}{/each}
  </section>
  <p class="leyenda">{#each Object.values(TIPOS) as [s, n]}<span><b>{s}</b> {n}</span>{/each}</p>

  <div class="abajo">
    <section class="panel">
      {#if relato}<p class="relato">{relato}</p>{/if}
      {#if p.pendiente === 'Combate'}
        <h2>{e.encuentro.nombre}</h2>
        <p>{e.encuentro.texto}</p>
        <div class="fila rivales">{#each e.encuentro.equipo as d, i}<div><Dino cuerpo={d.cuerpo} piezas={d.piezas} nucleo={d.nucleo} aspecto={i ? '' : e.encuentro.aspecto} espejo /><small>{d.nombre}</small></div>{/each}</div>
        <button class="grande" disabled={ocupado || bloqueado} onclick={() => combatir(e.encuentro.nombre, e.material)}>Combatir</button>
      {:else if e.suceso}
        <h2>{e.suceso.titulo}</h2>
        <p>{e.suceso.texto}</p>
        <div class="fila">{#each e.suceso.opciones as o, i}<button class="suave" disabled={ocupado || !puede(o)} onclick={() => decidir(i)}>{puede(o) ? o.texto : 'Os falta haber vivido algo…'}</button>{/each}</div>
      {:else if p.pendiente === 'Taller'}
        <h2>Banco de trabajo</h2>
        <p>Hay hilo y aguja para una sola cosa.</p>
        <div class="fila">
          <button disabled={ocupado} onclick={() => pedir('campana_mejorar', { mejora: 'Curar' })}>Curar a todos</button>
          {#each p.equipo as d, i}<button class="suave" disabled={ocupado} onclick={() => pedir('campana_mejorar', { mejora: { Reforzar: i } })}>{d.nombre}: +{p.nivel >= 4 ? 40 : 60} de vida</button>{/each}
        </div>
      {:else if p.pendiente?.Premio}
        <h2>{retales ? 'Elige un premio' : 'Elige una pieza'}</h2>
        <div class="premios">
          {#each p.pendiente.Premio as id, i}
            {@const r = retal(id)}
            {@const x = pieza(id)}
            {#if r}<button class="premio retal" disabled={ocupado} onclick={() => pedir('campana_premio', { indice: i })}><b>{r.nombre}</b><small>Retal</small><span>{r.texto}</span></button>
            {:else if x?.hueco}<div class="carta-premio"><Carta c={x} pie="{x.material} · {x.hueco}" disabled={ocupado} onclick={() => pedir('campana_premio', { indice: i })} /></div>
            {:else if x}
            <button class="premio" style="--m:var(--{x.material})" disabled={ocupado} onclick={() => pedir('campana_premio', { indice: i })}>
              <b>{x.nombre}</b><small>{x.material} · Núcleo</small>
              <small>{x.texto}</small>
            </button>{/if}
          {/each}
        </div>
      {:else if p.pendiente === 'Perdido'}
        <h2>Se acabó el hilo</h2>
        <p>Llegasteis al piso {p.camino.length} de {p.mapa.length} con {p.retales.length} retales. El cajón vuelve a cerrarse.</p>
        <button disabled={ocupado} onclick={nueva}>Otro viaje</button>
      {:else if p.superada && retales}
        <h2>¡Viaje completado!</h2>
        <p><strong>Premio: acabado Retales.</strong> {e.cierre}</p>
        <button disabled={ocupado} onclick={nueva}>Otro viaje</button>
      {:else if p.superada}
        <h2>{e.siguiente ? 'Sala superada' : 'Fin de la historia'}</h2>
        <p><strong>Premio: acabado {ACABADOS[ganado][0]} y escenario «{e.sala}» para el multijugador.</strong></p>
        <p>{e.cierre} Derrotas por el camino: {p.derrotas}.</p>
        {#if e.siguiente}
          <p>Conservas tus piezas y la vida ganada.</p>
          <button disabled={ocupado} onclick={() => pedir('campana_bajar', { semilla: semilla() })}>Ir a {e.siguiente}</button>
        {:else}
          <p>Final: <strong>{FINALES[final]}</strong>, con el acabado {ACABADOS[DE_FINAL[final]][0]}. Habéis descubierto {p.finales.length} de {Object.keys(FINALES).length}.</p>
          {#if p.finales.length < 3}<p>Otras decisiones por el camino abren otros finales.</p>{/if}
          {@render elegirNivel()}
          <button disabled={ocupado} onclick={nueva}>Empezar otro viaje</button>
        {/if}
      {:else}
        {#if !p.camino.length}{#each e.intro as t}<p>{t}</p>{/each}{/if}
        <p><strong>Elige el siguiente paso en el mapa.</strong></p>
      {/if}
    </section>

    <section class="panel">
      <h2>{p.propios ? 'Tus dinosaurios' : 'Equipo de la historia'}</h2>
      {#each p.equipo as d, i}
        <div class="mio">
          <Dino cuerpo={d.cuerpo} piezas={d.piezas} nucleo={d.nucleo} skin={d.skin} />
          <div><b>{d.nombre}</b> <small>{d.cuerpo}{p.extra[i] ? ` · +${p.extra[i]} de vida` : ''}</small><div class="barra"><i style="width:{p.vida[i]}%"></i></div><small>{p.vida[i]}% de vida</small>{#if p.propios}<button class="suave chico" disabled={ocupado} onclick={() => (trae = i)}>Traer a otro</button>{/if}</div>
        </div>
      {/each}
      <p>{p.piezas.length} piezas conseguidas.</p>
      {#if p.retales?.length}<p><b>Retales:</b> {p.retales.map((x) => retal('retal:' + x)?.nombre).join(', ')}.</p>{/if}
      {#if reiniciar}{@render elegirNivel()}{/if}
      <div class="fila">
        <button class="suave" disabled={ocupado} onclick={() => (equipo = structuredClone($state.snapshot(p.equipo)))}>Cambiar piezas</button>
        {#if reiniciar}
          <button disabled={ocupado} onclick={nueva}>Sí, borrar y empezar</button><button class="suave" onclick={() => (reiniciar = false)}>No</button>
        {:else}<button class="suave" disabled={ocupado} onclick={() => (reiniciar = true)}>Empezar de nuevo</button>{/if}
      </div>
    </section>
  </div>
{/if}

{#if trae >= 0}<Selector titulo="{PUESTOS[trae]}: ¿quién viene?" cerrar={() => (trae = -1)} elegir={(d) => { pedir('campana_traer', { hueco: trae, id: d.id }); trae = -1 }} />{/if}

<style>
  p { margin: .4rem 0; }
  .error, .aviso { margin: 0 auto .8rem; } .aviso { padding: .4rem .9rem; border-radius: 12px; border: 3px solid var(--tinta); background: var(--tela); font-weight: 800; }
  .mapa { position: relative; height: 16.5rem; border: 6px solid #8a5430; border-radius: 22px; box-shadow: 0 0 0 3px var(--tinta), inset 0 0 0 3px #5b351d, 0 7px 0 2px #0003; }
  .mapa h2 { position: absolute; left: 1rem; top: .7rem; z-index: 2; color: #fff; -webkit-text-stroke: 5px var(--tinta); paint-order: stroke fill; }
  .mapa svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  line { stroke: #fff3d0; stroke-width: 3; stroke-dasharray: 5 6; vector-effect: non-scaling-stroke; }
  line.hecho { stroke: var(--tela); stroke: #ffd45e; stroke-width: 6; stroke-dasharray: none; }
  .nodo { position: absolute; transform: translate(-50%, -50%); width: 2.6rem; height: 2.6rem; padding: 0; border-radius: 50%; background: linear-gradient(#b3a694, #857969); font-size: 1.2rem; opacity: 1; filter: none; }
  .nodo:active { translate: none !important; }
  .nodo.Elite { background: #a765c4; } .nodo.Jefe { background: #d9493a; width: 3.4rem; height: 3.4rem; font-size: 1.6rem; }
  .nodo.Taller { background: #5fae3c; } .nodo.Evento { background: #4a9ccc; }
  .nodo.abierto { outline: 5px solid #ffd45e; outline-offset: 2px; animation: latir 1.2s ease-in-out infinite; }
  @keyframes latir { 50% { outline-offset: 6px; } }
  .nodo.hecho { background: #ffd45e; }
  .leyenda { display: flex; gap: 1.4rem; margin: .8rem auto; width: max-content; color: #fff; font-weight: 800; -webkit-text-stroke: 4px var(--tinta); paint-order: stroke fill; }
  .abajo { display: grid; grid-template-columns: 1fr 23rem; gap: 1rem; align-items: start; }
  .fila { display: flex; flex-wrap: wrap; gap: .5rem; margin-top: .6rem; }
  .rivales > div { width: 9rem; text-align: center; }
  .rivales { margin-bottom: .8rem; }
  .relato { border-left: 4px solid var(--Rayo); padding-left: .7rem; }
  .premios { display: grid; grid-template-columns: repeat(3, 1fr); gap: .7rem; margin-top: .6rem; }
  .carta-premio { height: 15rem; max-width: 11rem; width: 100%; margin: .4rem auto; } .grande { font-size: 1.5rem; padding: .6rem 2.4rem; } .chico { padding: .15rem .7rem; font-size: .9rem; float: right; }
  .quienes { display: grid; grid-template-columns: 1fr 1fr; gap: .8rem; margin: .8rem 0; } .quienes button { display: grid; align-content: center; justify-items: center; gap: .3rem; font-size: 1.2rem; } .quienes small { font: 700 .88rem var(--letra); } .tres { display: grid; grid-template-columns: repeat(3, 6rem); }
  .premio { display: flex; flex-direction: column; gap: .3rem; text-align: left; background: var(--tela); color: var(--tinta); border-top: .8rem solid var(--m); font: 600 .95rem var(--letra); -webkit-text-stroke: 0; }
  .retal { --m: var(--acento); } .retal span { font-size: 1rem; }
  .nivel { display: block; margin: .6rem 0; font-weight: 700; } .reglas { margin: .2rem 0 .6rem; padding-left: 1.2rem; }
  .mio { display: grid; grid-template-columns: 5.5rem 1fr; gap: .6rem; align-items: center; margin-top: .4rem; }
  .barra { height: .8rem; background: #d9bd8d; border: 2px solid var(--tinta); border-radius: 7px; overflow: hidden; margin: .2rem 0; }
  .barra i { display: block; height: 100%; background: var(--vida); border-radius: 2px; }
</style>
