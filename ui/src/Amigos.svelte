<script>
  import { WEB, invoke } from '$puente'
  import { G } from './granja.svelte.js'
  import { I } from './iconos.js'
  let { equipo, ocupado, intentar, mismoPc, sala = $bindable() } = $props()
  const nombre = $derived(G.e.granja.jugador)
  let limite = $state(45)
  let direccion = $state('')
  let salas = $state(null)

  const crear = () => intentar(async () => { sala = await invoke('crear_sala', { nombre, equipo: $state.snapshot(equipo), limite }) })
  const cancelar = () => intentar(async () => { await invoke('red_salir'); sala = '' })
  const buscar = () => intentar(async () => { salas = null; salas = await invoke('buscar_salas') })
  const entrar = (d) => intentar(() => invoke('unirse', { direccion: d, nombre, equipo: $state.snapshot(equipo) }))
</script>

<div class="panel">
  <h2>{@html I('dinos')}Con amigos</h2>
  {#if sala}
    <p>Sala abierta. Tu amigo puede pulsar «Buscar salas» o escribir esta dirección:</p>
    <p class="dir">{sala}</p>
    <button class="suave" disabled={ocupado} onclick={cancelar}>Cerrar sala</button>
  {:else}
    <button disabled={ocupado} onclick={mismoPc}>Jugar en este dispositivo</button>
    {#if WEB}<p>Os pasáis el teléfono en cada turno. Las partidas en red entre dos dispositivos están en las versiones de Windows y Android.</p>{:else}
    <p>En la misma red juegas como <b>{nombre}</b>. Se cambia en Ajustes.</p>
    <div class="fila">
      <button disabled={ocupado} onclick={crear}>Crear sala</button>
      <select aria-label="Tiempo por ronda" bind:value={limite}><option value={45}>45 s por ronda</option><option value={90}>90 s por ronda</option><option value={0}>Sin límite</option></select>
    </div>
    <div class="fila">
      <button class="suave" disabled={ocupado} onclick={buscar}>Buscar salas</button>
      <input aria-label="Dirección de la sala" placeholder="o dirección: 192.168.1.20" bind:value={direccion} />
      <button class="suave" disabled={ocupado || !direccion.trim()} onclick={() => entrar(direccion)}>Entrar</button>
    </div>
    {#if salas}
      {#each salas as s (s.id)}
        <div class="fila"><span>Sala de {s.nombre}</span><button disabled={ocupado} onclick={() => entrar(s.direccion)}>Unirse</button></div>
      {:else}<p>No hay salas en esta red. Prueba con la dirección.</p>{/each}
    {/if}
    {/if}
  {/if}
</div>

<style>
  .panel { display: grid; gap: .5rem; align-content: start; justify-items: start; }
  p { margin: 0; }
  .fila { display: flex; gap: .4rem; align-items: center; width: 100%; }
  .fila input { flex: 1; min-width: 0; }
  .fila button { padding-inline: .7rem; white-space: nowrap; }
  h2 { display: flex; align-items: center; gap: .5rem; } h2 :global(.icono) { width: 2.8rem; }
  .dir { font-size: 1.3rem; font-weight: 700; user-select: all; }
</style>
