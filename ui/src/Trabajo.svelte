<script>
  import { G, adulto, buscar, enEquipo, pedir, puestoDe } from './granja.svelte.js'
  import { I } from './iconos.js'
  import { signo } from './dibujos.js'
  import Animal from './Animal.svelte'
  import Selector from './Selector.svelte'
  let para = $state(-1)
  const ICONO = { Tierra: 'ambar', Rayo: 'energia', Agua: 'conchas', Aire: 'calor', Insecto: 'xp', Planta: 'comida' }
  const sinHuevos = $derived(!G.e.granja.huevos.some((h) => h.faltan))
  const pega = (d) => (!adulto(d) ? 'Todavía es una cría' : enEquipo(d) >= 0 ? 'Está en tu equipo de pelea' : puestoDe(d) >= 0 ? 'Ya está trabajando' : '')
  const ritmo = (n) => (Number.isInteger(n) ? n : n.toFixed(1).replace('.', ','))
</script>

<p class="lema">Tus dinosaurios siguen trabajando aunque cierres el juego, hasta 8 horas sin recoger. Los del elemento del puesto rinden la mitad más.</p>
<div class="puestos">
  {#each G.e.puestos as p, i}
    <section class="panel" style="--m:var(--{p.elemento})">
      <header><span class="dibujo">{@html I(ICONO[p.elemento])}</span><div><h2>{p.nombre}</h2><small>Da {p.da} · <svg class="signo" style="background:var(--{p.elemento})" viewBox="-11 -11 22 22" aria-hidden="true">{@html signo(p.elemento)}</svg> {p.elemento}{G.e.evento === p.elemento ? ' · ¡hoy el doble!' : ''}</small></div></header>
      <div class="cuadrilla">
        {#each { length: 4 } as _, k}{@const d = buscar(p.trabajadores[k])}
          {#if d}<button class="obrero" disabled={G.ocupado} title="{d.nombre}: pulsa para que descanse" aria-label="Que descanse {d.nombre}" onclick={() => pedir('Trabajo', { id: d.id, puesto: null })}><Animal {d} solo /></button>
          {:else}<button class="obrero libre" disabled={G.ocupado} aria-label="Añadir a {p.nombre}" onclick={() => (para = i)}>+</button>{/if}
        {/each}
      </div>
      <div class="cuenta"><span class="medidor"><i style="width:{p.tope ? Math.min(100, (100 * p.listo) / p.tope) : 0}%"></i><em>{p.listo}{p.tope ? ` de ${p.tope}` : ''}</em></span><small>{p.por_hora ? `${ritmo(p.por_hora)} por hora` : 'Sin trabajadores'}</small></div>
      <div class="grupo"><button class="suave" disabled={G.ocupado || p.trabajadores.length > 3} onclick={() => pedir('Llenar', { puesto: i })}>Completar</button><button class="verde" disabled={G.ocupado || !p.listo || (p.elemento === 'Aire' && sinHuevos)} title={p.elemento === 'Aire' && sinHuevos ? 'No hay huevos que calentar' : ''} onclick={() => pedir('Cobrar', { puesto: i })}>Recoger</button></div>
    </section>
  {/each}
</div>

{#if para >= 0}<Selector titulo="¿Quién va a: {G.e.puestos[para].nombre}?" inicial={G.e.puestos[para].elemento} {pega} cerrar={() => (para = -1)} elegir={(d) => { pedir('Trabajo', { id: d.id, puesto: para }); para = -1 }} />{/if}

<style>
  .lema { text-align: center; margin: 0 0 .8rem; color: #fff; font-weight: 800; -webkit-text-stroke: 4px var(--tinta); paint-order: stroke fill; }
  .puestos { display: grid; grid-template-columns: repeat(auto-fit, minmax(22rem, 1fr)); gap: 1rem; }
  header { display: flex; align-items: center; gap: .7rem; margin: -.3rem 0 .5rem; } .dibujo { width: 3.6rem; height: 3.6rem; padding: .3rem; flex: none; border-radius: 50%; border: 3px solid var(--tinta); background: color-mix(in oklab, var(--m) 70%, #fff); }
  .cuadrilla { display: grid; grid-template-columns: repeat(4, 1fr); gap: .4rem; padding: .5rem; border-radius: 14px; border: 3px solid var(--tinta); background: linear-gradient(#bfe6ee 0 42%, color-mix(in oklab, var(--m) 60%, #9ac96a) 42%); }
  .obrero { padding: 0; height: 4.4rem; background: none; border: 0; box-shadow: none; display: grid; align-items: end; } .obrero:disabled { opacity: 1; filter: none; } .obrero.libre { border: 3px dashed var(--tinta); border-radius: 12px; background: #fff6; font-size: 1.8rem; place-items: center; opacity: .8; }
  .cuenta { display: flex; gap: .7rem; align-items: center; margin: .5rem 0; } .cuenta small { white-space: nowrap; } .medidor { flex: 1; position: relative; height: 1.4rem; background: #d9bd8d; border: 2.5px solid var(--tinta); border-radius: 10px; overflow: hidden; } .medidor i { position: absolute; inset: 0 auto 0 0; background: linear-gradient(color-mix(in oklab, var(--m) 70%, #fff), var(--m)); } .medidor em { position: absolute; inset: 0; text-align: center; font: 800 .85rem/1.15rem var(--letra); }
  .grupo { display: flex; gap: .5rem; } .grupo button { flex: 1; }
</style>
