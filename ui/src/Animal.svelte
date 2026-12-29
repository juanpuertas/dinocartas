<script>
  // Un dinosaurio de la granja con su nombre, cariño y ocupación.
  import { ADULTO, G, enEquipo, puestoDe } from './granja.svelte.js'
  import { I } from './iconos.js'
  import Dino from './Dino.svelte'
  let { d, elegido = false, onclick = null, solo = false, mimar = false, espejo = false, ...resto } = $props()
  // El de la ficha salta al acariciarlo y cuando come.
  let gesto = $state(''), reloj, antes
  function saltar() { clearTimeout(reloj); gesto = ''; reloj = setTimeout(() => { gesto = 'salta'; reloj = setTimeout(() => (gesto = ''), 850) }, 20) }
  $effect(() => { const ahora = `${d.id} ${d.edad} ${d.carino}`; if (solo && antes?.startsWith(d.id + ' ') && antes !== ahora) saltar(); antes = ahora; return () => clearTimeout(reloj) })
  const trabaja = $derived(puestoDe(d))
</script>

{#snippet figura()}<span class="retrato" style="--talla:{0.62 + Math.min(d.edad, ADULTO) * 0.127}"><Dino cuerpo={d.genes.cuerpo[0]} piezas={d.genes.piezas.map((x) => x[0])} nucleo={d.genes.nucleo[0]} skin={d.skin} {espejo} {gesto} /></span>{/snippet}

{#if mimar}<button class="mimo" data-suena="tomar" aria-label="Acariciar a {d.nombre}" onclick={saltar}>{@render figura()}</button>
{:else if solo}{@render figura()}
{:else}
  <button class={['animal', { elegido }]} style="--m:var(--{d.genes.cuerpo[0]})" aria-pressed={elegido} {onclick} {...resto}>
    {@render figura()}
    {#if enEquipo(d) >= 0}<span class="marca" title="En tu equipo">{@html I('arena')}</span>{:else if trabaja >= 0}<span class="marca" title="Trabaja: {G.e.puestos[trabaja].nombre}">{@html I('trabajo')}</span>{/if}
    <span class="placa"><i class={d.sexo} title={d.sexo}>{d.sexo === 'Macho' ? '♂' : '♀'}</i><b>{d.nombre}</b></span>
    <span class="cor" role="img" aria-label="Cariño: {d.carino} de 5">{#each { length: 5 } as _, i}<i class={{ si: i < d.carino }}>♥</i>{/each}</span>
  </button>
{/if}

<style>
  .mimo { will-change: transform; display: block; width: 100%; padding: 0; background: none; border: 0; box-shadow: none; } .mimo:active { translate: none; }
  .retrato { display: block; width: calc(100% * var(--talla)); margin: 0 auto; align-self: end; }
  .animal { position: relative; display: grid; align-content: end; padding: .3rem .35rem .3rem; font: 700 .88rem var(--letra); color: var(--texto); -webkit-text-stroke: 0; background: radial-gradient(circle at 50% 38%, #fffdf2, color-mix(in oklab, var(--m) 42%, #fff3d6)); border: 3px solid var(--tinta); border-radius: 16px; box-shadow: inset 0 0 0 2px #fff9, 0 4px 0 #0003; content-visibility: auto; contain-intrinsic-size: 9rem 9.5rem; }
  .animal.elegido { box-shadow: 0 0 0 4px #ffb52e, 0 6px 0 4px #0003; }
  .animal :global(.dino *) { animation: none !important; }
  @media (prefers-reduced-motion: no-preference) { .animal:hover :global(.dino .torso) { animation: trote .5s ease-in-out infinite !important; } .animal:hover :global(.dino .pata) { animation: paso .5s ease-in-out infinite !important; } .animal:hover :global(.dino .p1), .animal:hover :global(.dino .p2) { animation-delay: -.25s !important; } .animal:hover :global(.dino .cola) { animation: menear .5s ease-in-out infinite !important; } }
  .marca { position: absolute; right: .3rem; top: .3rem; width: 1.9rem; height: 1.9rem; padding: .15rem; border-radius: 50%; background: #fff6df; border: 2px solid var(--tinta); display: grid; }
  .placa { display: flex; justify-content: center; align-items: center; gap: .3rem; min-width: 0; } .placa b { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .placa i { flex: none; width: 1.15rem; height: 1.15rem; display: grid; place-content: center; border-radius: 50%; color: #fff; font-style: normal; font-size: .85rem; line-height: 1; } .Macho { background: #2f7ab5; } .Hembra { background: #c94f80; }
  .cor { font-size: .85rem; line-height: 1.1; } .cor i { font-style: normal; color: #0002; } .cor .si { color: #e0473a; }
</style>
