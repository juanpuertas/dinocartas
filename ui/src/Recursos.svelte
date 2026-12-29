<script>
  import { G } from './granja.svelte.js'
  import { I } from './iconos.js'
  let { tienda, ajustes } = $props()
  const g = $derived(G.e.granja)
  const n = (x) => x.toLocaleString('es-ES', { useGrouping: 'always' }).replaceAll('.', ',')
  const min = $derived(Math.ceil(G.e.energia_en / 60))
</script>

<div class="recursos">
  <span class="capsula ener" title={G.e.energia_en ? `Un punto más en ${min} min. Cada pelea gasta uno; sin energía la recompensa es la mitad.` : 'Cada pelea gasta un punto. Sin energía la recompensa es la mitad.'}>{@html I('energia')}<b>{g.energia}/20</b><i style="width:{Math.min(100, g.energia * 5)}%"></i></span>
  <button class="capsula" title="Ámbar: se gana peleando y en la mina" onclick={tienda}>{@html I('ambar')}<b>{n(g.ambar)}</b><em>+</em></button>
  <button class="capsula" title="Conchas: se ganan peleando y en la playa" onclick={tienda}>{@html I('conchas')}<b>{n(g.conchas)}</b><em>+</em></button>
  <button class="cuadro" aria-label="Ajustes" onclick={ajustes}>{@html I('ajustes')}</button>
</div>

<style>
  .recursos { display: flex; gap: 1.5rem; align-items: center; }
  .capsula { position: relative; display: flex; align-items: center; justify-content: center; min-width: 9.2rem; height: 2.9rem; padding: 0 1rem 0 2.7rem; background: linear-gradient(#8d5a36, #6b4125); border: 3px solid var(--tinta); border-radius: 12px; box-shadow: inset 0 0 0 3px #b07b4e, 0 4px 0 #0003; font: 400 1.3rem var(--titular); color: #fff; }
  .capsula b { position: relative; z-index: 1; font-weight: 400; } .capsula :global(.icono) { position: absolute; left: -1.05rem; width: 3.5rem; z-index: 1; }
  .ener { background: #5a3620; overflow: visible; } .ener i { position: absolute; inset: 3px auto 3px 3px; max-width: calc(100% - 6px); border-radius: 7px; background: linear-gradient(#ffd45e, #f39a22); }
  em { position: absolute; left: 1.2rem; bottom: -.55rem; z-index: 2; width: 1.55rem; height: 1.55rem; display: grid; place-content: center; border-radius: 50%; border: 2.5px solid var(--tinta); background: #5fb043; font-style: normal; line-height: 1; font-size: 1.15rem; }
  .cuadro { width: 3.4rem; height: 3.4rem; padding: .35rem; background: linear-gradient(#a39889, #7d7266); border-radius: 14px; box-shadow: inset 0 0 0 3px #c6bcab, 0 4px 0 #0003; }
</style>
