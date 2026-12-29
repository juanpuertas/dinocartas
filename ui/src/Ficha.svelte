<script>
  // Estadísticas de un dinosaurio y contra qué tipos va bien o mal.
  import { TIPOS } from './juego.js'
  import { signo } from './dibujos.js'
  /** `ahora`: estadísticas en mitad de una pelea. Sin ellas se enseñan las del cuerpo más lo que sume el núcleo. */
  let { cuerpo, nucleo = null, ahora = null } = $props()
  const tipo = $derived(TIPOS.lista.find((t) => t.nombre === cuerpo))
  const b = $derived({ ...tipo.atributos, vida: tipo.atributos.vida * 10 })
  const suma = $derived({ velocidad: nucleo?.pasiva.Veloz ?? 0, moral: nucleo?.pasiva.Moral ?? 0 })
  const filas = $derived([['vida', 'Vida', 600, 'Lo que aguanta antes de caer o entrar en last stand'], ['velocidad', 'Velocidad', 70, 'Quien tiene más, actúa antes'], ['skill', 'Skill', 60, 'Más daño en los combos y más ventaja de tipo'], ['moral', 'Moral', 70, 'Más críticos y más barras de last stand']]
    .map(([k, n, tope, que]) => ({ k, n, que, v: ahora ? ahora[k] : b[k] + (suma[k] ?? 0), mas: ahora ? ahora[k] - b[k] : (suma[k] ?? 0), tope })))
  const barras = $derived(ahora ? ahora.barras : TIPOS.barras[b.moral + suma.moral])
</script>

{#snippet lista(ms)}{#each ms as m}<span class="tipo"><svg class="signo" style="background:var(--{m})" viewBox="-11 -11 22 22" aria-hidden="true">{@html signo(m)}</svg>{m}</span>{/each}{/snippet}

<dl>
  {#each filas as f}<div title={f.que}><dt>{f.n}</dt><dd class={f.k}><i style="width:{Math.min(100, (100 * f.v) / f.tope)}%"></i></dd><b>{f.v}{#if f.mas}<em class={{ baja: f.mas < 0 }}>{f.mas > 0 ? '+' : ''}{f.mas}</em>{/if}</b></div>{/each}
  <div title="Aguante extra con la vida a cero"><dt>Last stand</dt><span class="rayas" role="img" aria-label="{barras} barras">{#each { length: barras } as _}<i></i>{/each}</span></div>
</dl>
<p><b class="si">▲ Fuerte</b>{@render lista(tipo.fuerte)}</p>
<p><b class="no">▼ Débil</b>{@render lista(tipo.debil)}</p>

<style>
  dl { margin: 0 0 .4rem; display: grid; gap: .22rem; } dl > div { display: grid; grid-template-columns: 5.4rem 1fr 4.3rem; align-items: center; gap: .5rem; font-size: .92rem; } dt { font-weight: 800; }
  dd { margin: 0; height: .8rem; background: #d9bd8d; border: 2px solid var(--tinta); border-radius: 7px; overflow: hidden; } dd i { display: block; height: 100%; background: #6dbb47; } .velocidad i { background: #40b9dc; } .skill i { background: #a294ef; } .moral i { background: #f39a22; }
  dl b { text-align: right; white-space: nowrap; } em { font-style: normal; font-size: .8rem; color: #3f8a2c; margin-left: .25rem; } .baja { color: #b8301c; }
  .rayas { display: flex; gap: .2rem; } .rayas i { width: 1.1rem; height: .8rem; border: 2px solid var(--tinta); border-radius: 4px; background: linear-gradient(#ffd45e, #f0702c); }
  p { display: flex; flex-wrap: wrap; align-items: center; gap: .2rem .6rem; margin: .15rem 0; font-size: .92rem; font-weight: 700; } p b { width: 5.4rem; } .si { color: #3f8a2c; } .no { color: #b8301c; } .tipo { white-space: nowrap; }
</style>
