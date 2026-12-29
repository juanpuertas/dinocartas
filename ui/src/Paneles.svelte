<script>
  // Las ventanas que se abren sobre la portada.
  import { G, pedir } from './granja.svelte.js'
  import { MATERIALES } from './juego.js'
  import { COMIDAS, I, plato } from './iconos.js'
  import { signo } from './dibujos.js'
  import Botin from './Botin.svelte'
  import Hoja from './Hoja.svelte'
  import { S, ajustar, sonar } from './sonido.svelte.js'
  let { cual, cerrar, guia } = $props()
  const g = $derived(G.e.granja)
  const ARTICULOS = [
    ...MATERIALES.map((m) => [{ Racion: m }, plato(m), COMIDAS[m], '5 raciones', 60, 0]),
    ['Saco', I('comida'), 'Saco surtido', '14 raciones variadas', 130, 0],
    ['Energia', I('energia'), 'Pilas', '10 de energía', 0, 5],
    ['Calor', I('calor'), 'Manta caliente', 'Los huevos del nido quedan listos', 0, 6],
  ]
  let puro = $state('Planta')
  const comprar = (articulo, texto) => pedir('Comprar', { articulo }, texto)
  const FALTAN = { Tierra: 'la Mina de ámbar', Rayo: 'la Dinamo', Agua: 'la Playa de conchas', Aire: 'el Nido templado', Insecto: 'la Colmena', Planta: 'el Huerto' }
  const dias = $derived([0, 1, 2, 3, 4, 5].map((i) => [i ? new Date(Date.now() + i * 864e5).toLocaleDateString('es-ES', { weekday: 'long' }) : 'Hoy', MATERIALES[(MATERIALES.indexOf(G.e.evento) + i) % 6]]))
  const M = $derived(g.marcas)
  const total = $derived(M.modos.slice(0, 3).reduce(([a, b], [x, y]) => [a + x, b + y], [0, 0]))
  // svelte-ignore state_referenced_locally
  let nombre = $state(G.e.granja.jugador)
</script>

{#snippet precio(conchas, ambar)}<span class="precio">{@html I(conchas ? 'conchas' : 'ambar')}{conchas || ambar}</span>{/snippet}

{#if cual === 'tienda'}
  <Hoja titulo="Tienda" {cerrar} ancha>
    <p>Las conchas y el ámbar se ganan jugando. Tienes <b>{g.conchas}</b> conchas y <b>{g.ambar}</b> de ámbar.</p>
    <div class="estante">
      {#each ARTICULOS as [a, icono, nombre, que, c, b]}
        <article><span class="grande">{@html icono}</span><b>{nombre}</b><small>{que}</small><button disabled={G.ocupado || g.conchas < c || g.ambar < b} aria-label="Comprar {nombre}" onclick={() => comprar(a, `Comprado: ${nombre}`)}>{@render precio(c, b)}</button></article>
      {/each}
      <article><span class="grande">{@html I('huevo')}</span><b>Huevo puro</b><select aria-label="Elemento del huevo" bind:value={puro}>{#each MATERIALES as m}<option>{m}</option>{/each}</select><button disabled={G.ocupado || g.ambar < 25} aria-label="Comprar huevo puro" onclick={() => comprar({ Huevo: puro }, 'El huevo está en el nido')}>{@render precio(0, 25)}</button></article>
    </div>
  </Hoja>
{:else if cual === 'misiones'}
  <Hoja titulo="Misiones diarias" {cerrar}>
    {#each G.e.misiones as m, i}
      <div class="fila"><div class="crece"><b>{m.texto}</b><span class="medidor"><i style="width:{(100 * m.llevas) / m.meta}%"></i><em>{m.llevas} de {m.meta}</em></span><Botin botin={m.regalo} /></div>
        {#if m.cobrada}<span class="hecho">{@html I('hecho')}</span>{:else}<button disabled={G.ocupado || m.llevas < m.meta} onclick={() => pedir('Mision', { indice: i }, '¡Misión cumplida!')}>Cobrar</button>{/if}</div>
    {/each}
    <small>Cambian cada día a medianoche.</small>
  </Hoja>
{:else if cual === 'pase'}
  <Hoja titulo="Pase de Temporada" {cerrar}>
    <p>Gratis para todos. Cada nivel de entrenador da un premio: estás en el <b>nivel {G.e.nivel}</b> y te faltan {G.e.xp[1] - G.e.xp[0]} de experiencia para el siguiente.</p>
    {#each G.e.pase as p}
      {@const cobrado = p.nivel - 2 < g.pase}
      <div class={['fila', { gris: p.nivel > G.e.nivel }]}><span class="nivel">{p.nivel}</span><div class="crece"><Botin botin={p.regalo} /></div>
        {#if cobrado}<span class="hecho">{@html I('hecho')}</span>{:else if p.nivel > G.e.nivel}<span class="hecho">{@html I('candado')}</span>{:else}<button disabled={G.ocupado || p.nivel - 2 !== g.pase} onclick={() => pedir('Pase', {}, `Premio del nivel ${p.nivel}`)}>Cobrar</button>{/if}</div>
    {/each}
  </Hoja>
{:else if cual === 'eventos'}
  <Hoja titulo="Eventos" {cerrar}>
    <div class="dia" style="--m:var(--{G.e.evento})"><svg viewBox="-11 -11 22 22" aria-hidden="true">{@html signo(G.e.evento)}</svg><div><h3>Día de {G.e.evento}</h3><p>Hoy {FALTAN[G.e.evento]} rinde el doble. Es buen momento para mandar allí a tus dinosaurios de {G.e.evento}.</p></div></div>
    <h3>Próximos días</h3>
    {#each dias.slice(1) as [d, m]}<div class="fila"><svg class="signo" style="background:var(--{m})" viewBox="-11 -11 22 22" aria-hidden="true">{@html signo(m)}</svg><b class="dia-nombre">{d}</b><span>Doble en {FALTAN[m]}</span></div>{/each}
  </Hoja>
{:else if cual === 'buzon'}
  <Hoja titulo="Buzón" {cerrar}>
    {#each g.buzon as c (c.id)}
      <div class="fila"><div class="crece"><b>{c.titulo}</b><p>{c.texto}</p><Botin botin={c.regalo} /></div><button disabled={G.ocupado} onclick={() => pedir('Carta', { id: c.id }, 'Regalo recogido')}>Recoger</button></div>
    {:else}<p>No hay cartas. Cada día llega un regalo.</p>{/each}
  </Hoja>
{:else if cual === 'tabla'}
  <Hoja titulo="Tabla de récords" {cerrar}>
    <table><thead><tr><th>Modo</th><th>Peleas</th><th>Victorias</th><th>%</th></tr></thead><tbody>
      {#each ['Contra bots', 'Aventura', 'En red'] as m, i}{@const [j, v] = M.modos[i]}<tr><td>{m}</td><td>{j}</td><td>{v}</td><td>{j ? Math.round((100 * v) / j) : '–'}</td></tr>{/each}
      <tr class="suma"><td>Total</td><td>{total[0]}</td><td>{total[1]}</td><td>{total[0] ? Math.round((100 * total[1]) / total[0]) : '–'}</td></tr>
    </tbody></table>
    <div class="marcas">{#each [['Mejor racha', M.mejor_racha], ['Racha actual', M.racha], ['Peleas en este dispositivo', M.modos[3][0]], ['Crías nacidas', M.crias], ['Con mutación', M.mutantes], ['Generación más alta', M.generacion], ['Misiones cumplidas', M.misiones], ['Dinosaurios', g.dinos.length]] as [t, n]}<div><b>{n}</b><small>{t}</small></div>{/each}</div>
  </Hoja>
{:else if cual === 'ajustes'}
  <Hoja titulo="Ajustes" {cerrar}>
    <form onsubmit={async (e) => { e.preventDefault(); if (await pedir('Jugador', { nombre }, 'Nombre guardado')) cerrar() }}>
      <label>Tu nombre <input maxlength="16" bind:value={nombre} /></label><button disabled={G.ocupado || !nombre.trim()}>Guardar</button>
    </form>
    <p>Es el nombre que ven tus amigos en red. La partida se guarda sola después de cada acción.</p>
    <h3>Ayuda</h3>
    <button class="verde" onclick={guia}>Guía de pelea: tipos, estadísticas y last stand</button>
    <h3>Sonido</h3>
    {#each [['musica', 'Música'], ['efectos', 'Efectos']] as [k, texto]}<label class="volumen"><span>{texto}</span><input type="range" min="0" max="100" step="5" value={S[k]} disabled={S.mudo} oninput={(e) => ajustar({ [k]: +e.target.value })} onchange={() => k === 'efectos' && sonar('combo')} /><b>{S[k]}</b></label>{/each}
    <button class="suave" aria-pressed={S.mudo} onclick={() => ajustar({ mudo: !S.mudo })}>{S.mudo ? 'Activar el sonido' : 'Silenciar todo'}</button>
  </Hoja>
{/if}

<style>
  p { margin: .2rem 0 .6rem; }
  .estante { display: grid; grid-template-columns: repeat(auto-fill, minmax(8.6rem, 1fr)); gap: .7rem; }
  article { display: grid; justify-items: center; align-content: start; gap: .15rem; text-align: center; background: #fffaf0; border: 3px solid var(--tinta); border-radius: 16px; padding: .5rem; } article button { margin-top: auto; padding: .2rem .9rem; } article small { min-height: 2.1rem; line-height: 1.15; } article select { width: 100%; }
  .grande { width: 4.4rem; } .precio { display: flex; align-items: center; gap: .3rem; } .precio :global(.icono) { width: 1.6rem; }
  .fila { display: flex; gap: .8rem; align-items: center; background: #fffaf0; border: 2.5px solid #c79c63; border-radius: 14px; padding: .5rem .8rem; margin-bottom: .5rem; } .crece { flex: 1; min-width: 0; } .fila p { margin: 0; } .gris { opacity: .65; }
  .medidor { position: relative; display: block; height: 1.2rem; margin: .2rem 0; background: #d9bd8d; border: 2px solid var(--tinta); border-radius: 9px; overflow: hidden; } .medidor i { position: absolute; inset: 0 auto 0 0; background: linear-gradient(#9be05c, #5fae3c); } .medidor em { position: absolute; inset: 0; text-align: center; font: 800 .8rem/1.05rem var(--letra); }
  .hecho { width: 2.4rem; } .nivel { width: 2.8rem; height: 2.8rem; display: grid; place-content: center; border-radius: 50%; border: 3px solid var(--tinta); background: linear-gradient(#ffd45e, #f39a22); font: 400 1.2rem var(--titular); color: #fff; -webkit-text-stroke: 4px var(--tinta); paint-order: stroke fill; }
  .dia { display: flex; gap: 1rem; align-items: center; background: color-mix(in oklab, var(--m) 55%, #fff7e4); border: 3px solid var(--tinta); border-radius: 16px; padding: .8rem; margin-bottom: .8rem; } .dia svg { width: 4.6rem; flex: none; background: var(--m); border: 3px solid var(--tinta); border-radius: 50%; } .dia p { margin: .2rem 0 0; } .dia-nombre { width: 6.5rem; text-transform: capitalize; } h3 { margin-bottom: .4rem; }
  table { width: 100%; border-collapse: collapse; } th, td { text-align: right; padding: .35rem .6rem; border-bottom: 2px solid #d9bd8d; } th:first-child, td:first-child { text-align: left; } .suma { font-weight: 800; }
  .marcas { display: grid; grid-template-columns: repeat(4, 1fr); gap: .5rem; margin-top: .9rem; } .marcas div { display: grid; text-align: center; background: #fffaf0; border: 2.5px solid #c79c63; border-radius: 12px; padding: .4rem; line-height: 1.15; } .marcas b { font: 400 1.5rem var(--titular); color: var(--texto); }
  .volumen { display: flex; align-items: center; gap: .8rem; margin-bottom: .5rem; } .volumen span { width: 5rem; } .volumen input { flex: 1; min-width: 0; padding: 0; accent-color: var(--acento); } .volumen b { width: 2.4rem; text-align: right; }
  form { display: flex; gap: .8rem; align-items: end; } label { display: grid; flex: 1; font-weight: 800; }
</style>
