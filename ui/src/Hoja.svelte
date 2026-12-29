<script>
  // Ventana de pergamino sobre la pantalla actual.
  import { I } from './iconos.js'
  let { titulo, cerrar, ancha = false, children } = $props()
  let caja
  /** Cuelga la ventana del documento, para que ningún contenedor la recorte ni la tape. */
  const alFrente = (n) => { document.body.append(n); return { destroy: () => n.remove() } }
  $effect(() => { const antes = document.activeElement; caja.focus(); return () => antes?.focus?.() })
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && cerrar()} />
<div class="velo" use:alFrente role="presentation" onclick={(e) => e.target === e.currentTarget && cerrar()}>
  <div class={['hoja', { ancha }]} role="dialog" aria-modal="true" aria-label={titulo} tabindex="-1" bind:this={caja}>
    <h2 class="letrero">{titulo}</h2>
    <button class="redondo x" aria-label="Cerrar" onclick={cerrar}>{@html I('cerrar')}</button>
    <div class="dentro">{@render children()}</div>
  </div>
</div>

<style>
  .velo { position: fixed; inset: 0; z-index: 40; background: #1f2b1fa6; display: grid; place-items: center; padding: 2.6rem 1rem 1rem; }
  .hoja { position: relative; width: min(38rem, 100%); max-height: calc(100vh - 4.4rem); display: grid; grid-template-rows: minmax(0, 1fr); outline: none; background: var(--pergamino); border: 7px solid #8a5430; border-radius: 22px; box-shadow: 0 0 0 3px var(--tinta), inset 0 0 0 3px #5b351d, 0 12px 0 #0004; animation: entrar .22s ease-out; }
  .hoja.ancha { width: min(66rem, 100%); }
  .letrero { position: absolute; left: 50%; top: 0; transform: translate(-50%, -62%); white-space: nowrap; z-index: 2; }
  .x { position: absolute; right: -1.1rem; top: -1.3rem; z-index: 2; }
  .dentro { overflow-y: auto; padding: 2rem 1.3rem 1.2rem; }
  @keyframes entrar { from { transform: scale(.92); opacity: 0; } }
</style>
