<script>
  import { HUECOS } from './juego.js'
  import { signo } from './dibujos.js'
  let { d, cat } = $props()
  const ficha = (id) => cat.cartas.find((x) => x.id === id) ?? cat.nucleos.find((x) => x.id === id)
  const filas = $derived([d.genes.cuerpo, ...d.genes.piezas, d.genes.nucleo].map((par, i) => par.map((x) => (i ? { nombre: ficha(x).nombre, m: ficha(x).material } : { nombre: x, m: x }))))
</script>

<table>
  <thead><tr><th></th><th>Se ve</th><th>Oculto</th></tr></thead>
  <tbody>{#each filas as par, i}
    <tr><th>{['Cuerpo', ...HUECOS, 'Núcleo'][i]}</th>{#each par as x, k}<td class={{ oculto: k }}><svg viewBox="-11 -11 22 22" style="background:var(--{x.m})" role="img" aria-label={x.m}>{@html signo(x.m)}</svg>{x.nombre}{#if !k && i && d.mutaciones.includes(i)}<em title="Mutación: no viene de sus padres">★</em>{/if}</td>{/each}</tr>
  {/each}</tbody>
</table>

<style>
  table { width: 100%; border-collapse: collapse; font-size: .84rem; line-height: 1.2; } th { text-align: left; color: var(--apagado); padding: .15rem .3rem .15rem 0; } td { padding: .15rem .3rem .15rem 0; font-weight: 700; } .oculto { opacity: .72; font-weight: 600; }
  svg { width: 1.15rem; height: 1.15rem; border-radius: 50%; border: 1.5px solid var(--tinta); vertical-align: -.28rem; margin-right: .25rem; } em { color: #d58a00; font-style: normal; margin-left: .2rem; }
</style>
