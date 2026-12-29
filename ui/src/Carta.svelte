<script>
  // Una carta de pieza. Se usa en la mano, en los mazos y en los premios.
  import { dibujarPieza } from './dibujos.js'
  import { I } from './iconos.js'
  import { ACCIONES } from './juego.js'
  let { c, pie = '', orden = 0, elegida = false, prohibida = false, piedra = false, ...resto } = $props()
</script>

<svelte:element this={resto.onclick ? 'button' : 'div'} class={['carta', { elegida, prohibida, piedra }]} style="--m:var(--{c.material})" {...resto}>
  <span class="coste" title="Coste de energía">{c.coste}</span>
  <b class="nombre">{c.nombre}</b>
  <span class="arte"><svg viewBox="-46 -34 92 68" aria-hidden="true">{@html dibujarPieza(c.id)}</svg><i>{ACCIONES[c.accion]}</i>{#if prohibida}<span class="veto" title="Un estado le impide usarla en esta ronda">{@html I('candado')}</span>{/if}<small>{pie || c.hueco}</small></span>
  <span class="cifras"><span title="Ataque">{@html I('ataque')}{c.ataque}</span><span title="Escudo">{@html I('escudo')}{c.escudo}</span></span>
  <span class="texto">{c.texto}</span>
  {#if orden}<em>{orden}</em>{/if}
</svelte:element>

<style>
  .carta { position: relative; display: flex; flex-direction: column; gap: .2rem; width: 100%; height: 100%; min-width: 0; padding: .3rem; text-align: center; font: 700 .76rem/1.18 var(--letra); color: var(--texto); text-shadow: none; background: linear-gradient(color-mix(in oklab, var(--m) 78%, #fff), var(--m)); border: 3px solid var(--tinta); border-radius: 14px; box-shadow: inset 0 0 0 2px #ffffff80, 0 4px 0 #0004; -webkit-text-stroke: 0; transition: transform .15s; }
  button.carta:hover:not(:disabled) { transform: translateY(-.45rem); filter: none; } .carta:disabled { opacity: 1; filter: saturate(.55) brightness(.88); }
  .carta.elegida { transform: translateY(-.9rem); box-shadow: 0 0 0 4px #ffd45e, 0 6px 0 4px #0003; }
  .nombre { font: 400 .88rem/1.05 var(--titular); color: #fff; -webkit-text-stroke: 3.5px var(--tinta); paint-order: stroke fill; padding: .12rem .2rem 0 1.5rem; min-height: 1.9rem; display: grid; align-content: center; }
  .coste { position: absolute; left: -.45rem; top: -.45rem; z-index: 1; width: 2.1rem; height: 2.1rem; display: grid; place-content: center; border-radius: 50%; border: 3px solid var(--tinta); background: linear-gradient(#ffd96b, #f39a22); font: 400 1.2rem/1 var(--titular); color: #fff; -webkit-text-stroke: 4px var(--tinta); paint-order: stroke fill; }
  .arte { position: relative; flex: 1 1 3rem; min-height: 2.4rem; display: grid; border: 2px solid var(--tinta); border-radius: 8px; background: radial-gradient(#fffdf3, color-mix(in oklab, var(--m) 34%, #fff4dc)); overflow: hidden; }
  .arte svg { width: 100%; height: 100%; position: absolute; inset: 0; } .arte small { position: absolute; left: 0; right: 0; bottom: 0; padding: 0 .2rem; background: #fff6dfd9; color: var(--texto); font-size: .66rem; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .arte i { position: absolute; right: 0; top: 0; padding: 0 .3rem .05rem; border-radius: 0 0 0 7px; background: var(--tinta); color: #fff6df; font: 700 .6rem/1.35 var(--letra); }
  .prohibida { filter: grayscale(.75) brightness(.86); } .veto { position: absolute; inset: 0; display: grid; place-items: center; background: #1f2b1f59; } .veto :global(.icono) { width: 2.4rem; }
  .cifras { display: flex; justify-content: center; gap: .7rem; font: 400 1rem/1 var(--titular); } .cifras span { display: flex; align-items: center; gap: .15rem; } .cifras :global(.icono) { width: 1.15rem; }
  .texto { background: #fff6df; border-radius: 0 0 8px 8px; border-top: 2px solid var(--tinta); margin: 0 -.05rem -.05rem; padding: .22rem .3rem; min-height: 3.7rem; display: grid; align-content: center; font-weight: 600; }
  /* Lápida tallada: la mano del combate. El color del elemento brilla en el hueco del dibujo. */
  .piedra { background: linear-gradient(155deg, #b3ad9a, #7c7767 55%, #5f5b4e); border-radius: 10px 13px 9px 14px; box-shadow: inset 0 0 0 2px #d8d2bd88, inset 0 0 0 4px #3f3b3066, 0 4px 5px #0007; }
  .piedra .arte { border-color: #2b271e; background: radial-gradient(circle at 50% 45%, color-mix(in oklab, var(--m) 55%, #fff6d8), var(--m) 62%, color-mix(in oklab, var(--m) 55%, #2b271e)); box-shadow: inset 0 3px 7px #0008; } .piedra .arte small { background: #2b271ecc; color: #f3ead2; }
  .piedra .texto { background: #d5cdb6; border: 2px solid #4b4638; border-radius: 6px 6px 8px 8px; margin: 0; color: #2f2417; } .piedra .cifras { color: #fff; -webkit-text-stroke: 4px var(--tinta); paint-order: stroke fill; }
  .piedra .coste { border-radius: 50% 50% 50% 50% / 62% 62% 38% 38%; background: linear-gradient(#ffb02e, #d9480f); height: 2.35rem; padding-top: .2rem; }
  button.piedra:hover:not(:disabled), .piedra.elegida { transform: none; } .piedra.elegida { box-shadow: 0 0 0 4px #ffd45e, 0 0 18px 4px #ffb52e; }
  em { position: absolute; right: -.4rem; top: -.4rem; width: 1.8rem; height: 1.8rem; display: grid; place-content: center; border-radius: 50%; border: 3px solid var(--tinta); background: #6fbf4b; color: #fff; font: 400 1rem/1 var(--titular); -webkit-text-stroke: 3px var(--tinta); paint-order: stroke fill; }
</style>
