<script>
  // Un dinosaurio suelto: pasea, salta y se queda quieto a su aire.
  import Dino from './Dino.svelte'
  let { d, espejo = false, rango = 16 } = $props()
  let x = $state(0) // desplazamiento, en % de su ancho
  let dura = $state(0)
  let mira = $state(null) // hacia dónde mira mientras anda
  let gesto = $state('')

  $effect(() => {
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return
    let reloj, lugar = 0
    const luego = (f, ms) => (reloj = setTimeout(f, ms))
    const descansar = () => { gesto = ''; mira = null; luego(actuar, 1200 + Math.random() * 3200) }
    function actuar() {
      const azar = Math.random()
      if (azar < 0.55) {
        const destino = lugar > 0 ? -rango * Math.random() : rango * (0.3 + Math.random() * 0.7)
        dura = 500 + Math.abs(destino - lugar) * 55
        mira = destino < lugar
        x = lugar = destino
        gesto = 'anda'
        luego(descansar, dura)
      } else if (azar < 0.82) { gesto = 'salta'; luego(descansar, 850) } else { gesto = 'festeja'; luego(descansar, 1900) }
    }
    luego(actuar, 400 + Math.random() * 2600)
    return () => clearTimeout(reloj)
  })
</script>

<span class="paseo" style="transform:translateX({x}%);transition-duration:{dura}ms"><Dino {...d} espejo={mira ?? espejo} {gesto} /></span>

<style>.paseo { will-change: transform; display: block; transition: transform linear; }</style>
