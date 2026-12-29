<script>
  import { ACABADOS } from './acabados.js'
  import { ADULTO, G, PUESTOS, adulto, buscar, enEquipo, pedir, puestoDe } from './granja.svelte.js'
  import { COMIDAS, I, plato } from './iconos.js'
  import { MATERIALES } from './juego.js'
  import { signo } from './dibujos.js'
  import Animal from './Animal.svelte'
  import Ficha from './Ficha.svelte'
  import Genes from './Genes.svelte'
  let { cat, premios, ir, inicial = 0 } = $props()
  const g = $derived(G.e.granja)
  // svelte-ignore state_referenced_locally
  let elegido = $state(buscar(inicial)?.id ?? G.e.granja.equipo[0])
  const d = $derived(buscar(elegido) ?? g.dinos[0])
  // svelte-ignore state_referenced_locally
  let filtro = $state(inicial && buscar(inicial)?.padres ? 'Crías' : buscar(G.e.granja.equipo[0]).genes.cuerpo[0])
  let seguro = $state(false)
  const pasa = (x, f) => f === 'Todos' || (f === 'Crías' ? !!x.padres : x.genes.cuerpo[0] === f)
  const vistos = $derived(g.dinos.filter((x) => pasa(x, filtro)))
  const elemento = $derived(d.genes.cuerpo[0])
  const edad = $derived(adulto(d) ? 'Adulto' : d.edad ? 'Joven' : 'Recién nacido')
  const trabaja = $derived(puestoDe(d))
  const elegir = (x) => { elegido = x.id; seguro = false }
</script>

<div class="dos">
  <section class="panel">
    <div class="pestanas">{#each [...MATERIALES, 'Crías', 'Todos'] as m}<button class="suave" aria-pressed={filtro === m} onclick={() => (filtro = m)}>{#if MATERIALES.includes(m)}<svg class="signo" style="background:var(--{m})" viewBox="-11 -11 22 22" aria-hidden="true">{@html signo(m)}</svg>{/if}{m} <small>{g.dinos.filter((x) => pasa(x, m)).length}</small></button>{/each}</div>
    <div class="rebano">{#each vistos as x (x.id)}<Animal d={x} elegido={x.id === elegido} onclick={() => elegir(x)} />{:else}<p>Todavía no hay ninguna. Junta a una pareja en Crianza.</p>{/each}</div>
  </section>

  <aside class="panel ficha">
    {#key d.id}<input class="nombre" aria-label="Nombre" maxlength="16" value={d.nombre} onchange={(e) => pedir('Nombrar', { id: d.id, nombre: e.currentTarget.value })} />{/key}
    <div class="escaparate" style="--m:var(--{elemento})"><Animal {d} solo mimar /></div>
    <p class="datos">{d.sexo} · {edad} · {d.padres ? `Generación ${d.generacion}` : 'Puro'}<span class="cor" role="img" aria-label="Cariño: {d.carino} de 5">{#each { length: 5 } as _, i}<i class={{ si: i < d.carino }}>♥</i>{/each}</span></p>
    {#if !adulto(d)}<p class="nota">Le faltan {ADULTO - d.edad} comidas para ser adulto.</p>{/if}

    <h3>Estadísticas</h3>
    <Ficha cuerpo={elemento} nucleo={cat.nucleos.find((n) => n.id === d.genes.nucleo[0])} />

    <h3>Dar de comer</h3>
    <div class="comer">{#each MATERIALES as m, i}<button class={['suave', { favorita: m === elemento }]} disabled={G.ocupado || !g.comida[i]} title="{COMIDAS[m]}{m === elemento ? ': su preferida, da el doble de cariño' : ''}" aria-label={COMIDAS[m]} onclick={() => pedir('Comer', { id: d.id, comida: m })}>{@html plato(m)}<small>{g.comida[i]}</small></button>{/each}</div>
    <p class="nota">{d.antojo ? `Comió ${COMIDAS[d.antojo].toLowerCase()}: pasa con más facilidad sus genes de ${d.antojo}.` : 'Lo último que coma influye en los genes que pasa.'}</p>

    {#if adulto(d)}
      <h3>Equipo de pelea</h3>
      <div class="grupo">{#each PUESTOS as p, i}<button class="suave" aria-pressed={enEquipo(d) === i} disabled={G.ocupado || enEquipo(d) === i} title="Ahora está {buscar(g.equipo[i])?.nombre}" onclick={() => pedir('Equipo', { hueco: i, id: d.id }, `${d.nombre} pelea en ${p.toLowerCase()}`)}>{p}</button>{/each}</div>
      <h3>Trabajo</h3>
      {#if enEquipo(d) >= 0}<p class="nota">Está en tu equipo de pelea. Pon a otro en su lugar para que pueda trabajar.</p>
      {:else}<select aria-label="Trabajo" value={trabaja} onchange={(e) => { const n = +e.currentTarget.value; pedir('Trabajo', { id: d.id, puesto: n < 0 ? null : n }, n < 0 ? `${d.nombre} descansa` : `${d.nombre} trabaja en: ${G.e.puestos[n].nombre}`) }}>
        <option value={-1}>Descansando</option>{#each G.e.puestos as p, i}<option value={i} disabled={p.trabajadores.length >= 4 && i !== trabaja}>{p.nombre}: {p.da}{p.elemento === elemento ? ' (se le da bien)' : ''}{p.trabajadores.length >= 4 ? ' · completo' : ''}</option>{/each}</select>{/if}
      <h3>Acabado</h3>
      <select aria-label="Acabado" value={d.skin} onchange={(e) => pedir('Vestir', { id: d.id, skin: e.currentTarget.value })}><option value="">Normal</option>{#each Object.entries(ACABADOS) as [id, [n, como]]}<option value={id} disabled={!premios.includes(id)}>{premios.includes(id) ? n : `${n} — ${como}`}</option>{/each}</select>
    {/if}
    <h3>Genes</h3>
    <Genes {d} {cat} />
    {#if d.padres}<p class="nota">Padre: {buscar(d.padres[0])?.nombre ?? 'se fue'} · Madre: {buscar(d.padres[1])?.nombre ?? 'se fue'}{d.mutaciones.length ? ' · ★ mutación' : ''}</p>{/if}
    <div class="grupo fin">
      <button class="verde" disabled={!adulto(d)} onclick={() => ir('crianza', d.id)}>{@html I('crianza')}Criar</button>
      {#if d.padres}{#if seguro}<button disabled={G.ocupado} onclick={() => { seguro = false; pedir('Despedir', { id: d.id }, `${d.nombre} se ha ido`) }}>Sí, despedir</button><button class="suave" onclick={() => (seguro = false)}>No</button>{:else}<button class="suave" onclick={() => (seguro = true)}>Despedir</button>{/if}{/if}
    </div>
  </aside>
</div>

<style>
  .dos { display: grid; grid-template-columns: 1fr 23.5rem; gap: 1.1rem; align-items: start; }
  .ficha { position: sticky; top: 0; max-height: calc(100vh - 7.6rem); overflow-y: auto; }
  .nombre { width: 100%; font: 400 1.4rem var(--titular); text-align: center; }
  .escaparate { margin: .5rem 0 .3rem; padding: .3rem 2.6rem; border: 3px solid var(--tinta); border-radius: 18px; background: radial-gradient(circle at 50% 35%, #fffdf0, color-mix(in oklab, var(--m) 55%, #fff3d6)); }
  .datos { display: flex; justify-content: space-between; font-weight: 800; margin: 0; } .nota { font-size: .86rem; color: var(--apagado); margin: .3rem 0; } h3 { margin: .7rem 0 .3rem; }
  .cor i { font-style: normal; color: #0002; } .cor .si { color: #e0473a; }
  .comer { display: grid; grid-template-columns: repeat(6, 1fr); gap: .3rem; } .comer button { padding: .15rem .1rem 0; display: grid; justify-items: center; } .comer :global(.icono) { width: 2.1rem; } .comer .favorita { background: #ffdf8f; }
  .grupo { display: flex; flex-wrap: wrap; gap: .4rem; } .grupo button { flex: 1; padding: .35rem .5rem; font-size: .98rem; } .grupo :global(.icono) { width: 1.8rem; margin: -.4rem .3rem -.4rem 0; vertical-align: middle; } .fin { margin-top: .8rem; } select { width: 100%; }
</style>
