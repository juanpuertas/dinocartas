<script>
  import { G } from './granja.svelte.js'
  import { COMIDAS, I, plato } from './iconos.js'
  import { MATERIALES } from './juego.js'
  import Coleccion from './Coleccion.svelte'
  let { premios, escenario = $bindable() } = $props()
  const g = $derived(G.e.granja)
  const cosas = $derived([[I('conchas'), 'Conchas', g.conchas], [I('ambar'), 'Ámbar', g.ambar], [I('energia'), 'Energía', g.energia], [I('huevo'), 'Huevos en el nido', g.huevos.length], ...MATERIALES.map((m, i) => [plato(m), COMIDAS[m], g.comida[i]])])
</script>

<section class="panel"><h2>Recursos y comida</h2><div class="mochila">{#each cosas as [icono, nombre, n]}<div>{@html icono}<b>{n}</b><small>{nombre}</small></div>{/each}</div></section>
<Coleccion {premios} bind:escenario />

<style>
  section { margin-bottom: 1rem; } .mochila { display: grid; grid-template-columns: repeat(auto-fit, minmax(7rem, 1fr)); gap: .6rem; margin-top: .6rem; }
  .mochila div { display: grid; justify-items: center; text-align: center; line-height: 1.15; background: #fffaf0; border: 2.5px solid #c79c63; border-radius: 14px; padding: .4rem; } .mochila :global(.icono) { width: 3rem; } .mochila b { font: 400 1.3rem var(--titular); }
</style>
