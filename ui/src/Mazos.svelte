<script>
  import { G, PUESTOS, adulto, buscar, enEquipo, miEquipo, pedir, poder, puestoDe } from './granja.svelte.js'
  import Animal from './Animal.svelte'
  import Carta from './Carta.svelte'
  import Ficha from './Ficha.svelte'
  import Selector from './Selector.svelte'
  import Taller from './Taller.svelte'
  let { cat, premios, equipos = $bindable(), libre = $bindable(), azar } = $props()
  let cambia = $state(-1)
  let hoja = $state('mio')
  const g = $derived(G.e.granja)
  const carta = (id) => cat.cartas.find((c) => c.id === id)
  const nucleo = (id) => cat.nucleos.find((c) => c.id === id)
  const pega = (d) => (!adulto(d) ? 'Todavía es una cría' : g.equipo[cambia] === d.id ? 'Ya ocupa ese puesto' : '')
</script>

<div class="pestanas centro">
  <button class="suave" aria-pressed={hoja === 'mio'} onclick={() => (hoja = 'mio')}>Mi equipo</button>
  <button class="suave" aria-pressed={hoja === 'libre'} onclick={() => (hoja = 'libre')}>Taller libre</button>
  <button class="suave" aria-pressed={hoja === 'rival'} onclick={() => (hoja = 'rival')}>Jugador 2 y entrenamiento</button>
</div>

{#if hoja === 'mio'}
  <p class="lema">Poder {poder(cat, miEquipo())}. Cada dinosaurio pone cuatro cartas en el mazo: salen de sus genes visibles.</p>
  {#each g.equipo as id, i}{@const d = buscar(id)}
    <section class="panel fila">
      <div class="quien"><small>{PUESTOS[i]}</small><Animal {d} solo mimar /><b>{d.nombre}</b><button onclick={() => (cambia = i)}>Cambiar</button></div>
      <div class="cartas">{#each d.genes.piezas as p}<Carta c={carta(p[0])} />{/each}</div>
      <div class="nucleo" style="--m:var(--{nucleo(d.genes.nucleo[0]).material})"><small>Núcleo</small><b>{nucleo(d.genes.nucleo[0]).nombre}</b><p>{nucleo(d.genes.nucleo[0]).texto}</p></div>
      <div class="ficha"><Ficha cuerpo={d.genes.cuerpo[0]} nucleo={nucleo(d.genes.nucleo[0])} /></div>
    </section>
  {/each}
{:else if hoja === 'libre'}
  <label class="panel marca"><input type="checkbox" bind:checked={libre} /> Pelear en la Arena con este equipo en vez de con mis dinosaurios</label>
  <Taller {cat} titulo="Taller libre: cualquier combinación" {premios} bind:equipo={equipos[0]} azar={() => azar(0)} />
{:else}
  <Taller {cat} titulo="Jugador 2 en este dispositivo y rival fijo" {premios} bind:equipo={equipos[1]} azar={() => azar(1)} />
{/if}

{#if cambia >= 0}<Selector titulo="{PUESTOS[cambia]}: elige dinosaurio" inicial={buscar(g.equipo[cambia]).genes.cuerpo[0]} {pega} cerrar={() => (cambia = -1)} elegir={(d) => { pedir('Equipo', { hueco: cambia, id: d.id }, puestoDe(d) >= 0 ? `${d.nombre} deja su trabajo y entra en el equipo` : enEquipo(d) >= 0 ? 'Cambian de puesto' : `${d.nombre} entra en el equipo`); cambia = -1 }} />{/if}

<style>
  .centro { justify-content: center; } .lema { text-align: center; margin: 0 0 .8rem; color: #fff; font-weight: 800; -webkit-text-stroke: 4px var(--tinta); paint-order: stroke fill; }
  .fila { display: grid; grid-template-columns: 11rem 1fr 18rem; gap: .7rem 1.2rem; align-items: center; margin-bottom: .9rem; }
  .quien { display: grid; justify-items: center; gap: .15rem; } .quien b { font: 400 1.25rem var(--titular); } .quien button { padding: .25rem 1rem; }
  .quien, .cartas { grid-row: 1 / 3; }
  .cartas { display: grid; grid-template-columns: repeat(4, 1fr); gap: .9rem; height: 14.5rem; }
  .nucleo { background: color-mix(in oklab, var(--m) 45%, #fff7e4); border: 3px solid var(--tinta); border-radius: 14px; padding: .4rem .6rem; text-align: center; display: grid; } .nucleo p { margin: .2rem 0 0; font-size: .84rem; line-height: 1.2; }
  .marca { display: flex; gap: .7rem; align-items: center; font-weight: 800; margin-bottom: 1rem; cursor: pointer; } .marca input { width: 1.4rem; height: 1.4rem; accent-color: #5fae3c; }
</style>
