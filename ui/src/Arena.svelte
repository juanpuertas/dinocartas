<script>
  import { G } from './granja.svelte.js'
  import { BOTS } from './juego.js'
  import { I } from './iconos.js'
  import Amigos from './Amigos.svelte'
  import Dino from './Dino.svelte'
  let { equipo, libre, ocupado, intentar, mismoPc, combatir, entrenar, cien, resumen, ir, sala = $bindable(), bot = $bindable(), botPropio = $bindable(), rivalFijo = $bindable() } = $props()
  const parado = $derived(ocupado || !!sala)
</script>

<section class="panel mio"><div><h2>Tu equipo</h2><small>{libre ? 'Taller libre' : 'Tus dinosaurios'}</small></div>{#each equipo as d}<div class="uno"><Dino {...d} /><b>{d.nombre}</b></div>{/each}<button disabled={!!sala} onclick={() => ir('mazos')}>Cambiar</button></section>
<div class="modos">
  <section class="panel">
    <h2>{@html I('arena')}Combate contra bot</h2>
    <label>Dificultad del rival <select bind:value={bot}>{#each Object.keys(BOTS) as b}<option>{b}</option>{/each}</select></label>
    <p>{BOTS[bot]}. Cuanto más difícil, más conchas.</p>
    <label>Rival <select bind:value={rivalFijo}><option value={false}>Al azar</option><option value={true}>El rival fijo de Mazos</option></select></label>
    <button class="grande" disabled={parado} onclick={combatir}>Combatir</button>
    <small>{G.e.granja.energia ? 'Gasta 1 de energía.' : 'Sin energía: puedes pelear, pero la recompensa es la mitad.'}</small>
  </section>
  <Amigos {equipo} {ocupado} {intentar} {mismoPc} bind:sala />
  <section class="panel">
    <h2>{@html I('eventos')}Entrenamiento</h2>
    <label>Quién maneja tu equipo <select bind:value={botPropio}>{#each Object.keys(BOTS) as b}<option>{b}</option>{/each}</select></label>
    <p>Dos bots pelean: tu equipo contra el rival fijo. No gasta energía ni da premios.</p>
    <button class="grande verde" disabled={parado} onclick={entrenar}>Ver una pelea</button>
    <button class="suave" disabled={ocupado} onclick={cien}>Simular 100</button>
    {#if resumen}<p><strong>Ganas {resumen.victorias[0]}, pierdes {resumen.victorias[1]}, empatas {resumen.empates}.</strong> Media de {resumen.rondas_media.toFixed(1).replace('.', ',')} rondas.</p>{/if}
  </section>
</div>

<style>
  .uno { will-change: transform; } /* capa propia: su animación no redibuja la pantalla */
  .mio { display: flex; align-items: center; justify-content: space-between; gap: 1rem; margin-bottom: 1.2rem; } .uno { width: 9.5rem; text-align: center; } .uno b { font: 400 1.05rem var(--titular); }
  .modos { display: grid; grid-template-columns: 1fr 1.15fr 1fr; gap: 1.1rem; align-items: stretch; } section { min-width: 0; } .modos section { display: grid; gap: .6rem; align-content: start; }
  h2 { display: flex; align-items: center; gap: .5rem; } h2 :global(.icono) { width: 2.8rem; } label { display: grid; gap: .2rem; font-weight: 800; } p { margin: 0; } .grande { font-size: 1.5rem; padding: .6rem; }
</style>
