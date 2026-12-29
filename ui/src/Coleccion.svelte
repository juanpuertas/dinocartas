<script>
  import { MATERIALES } from './juego.js'
  import { ACABADOS, ESCENARIOS, elegirEscenario } from './acabados.js'
  import Dino from './Dino.svelte'
  import Fondo from './Fondo.svelte'
  let { premios, escenario = $bindable() } = $props()
  const piezas = (m) => ['cabeza', 'manos', 'lomo', 'cola'].map((h) => `${m.toLowerCase()}_${h}`)
  const elegir = (id) => { escenario = id; elegirEscenario(id) }
</script>

<section class="panel">
  <h2>Acabados <small>{premios.length} de {Object.keys(ACABADOS).length}</small></h2>
  <p>Se ganan en la campaña y en el Modo Retales, y se los pones a cada dinosaurio en Dinos, en «Acabado». Tus amigos también los ven.</p>
  <div class="rejilla">
    {#each Object.entries(ACABADOS) as [id, [nombre, como]], i}
      {@const mio = premios.includes(id)}
      {@const m = MATERIALES[i % 6]}
      <div class={['cosa', { cerrado: !mio }]}>
        <Dino cuerpo={m} piezas={piezas(m)} nucleo="nucleo_{m.toLowerCase()}" skin={id} />
        <b>{nombre}</b><small>{mio ? 'Conseguido' : como}</small>
      </div>
    {/each}
  </div>
</section>

<section class="panel">
  <h2>Escenarios</h2>
  <p>Para tus combates con bots y amigos. Cada jugador ve el que haya elegido.</p>
  <div class="rejilla">
    {#each Object.entries(ESCENARIOS) as [id, [nombre, premio]]}
      {@const mio = !premio || premios.includes(premio)}
      <button class={['cosa', 'lugar', { cerrado: !mio, puesto: escenario === id }]} aria-pressed={escenario === id} disabled={!mio} onclick={() => elegir(id)}>
        <Fondo fondo={id} />
        <b>{nombre}</b><small>{escenario === id ? 'En uso' : mio ? 'Usar' : ACABADOS[premio][1]}</small>
      </button>
    {/each}
  </div>
</section>

<style>
  p { margin: .3rem 0 .7rem; color: var(--apagado); }
  .rejilla { display: grid; grid-template-columns: repeat(auto-fill, minmax(13.5rem, 1fr)); gap: .8rem; }
  section { margin-bottom: 1rem; }
  .cosa { background: #fffaf0; border: 3px solid #c79c63; border-radius: 16px; padding: .5rem; display: grid; align-content: start; justify-items: center; text-align: center; gap: .1rem; }
  .lugar { color: var(--texto); font: 700 1rem var(--letra); -webkit-text-stroke: 0; }
  .lugar :global(svg) { width: 100%; aspect-ratio: 16 / 9; border-radius: 10px; }
  .puesto { border-color: var(--acento); }
  .cerrado { opacity: 1; } .cerrado :global(svg) { filter: grayscale(.85) brightness(.6); }
</style>
