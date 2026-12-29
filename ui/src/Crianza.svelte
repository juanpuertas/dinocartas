<script>
  import { invoke } from '@tauri-apps/api/core'
  import { G, adulto, buscar, enEquipo, pedir, puestoDe } from './granja.svelte.js'
  import Animal from './Animal.svelte'
  import Genes from './Genes.svelte'
  import Hoja from './Hoja.svelte'
  import Selector from './Selector.svelte'
  let { cat, ir, inicial = 0 } = $props()
  const g = $derived(G.e.granja)
  // svelte-ignore state_referenced_locally
  const primero = buscar(inicial)
  let ids = $state([primero?.sexo === 'Macho' ? primero.id : 0, primero?.sexo === 'Hembra' ? primero.id : 0])
  const pareja = $derived(ids.map(buscar))
  let abierto = $state(-1)
  let pega = $state('')
  let nacido = $state(0)
  const SEXO = ['Macho', 'Hembra']
  $effect(() => {
    // Depende también de la granja: comer o criar cambia la respuesta.
    if (G.e && ids[0] && ids[1]) invoke('granja_pareja', { padre: ids[0], madre: ids[1] }).then((x) => (pega = x ?? ''))
  })
  /** Probabilidad de cada cuerpo visible. Mismas cifras que las reglas: 60 % el visible, 80 % el del antojo. */
  const cuerpos = $derived.by(() => {
    if (!pareja[0] || !pareja[1]) return []
    const p = {}
    for (const d of pareja) {
      const [a, b] = d.genes.cuerpo
      const v = a !== b && d.antojo === a ? 80 : a !== b && d.antojo === b ? 20 : 60
      p[a] = (p[a] ?? 0) + v / 2
      p[b] = (p[b] ?? 0) + (100 - v) / 2
    }
    return Object.entries(p).sort((x, y) => y[1] - x[1])
  })
  const vale = (d) => (d.sexo !== SEXO[abierto] ? `Tiene que ser ${SEXO[abierto].toLowerCase()}` : !adulto(d) ? 'Todavía es una cría' : puestoDe(d) >= 0 ? 'Está trabajando' : d.carino < 3 ? 'Necesita 3 de cariño: dale de comer' : '')
  const color = (h, i) => (h.dino.padres ? buscar(h.dino.padres[i])?.genes.cuerpo[0] : null) ?? h.dino.genes.cuerpo[i]
  const abrir = async (indice) => { const r = await pedir('Abrir', { indice }); if (r) nacido = r.nacido }
</script>

<section class="panel cruce">
  {#each pareja as d, i}
    <div class="lado"><button class={['sitio', SEXO[i]]} onclick={() => (abierto = i)}>
      {#if d}<span class="muestra"><Animal {d} solo espejo={!!i} /></span><b>{i ? '♀' : '♂'} {d.nombre}</b>{:else}<span class="hueca">{i ? '♀' : '♂'}</span><b>{i ? 'Elegir madre' : 'Elegir padre'}</b>{/if}
    </button>{#if d}<Genes {d} {cat} />{/if}</div>
    {#if !i}
      <div class="medio">
        <span class="corazon" aria-hidden="true">♥</span>
        {#if cuerpos.length}
          <b>Cuerpo de la cría</b>
          {#each cuerpos as [m, p]}<span class="medidor"><i style="width:{p}%;background:var(--{m})"></i><em>{m} {Math.round(p)} %</em></span>{/each}
          {#if pega}<p class="pega">{pega}</p>{:else}<button class="verde" disabled={G.ocupado} onclick={() => pedir('Criar', { padre: ids[0], madre: ids[1] }, '¡Hay un huevo en el nido!')}>Criar</button>{/if}
        {:else}<p>Elige un macho y una hembra adultos con 3 de cariño. Cada uno pasa un gen de cada rasgo, y a veces hay mutaciones.</p>{/if}
      </div>
    {/if}
  {/each}
</section>

<section class="panel">
  <h2>Nido</h2>
  <div class="huevos">
    {#each { length: 6 } as _, i}{@const h = g.huevos[i]}
      <div>
        {#if h}
          <svg viewBox="0 0 60 66" class={['huevo', { listo: !h.faltan }]} style="--a:var(--{color(h, 0)});--b:var(--{color(h, 1)})" role="img" aria-label="Huevo de {color(h, 0)} y {color(h, 1)}"><path d="M30 6C44 6 52 26 52 40C52 54 42 60 30 60C18 60 8 54 8 40C8 26 16 6 30 6Z" fill="#fff6e0" stroke="#3b2618" stroke-width="3" /><circle cx="21" cy="28" r="5.5" fill="var(--a)" /><circle cx="39" cy="24" r="4" fill="var(--b)" /><circle cx="37" cy="44" r="7" fill="var(--a)" /><circle cx="19" cy="46" r="4.4" fill="var(--b)" /><path d="M17 20Q21 12 27 10" fill="none" stroke="#fff" stroke-width="3.4" stroke-linecap="round" /></svg>
          {#if h.faltan}<small>{h.faltan === 1 ? 'Falta 1 pelea' : `Faltan ${h.faltan} peleas`}</small>{:else}<button disabled={G.ocupado} onclick={() => abrir(i)}>Abrir</button>{/if}
        {:else}<span class="vacio"></span><small>Libre</small>{/if}
      </div>
    {/each}
  </div>
  <small>Los huevos se calientan con cada pelea que termines y con el Nido templado, en Trabajo.</small>
</section>

{#if abierto >= 0}<Selector titulo={abierto ? 'Elige una madre' : 'Elige un padre'} inicial={pareja[abierto]?.genes.cuerpo[0]} pega={vale} cerrar={() => (abierto = -1)} elegir={(d) => { ids[abierto] = d.id; abierto = -1 }} />{/if}
{#if nacido && buscar(nacido)}{@const d = buscar(nacido)}
  <Hoja titulo="¡Ha nacido {d.nombre}!" cerrar={() => (nacido = 0)}>
    <div class="nace"><Animal d={{ ...d, edad: 3 }} solo mimar /></div>
    {#if d.mutaciones.length}<p><b>★ Tiene una mutación:</b> una pieza que no viene de sus padres.</p>{/if}
    <Genes {d} {cat} />
    <div class="fin"><button class="verde" onclick={() => ir('dinos', d.id)}>Ver en Dinos</button><button class="suave" onclick={() => (nacido = 0)}>Seguir criando</button></div>
  </Hoja>
{/if}

<style>
  section { margin-bottom: 1rem; }
  .cruce { display: grid; grid-template-columns: 1fr 15rem 1fr; gap: 1.2rem; align-items: start; }
  .sitio { width: 100%; min-height: 13rem; display: grid; justify-items: center; align-content: center; gap: .3rem; margin-bottom: .6rem; font-size: 1.3rem; } .sitio.Macho { background: linear-gradient(#d4ecf7, #8fc4de); } .sitio.Hembra { background: linear-gradient(#fbdfe6, #eba7bb); } .muestra { width: 13rem; } .hueca { font-size: 5rem; line-height: 1; }
  .medio { display: grid; gap: .45rem; justify-items: center; text-align: center; padding-top: 1rem; } .medio p { margin: 0; } .corazon { font-size: 4rem; line-height: 1; color: #e0473a; -webkit-text-stroke: 7px var(--tinta); paint-order: stroke fill; } .pega { color: #a8321f; font-weight: 800; }
  .medidor { position: relative; width: 100%; height: 1.6rem; background: #d9bd8d; border: 2.5px solid var(--tinta); border-radius: 10px; overflow: hidden; } .medidor i { position: absolute; inset: 0 auto 0 0; } .medidor em { position: absolute; inset: 0; font: 800 .9rem/1.35rem var(--letra); }
  .huevos { display: grid; grid-template-columns: repeat(6, 1fr); gap: .6rem; padding: .7rem; margin: .4rem 0; border: 3px solid var(--tinta); border-radius: 18px; background: repeating-linear-gradient(8deg, #c58b4a 0 5px, #b47a3c 5px 10px); } .huevos div { display: grid; justify-items: center; align-content: end; gap: .3rem; } .huevos small { background: #fff6df; border-radius: 8px; padding: 0 .5rem; }
  .huevo { width: 5rem; } .huevo.listo { animation: temblar .9s ease-in-out infinite; transform-origin: 50% 90%; } .vacio { width: 4.2rem; height: 5rem; border: 3px dashed #6b4125; border-radius: 50% 50% 48% 48% / 58% 58% 42% 42%; background: #0001; }
  @keyframes temblar { 25% { transform: rotate(-5deg); } 75% { transform: rotate(5deg); } }
  .nace { width: 17rem; margin: 0 auto; } .fin { display: flex; gap: .6rem; justify-content: center; margin-top: .9rem; }
</style>
