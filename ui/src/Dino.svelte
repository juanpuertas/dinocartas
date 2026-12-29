<script>
  import { dibujarDino } from './dibujos.js'
  import { TONOS } from './especies.js'
  import { JEFES, TINTAS_JEFE } from './jefes.js'
  let { cuerpo, piezas, nucleo, caido = false, espejo = false, aspecto = '', skin = '', gesto = '' } = $props()
  const fase = -(Math.random() * 5).toFixed(2) // para que no respiren todos a la vez
  const jefe = $derived(Object.hasOwn(JEFES, aspecto))
  const dibujo = $derived(jefe ? JEFES[aspecto](caido) : dibujarDino(cuerpo, piezas, nucleo, caido, skin))
</script>

<svg style="--fase:{fase}s;--tinta:{jefe ? TINTAS_JEFE[aspecto] : TONOS[cuerpo].tinta}" class={['dino', { espejo, caido }, !caido && gesto]} viewBox="-22 -22 254 200" role="img" aria-label={jefe ? 'Jefe' : `Dinosaurio de ${cuerpo}`}>{@html dibujo}</svg>
