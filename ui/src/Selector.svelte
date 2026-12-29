<script>
  // Elegir un dinosaurio de la granja. `pega(d)` devuelve por qué no vale, o ''.
  import { G, adulto } from './granja.svelte.js'
  import { MATERIALES } from './juego.js'
  import { signo } from './dibujos.js'
  import Animal from './Animal.svelte'
  import Hoja from './Hoja.svelte'
  let { titulo, pega = (d) => (adulto(d) ? '' : 'Todavía es una cría'), elegir, cerrar, inicial = 'Planta' } = $props()
  // svelte-ignore state_referenced_locally
  let filtro = $state(inicial)
  const vistos = $derived(G.e.granja.dinos.filter((d) => (filtro === 'Crías' ? d.padres : d.genes.cuerpo[0] === filtro)))
</script>

<Hoja {titulo} {cerrar} ancha>
  <div class="pestanas">{#each [...MATERIALES, 'Crías'] as m}<button class="suave" aria-pressed={filtro === m} onclick={() => (filtro = m)}>{#if m !== 'Crías'}<svg class="signo" style="background:var(--{m})" viewBox="-11 -11 22 22" aria-hidden="true">{@html signo(m)}</svg>{/if}{m}</button>{/each}</div>
  <div class="rebano">
    {#each vistos as d (d.id)}{@const p = pega(d)}<Animal {d} disabled={!!p} title={p} onclick={() => elegir(d)} />{:else}<p>Todavía no hay ninguno así.</p>{/each}
  </div>
</Hoja>
