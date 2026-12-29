<script>
  import { ACCIONES, MATERIALES, HUECOS } from './juego.js'
  import { ACABADOS } from './acabados.js'
  import Ficha from './Ficha.svelte'
  import Dino from './Dino.svelte'
  let { equipo = $bindable(), cat, titulo, azar, premios = [] } = $props()
  const carta = (id) => cat.cartas.find((c) => c.id === id)
  const nucleo = (id) => cat.nucleos.find((n) => n.id === id)
</script>

<section>
  <header><h2>{titulo}</h2>{#if azar}<button class="suave" onclick={azar}>Al azar</button>{/if}</header>
  <div class="trio">
    {#each equipo as d, i}
      <article class="panel">
        <div class="cab">
          <div class="muestra"><Dino cuerpo={d.cuerpo} piezas={d.piezas} nucleo={d.nucleo} skin={d.skin} /></div>
          <div>
            <small>{['Frente', 'Medio', 'Retaguardia'][i]}</small>
            <input aria-label="Nombre" maxlength="18" bind:value={d.nombre} />
          </div>
        </div>
        <label>Cuerpo<select bind:value={d.cuerpo}>{#each MATERIALES as m}<option>{m}</option>{/each}</select></label>
        <label>Acabado<select value={d.skin ?? ''} onchange={(x) => (d.skin = x.currentTarget.value)}>
          <option value="">Normal</option>
          {#each Object.entries(ACABADOS) as [id, [n, como]]}<option value={id} disabled={!premios.includes(id)}>{premios.includes(id) ? n : `${n} — ${como}`}</option>{/each}
        </select></label>
        {#each HUECOS as h, k}
          {@const c = carta(d.piezas[k])}
          <label>{h}
            <select bind:value={d.piezas[k]}>
              {#each MATERIALES as m}<optgroup label={m}>{#each cat.cartas.filter((x) => x.material === m && x.hueco === h) as x}<option value={x.id}>{x.nombre}</option>{/each}</optgroup>{/each}
            </select>
          </label>
          <p>{ACCIONES[c.accion]} · Coste {c.coste} · Ataque {c.ataque} · Escudo {c.escudo}. {c.texto}</p>
        {/each}
        <label>Núcleo<select bind:value={d.nucleo}>{#each MATERIALES as m}<optgroup label={m}>{#each cat.nucleos.filter((x) => x.material === m) as x}<option value={x.id}>{x.nombre}</option>{/each}</optgroup>{/each}</select></label>
        <p>{nucleo(d.nucleo).texto}</p>
        <div class="ficha"><Ficha cuerpo={d.cuerpo} nucleo={nucleo(d.nucleo)} /></div>
      </article>
    {/each}
  </div>
</section>

<style>
  h2 { color: #fff; font-size: 1.6rem; -webkit-text-stroke: 5px var(--tinta); paint-order: stroke fill; }
  header { display: flex; gap: 1rem; align-items: center; margin-bottom: .6rem; }
  .trio { display: grid; grid-template-columns: repeat(3, 1fr); gap: 1rem; }
  .cab { display: grid; gap: .4rem; margin-bottom: .6rem; }
  .muestra { width: 14rem; margin: 0 auto; }
  .cab div { min-width: 0; }
  label { display: grid; grid-template-columns: 4.6rem 1fr; align-items: center; margin-top: .5rem; font-weight: 600; }
  select, input { min-width: 0; width: 100%; }
  .ficha { margin-top: .8rem; }
  p { margin: .2rem 0 0 4.6rem; font-size: .84rem; color: var(--apagado); }
</style>
