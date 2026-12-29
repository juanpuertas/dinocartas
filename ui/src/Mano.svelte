<script>
  import { ERRORES } from './juego.js'
  import Carta from './Carta.svelte'
  import { sonar } from './sonido.svelte.js'
  let { vista, plan = $bindable(), error = $bindable(), mira = $bindable(null), bloqueada } = $props()

  const mias = $derived(vista.criaturas[vista.lado])
  const cartaDe = (k) => mias[k.criatura].cartas[k.hueco]
  // La carta que se mira, o si no la última elegida, enseña a qué rivales les sienta bien o mal.
  let encima = $state(null)
  $effect(() => { const c = !bloqueada && [encima, ...plan.map((id) => vista.mano.find((x) => x.id === id)).reverse()].map((k) => k && cartaDe(k)).find((x) => x?.ataque); mira = c ? { lado: vista.lado, material: c.material, criatura: mias.findIndex((m) => m.cartas.includes(c)) } : null; return () => (mira = null) })
  const elegidas = $derived(vista.mano.filter((k) => plan.includes(k.id)))

  // Mantener el dedo sobre una carta la enseña en grande; al soltar no la elige.
  let grande = $state(null)
  let espera
  const apretar = (e, k) => { if (e.pointerType === 'mouse') return; clearTimeout(espera); espera = setTimeout(() => { grande = k; navigator.vibrate?.(12) }, 380) }
  const soltar = () => { clearTimeout(espera); setTimeout(() => (grande = null)) }

  function alternar(k) {
    if (grande) return
    error = ''
    const c = cartaDe(k)
    const gastado = elegidas.reduce((s, x) => s + cartaDe(x).coste, 0)
    if (plan.includes(k.id)) plan = plan.filter((x) => x !== k.id)
    else if (vista.bloqueadas?.includes(k.id)) error = ERRORES.Bloqueada
    else if (elegidas.filter((x) => x.criatura === k.criatura).length >= 4) error = ERRORES.DemasiadasCartas
    else if (gastado + c.coste > vista.energia[vista.lado]) error = ERRORES.SinEnergia
    else plan = [...plan, k.id]
    sonar(error ? 'error' : plan.includes(k.id) ? 'tomar' : 'soltar')
  }
</script>

<div class="mano">
  {#each vista.mano as k, n (k.id)}
    {@const giro = n - (vista.mano.length - 1) / 2}
    <div class={['naipe', { elegida: plan.includes(k.id) }]} style="--g:{giro}" role="presentation" onpointerdown={(e) => apretar(e, k)} oncontextmenu={(e) => e.preventDefault()} onpointerenter={() => (encima = k)} onpointerleave={() => (encima = null)}><Carta piedra data-suena="" c={cartaDe(k)} pie="{mias[k.criatura].nombre} · {cartaDe(k).hueco}" orden={plan.indexOf(k.id) + 1} elegida={plan.includes(k.id)} prohibida={vista.bloqueadas?.includes(k.id)} disabled={bloqueada} onclick={() => alternar(k)} /></div>
  {/each}
</div>
<svelte:window onpointerup={soltar} onpointercancel={soltar} />
{#if grande}<div class="lupa"><div><Carta piedra c={cartaDe(grande)} pie="{mias[grande.criatura].nombre} · {cartaDe(grande).hueco}" /></div></div>{/if}

<style>
  .lupa { position: fixed; inset: 0; z-index: 30; display: grid; place-items: center; background: #1f2b1f80; pointer-events: none; } .lupa div { width: 9.4rem; height: 13rem; zoom: 2; }
  /* Abanico: si no caben, se montan unas sobre otras y la que se mira sale entera. */
  .mano { display: flex; justify-content: center; height: 13rem; }
  .naipe { flex: 0 1 8.9rem; min-width: 0; transform-origin: 50% 160%; transform: translateY(calc(var(--g) * var(--g) * .1rem)) rotate(calc(var(--g) * 1.8deg)); transition: transform .16s; } .naipe:last-child { flex-shrink: 0; }
  .naipe > :global(.carta) { width: 8.9rem; }
  .naipe.elegida { transform: translateY(-1.5rem) rotate(calc(var(--g) * 1.8deg)); z-index: 2; } .naipe:hover, .naipe:focus-within { transform: translateY(-1.7rem); z-index: 3; }
</style>
