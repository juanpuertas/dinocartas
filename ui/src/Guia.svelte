<script>
  // Tipos, estadísticas y last stand, en una sola hoja.
  import { ESTADOS, TIPOS } from './juego.js'
  import { signo } from './dibujos.js'
  import Hoja from './Hoja.svelte'
  let { cerrar } = $props()
</script>

{#snippet tipo(m)}<span><svg class="signo" style="background:var(--{m})" viewBox="-11 -11 22 22" aria-hidden="true">{@html signo(m)}</svg>{m}</span>{/snippet}

<Hoja titulo="Guía de pelea" {cerrar} ancha>
  <div class="dos">
    <section>
      <h3>Tipos</h3>
      <p>Cuenta el tipo de la <b>carta</b> (su color) contra el tipo del <b>dinosaurio</b> que la recibe. La ventaja ronda el 16 % y crece con el Skill.</p>
      <table><thead><tr><th>Tipo</th><th class="si">▲ Pega más a</th><th class="no">▼ Pega menos a</th></tr></thead>
        <tbody>{#each TIPOS.lista as t}<tr><th>{@render tipo(t.nombre)}</th><td>{#each t.fuerte as m}{@render tipo(m)}{/each}</td><td>{#each t.debil as m}{@render tipo(m)}{/each}</td></tr>{/each}</tbody></table>
    </section>
    <section>
      <h3>Estadísticas</h3>
      <ul>
        <li><b>Vida:</b> lo que aguanta.</li>
        <li><b>Velocidad:</b> quien tiene más, actúa antes.</li>
        <li><b>Skill:</b> más daño al combinar 2 o más cartas del mismo dinosaurio, y más ventaja de tipo.</li>
        <li><b>Moral:</b> más golpes críticos y más barras de last stand. El estado Animado la sube.</li>
      </ul>
      <h3>Last stand</h3>
      <ul>
        <li>Un golpe tumba del todo solo si llega al <b>120 % de la vida que queda</b>. Si no llega, el dinosaurio se queda a cero, pero sigue peleando.</li>
        <li>Suele tener de 1 a 3 barras, según su moral. Animado puede darle más.</li>
        <li>Cada golpe que recibe le quita <b>2 barras</b>. Si el escudo lo para entero, ninguna.</li>
        <li>Cada carta que juega le cuesta <b>1 barra</b>. El veneno y otros daños, también 1.</li>
        <li>En last stand no se puede curar. Sin barras, cae.</li>
      </ul>
    </section>
    <section>
      <h3>Lo que dicen las cartas</h3>
      <ul>
        <li><b>Juega otra carta:</b> el mismo dinosaurio usa más cartas en la ronda.</li>
        <li><b>Un aliado juega una carta de su elemento:</b> otro dinosaurio de tu equipo usa una carta del mismo color.</li>
        <li><b>Familias:</b> Embestida, Molinillo, Tuerca, Antena y Anémona son cartas que mejoran juntas.</li>
        <li><b>Cuerpo a cuerpo, A distancia o Apoyo:</b> algunos estados y reflejos solo afectan a uno. Las de Apoyo no atacan y nunca fallan.</li>
        <li>Lo que dura <b>toda la ronda</b> vale desde que se enseñan las cartas, aunque su dueño actúe más tarde.</li>
      </ul>
    </section>
    <section>
      <h3>Estados</h3>
      <p>En la pelea, toca la etiqueta de un dinosaurio para ver los suyos.</p>
      <ul class="estados">{#each ESTADOS as e}<li class={{ malo: e.negativo }}><b>{e.nombre}:</b> {e.explica}.</li>{/each}</ul>
    </section>
  </div>
</Hoja>

<style>
  .dos { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(24rem, 100%), 1fr)); gap: 1.2rem 1.6rem; } h3 { margin: 0 0 .3rem; } p { margin: 0 0 .5rem; } ul { margin: 0 0 .8rem; padding-left: 1.2rem; } li { margin-bottom: .25rem; } .estados { list-style: none; padding: 0; } .estados li { padding-left: .5rem; border-left: 5px solid #5fae3c; } .estados .malo { border-color: #c43f2c; }
  table { width: 100%; border-collapse: collapse; } th, td { text-align: left; padding: .32rem .3rem; border-bottom: 2px solid #d9bd8d; } td span { display: inline-block; margin-right: .6rem; white-space: nowrap; } .si { color: #3f8a2c; } .no { color: #b8301c; }
</style>
