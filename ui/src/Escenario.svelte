<script>
  import { onMount } from 'svelte'
  import { ESTADOS, TIPOS, caido } from './juego.js'
  import { crearAtaques } from './ataques.js'
  import Dino from './Dino.svelte'
  import Fondo from './Fondo.svelte'
  import { DEFS_RELIQUIAS, HUESO, IC, medallon, peana } from './reliquias.js'
  import { sonar } from './sonido.svelte.js'
  let { criaturas, registro, fondo = 'taller', frente = [0, 0], ganador = null, mira = null, ver = null, previsto = null } = $props()
  /** Cómo le sienta a un rival la carta que se está mirando. */
  const efecto = (l, c) => { if (!mira || l === mira.lado || caido(c)) return ''; const t = TIPOS.lista.find((x) => x.nombre === mira.material); return t.fuerte.includes(c.cuerpo) ? 'si' : t.debil.includes(c.cuerpo) ? 'no' : '' }

  const suyo = (l, i) => mira?.lado === l && mira.criatura === i
  let senalado = $state('') // dinosaurio cuyo medallón se está mirando, o al revés
  const senalar = (l, i) => ({ onpointerenter: () => (senalado = l + '-' + i), onpointerleave: () => (senalado = '') })
  // Mientras se elige, el orden previsto; durante la ronda, el real y detrás los que no juegan.
  const turnos = $derived.by(() => {
    if (previsto) return previsto
    const resto = [0, 1].flatMap((l) => [0, 1, 2].map((i) => [l, i])).filter(([l, i]) => !caido(criaturas[l][i]) && !orden.some(([a, b]) => a === l && b === i))
    return [...orden, ...resto]
  })
  const puestoDe = (l, i) => turnos.findIndex(([a, b]) => a === l && b === i) + 1

  let escena, capa, lienzo, fx
  const figuras = $state([[], []])
  let orden = $state([])
  let turno = $state(-1)
  let cartel = $state('')
  let oscuro = $state(false)
  let actual = null // { lado, criatura, carta, golpes } de la última carta jugada
  const quieto = matchMedia('(prefers-reduced-motion: reduce)').matches
  const esperar = (ms) => new Promise((r) => setTimeout(r, ms))
  // Gesto de cada dinosaurio (ver estilo.css). Con `ms` vuelve solo a su sitio.
  const gestos = $state([['', '', ''], ['', '', '']])
  function gesto(l, i, g, ms) { gestos[l][i] = g; if (ms) setTimeout(() => { if (gestos[l][i] === g) gestos[l][i] = '' }, ms) }
  // Los dos equipos entran caminando.
  onMount(() => {
    fx = crearAtaques(lienzo)
    if (quieto) return
    criaturas.forEach((bando, l) => bando.forEach((c, i) => {
      if (caido(c)) return
      const ms = 900 + i * 220
      gesto(l, i, 'anda', ms)
      figuras[l][i].animate([{ transform: `translateX(${l ? 46 : -46}cqw)` }, { transform: 'none' }], { duration: ms, easing: 'ease-out' })
    }))
  })
  const ids = (c) => c.cartas.map((k) => k.id)

  function centro(l, i) {
    const a = figuras[l][i].getBoundingClientRect(), b = escena.getBoundingClientRect()
    return [a.left - b.left + a.width / 2, a.top - b.top + a.height / 2]
  }
  function poner(clase, x, y, texto, cuadros, ms) {
    if (!capa) return
    const n = document.createElement('span')
    n.className = clase
    n.textContent = texto
    n.style.left = x + 'px'
    n.style.top = y + 'px'
    capa.append(n)
    n.animate(cuadros, { duration: ms, easing: 'ease-out', fill: 'forwards' })
    setTimeout(() => n.remove(), ms)
    return n
  }
  const flotar = (l, i, texto, clase, ms) => {
    const [x, y] = centro(l, i)
    poner('numero ' + clase, x, y - 30, texto, [{ transform: 'translate(-50%,0) scale(.6)' }, { transform: 'translate(-50%,-26px) scale(1.15)', offset: .25 }, { transform: 'translate(-50%,-60px)', opacity: 0 }], ms * 2.6)
  }
  function retazos(x, y, material, n, ms) {
    if (quieto) return
    for (let k = 0; k < n; k++) {
      const a = Math.random() * 6.28, d = 40 + Math.random() * 70
      const s = poner('retazo', x, y, '', [{ transform: 'rotate(0)' }, { transform: `translate(${Math.cos(a) * d}px,${Math.sin(a) * d}px) rotate(${a * 200}deg) scale(.2)`, opacity: 0 }], ms * 1.6)
      if (s) s.style.background = `var(--${material})`
    }
  }

  /** Sacude la pantalla. `n` son píxeles. */
  function temblor(n, ms) {
    const pasos = Array.from({ length: 7 }, (_, i) => { const q = n * (1 - i / 7); return { transform: `translate(${(Math.random() * 2 - 1) * q}px, ${(Math.random() * 2 - 1) * q}px) scale(1.012)` } })
    escena.animate([{ transform: 'none' }, ...pasos, { transform: 'none' }], { duration: ms })
  }
  // Cómo embiste con cada parte: [altura del salto, giro en vueltas, retroceso].
  const EMBISTE = { Cabeza: [0, 0, 44], Manos: [120, 0, 26], Lomo: [70, 1, 30], Cola: [36, -.5, 20] }
  /** Lleva el ataque hasta el blanco; al volver, es el momento del impacto. */
  async function atacar(e, ms) {
    const { lado, criatura, carta } = actual
    const a = centro(lado, criatura), b = centro(e.lado, e.criatura), s = lado ? -1 : 1
    const primero = !actual.golpes++
    if (quieto) return
    const lejos = carta.accion === 'Distancia', figura = figuras[lado][criatura], m = carta.material
    if (primero && ms > 150) {
      fx.carga(m, a, ms * .75)
      figura.animate([{ transform: 'none' }, { transform: `translateX(${-14 * s}px) scale(1.1, .86)`, offset: .7 }, { transform: 'none' }], { duration: ms * .8, easing: 'ease-in-out' })
      await esperar(ms * .7)
      if (!escena) return
    }
    if (lejos) {
      sonar('lanzar'); gesto(lado, criatura, 'ataca', 500)
      const vuelo = ms * (primero ? 1.15 : .7)
      figura.animate([{ transform: 'none' }, { transform: `translateX(${22 * s}px) rotate(${7 * s}deg)`, offset: .2 }, { transform: `translateX(${-12 * s}px)`, offset: .45 }, { transform: 'none' }], { duration: vuelo })
      fx.lanza(m, [a[0] + 46 * s, a[1] - 12], b, vuelo)
      return esperar(vuelo)
    }
    sonar('juega'); gesto(lado, criatura, 'anda', ms * .7)
    const [alto, vueltas, atras] = EMBISTE[carta.hueco], T = ms * 2.1, w = figura.offsetWidth * .6
    const dx = b[0] - a[0] - w * s, dy = b[1] - a[1], r = vueltas * 360 * s
    figura.animate([
      { transform: 'none', zIndex: 5, easing: 'ease-out' },
      { transform: `translateX(${-atras * s}px) scale(1.08, .9)`, offset: .14, easing: 'ease-in' },
      { transform: `translate(${dx * .55}px, ${dy * .55 - alto}px) rotate(${r * .5}deg) scale(.96, 1.06)`, offset: .32, easing: 'ease-in' },
      { transform: `translate(${dx}px, ${dy}px) rotate(${r}deg) scale(1.16, .92)`, offset: .46, zIndex: 5 },
      { transform: `translate(${dx - 12 * s}px, ${dy}px) rotate(${r}deg)`, offset: .62, easing: 'ease-in-out' },
      { transform: `translate(${dx * .4}px, ${dy * .4 - 34}px) rotate(${r}deg)`, offset: .82 },
      { transform: `rotate(${r}deg)` },
    ], { duration: T })
    fx.estela(m, () => centro(lado, criatura), T * .5)
    await esperar(T * .4)
    if (!escena) return
    gesto(lado, criatura, 'ataca', 500); sonar('tajo')
    fx.tajo(carta.hueco, m, b, s, ms)
    await esperar(T * .06)
  }

  // El golpe suena en el impacto, dentro de su caso.
  const SUENA = { Ronda: 'ronda', Combo: 'combo', Escudo: 'escudo', Estado: 'estado', Cura: 'cura', Presion: 'vapor', Valvula: 'vapor', Apagon: 'apagon', Vapor: 'vapor', Descarga: 'trueno', Viento: 'viento', Marea: 'marea', Nudos: 'combo', Vuela: 'viento', RompeCalma: 'critico', Soplo: 'viento', Hilos: 'golpe:Insecto', Grieta: 'rocas', Recompone: 'cura', Rocas: 'rocas', Limpia: 'aviso', Descarta: 'viento', Esfuerzo: 'golpe:Tierra', Espinas: 'golpe:Planta', Desgaste: 'estado', Falla: 'falla', Caida: 'caida' }
  /** Representa un evento; `aplicar` actualiza vida y escudo en el momento del impacto. */
  export async function mostrar(e, aplicar, ms) {
    if (e.tipo === 'Orden') { orden = e.turnos; turno = -1 }
    if (e.tipo === 'Juega' || e.tipo === 'Falla') turno = orden.findIndex(([l, i]) => l === e.lado && i === e.criatura)
    if (!ms || !escena) return aplicar()
    const hay = e.criatura !== undefined
    if (SUENA[e.tipo]) sonar(SUENA[e.tipo])
    switch (e.tipo) {
      case 'Ronda': cartel = `Ronda ${e.numero}`; aplicar(); await esperar(ms * 1.4); cartel = ''; return
      case 'Juega': {
        actual = { ...e, golpes: 0, carta: criaturas[e.lado][e.criatura].cartas.find((k) => k.nombre === e.carta) }
        const [x, y] = centro(e.lado, e.criatura)
        poner('rotulo', x, y - 84, e.carta, [{ opacity: 0, transform: 'translate(-50%,8px)' }, { opacity: 1, transform: 'translate(-50%,0)', offset: .15 }, { opacity: 1, transform: 'translate(-50%,0)', offset: .8 }, { opacity: 0, transform: 'translate(-50%,0)' }], ms * 3)
        aplicar(); await esperar(ms); return
      }
      case 'Golpe': {
        await atacar(e, ms)
        if (!escena) return aplicar()
        const antes = criaturas[e.lado][e.criatura], s = actual.lado ? -1 : 1, para = !e.dano
        const [x, y] = centro(e.lado, e.criatura), fuerza = Math.min(1.35, .75 + (e.dano + e.bloqueado) / 260)
        aplicar()
        sonar(para ? 'bloqueo' : 'golpe:' + actual.carta.material)
        if (e.critico) sonar('critazo')
        gesto(e.lado, e.criatura, 'golpe', 450)
        if (!quieto) {
          if (e.bloqueado) fx.bloqueo([x, y], s, ms * 1.2)
          if (!para) fx.impacto(actual.carta.material, [x, y], fuerza, e.critico, ms)
          temblor(e.critico ? 22 : para ? 3 : 5 * fuerza, ms * (e.critico ? 1.3 : .6))
          const lejos = (e.critico ? 62 : para ? 9 : 26) * s
          if (antes) figuras[e.lado][e.criatura].firstElementChild.animate([
            { transform: 'none', filter: 'brightness(3.2) saturate(0)' },
            { transform: `translateX(${lejos}px) rotate(${(e.critico ? 17 : 7) * s}deg) scale(.93, 1.05)`, filter: 'brightness(2.2) saturate(.3)', offset: .16 },
            { transform: `translateX(${lejos * .8}px) rotate(${5 * s}deg)`, filter: 'none', offset: .45 },
            { transform: 'none', filter: 'none' },
          ], { duration: ms * (e.critico ? 1.9 : 1.2), easing: 'ease-out' })
        }
        if (e.critico) poner('critazo', x, Math.max(y - 118, 150), '¡CRÍTICO!', [{ transform: 'translate(-50%,-50%) scale(3.2) rotate(-14deg)', opacity: 0 }, { transform: 'translate(-50%,-50%) scale(.9) rotate(-7deg)', opacity: 1, offset: .13 }, { transform: 'translate(-50%,-50%) scale(1.08) rotate(-7deg)', opacity: 1, offset: .2 }, { transform: 'translate(-50%,-50%) scale(1) rotate(-6deg)', opacity: 1, offset: .75 }, { transform: 'translate(-50%,-85%) scale(1) rotate(-6deg)', opacity: 0 }], ms * 3.2)
        flotar(e.lado, e.criatura, e.dano ? `−${e.dano}${e.ventaja > 100 ? ' ▲' : e.ventaja < 100 ? ' ▼' : ''}` : 'Bloqueado', e.critico ? 'critico' : e.dano ? 'dano' : 'defensa', ms * (e.critico ? 1.4 : 1))
        await esperar(ms * (e.critico ? 1.9 : 1.1)); return
      }
      case 'Combo': gesto(e.lado, e.criatura, 'salta', 800); flotar(e.lado, e.criatura, e.combo === 'ObraMaestra' ? '¡Obra maestra!' : `¡${e.combo}!`, 'combo', ms); aplicar(); await esperar(ms * .5); return
      case 'Escudo': flotar(e.lado, e.criatura, `Escudo ${e.cantidad}`, 'defensa', ms); if (!quieto) fx.escudo(centro(e.lado, e.criatura), ms); aplicar(); await esperar(ms * .3); return
      case 'Estado': flotar(e.lado, e.criatura, e.estado, 'estado', ms); aplicar(); await esperar(ms * .6); return
      case 'Cura': gesto(e.lado, e.criatura, 'salta', 800); flotar(e.lado, e.criatura, `+${e.cantidad}`, 'cura', ms); if (!quieto) fx.cura(centro(e.lado, e.criatura), ms); aplicar(); await esperar(ms * .7); return
      case 'Presion': cartel = e.nivel >= e.tope ? '¡Vapor!' : `Presión ${e.nivel}/${e.tope}`; aplicar(); await esperar(ms * 1.8); cartel = ''; return
      case 'Valvula': cartel = 'Válvula abierta'; aplicar(); await esperar(ms * 1.8); cartel = ''; return
      case 'Apagon': cartel = 'Se va la luz'; oscuro = true; aplicar(); await esperar(ms * 2.2); cartel = ''; oscuro = false; return
      case 'Vapor': { const [x, y] = centro(e.lado, e.criatura); retazos(x, y, 'Aire', 16, ms); flotar(e.lado, e.criatura, `−${e.dano}`, 'dano', ms); aplicar(); await esperar(ms * .7); return }
      case 'Descarga': { const [x, y] = centro(e.lado, e.criatura); retazos(x, y, 'Rayo', 16, ms); flotar(e.lado, e.criatura, `−${e.dano}`, 'dano', ms); aplicar(); await esperar(ms); return }
      case 'Viento': cartel = e.contra ? 'Viento en contra' : 'Viento a favor'; aplicar(); await esperar(ms * 1.8); cartel = ''; return
      case 'Marea': cartel = 'Sube la marea'; aplicar(); await esperar(ms * 2); cartel = ''; return
      case 'Nudos': cartel = e.combos < e.meta ? '¡Nudo!' : 'Nudo aflojado'; aplicar(); await esperar(ms * 1.8); cartel = ''; return
      case 'Descarta': cartel = e.cantidad === 1 ? 'Pierde una carta' : `Pierde ${e.cantidad} cartas`; aplicar(); await esperar(ms * 1.4); cartel = ''; return
      case 'Vuela': cartel = `Vuelan ${e.cantidad} ${e.cantidad === 1 ? 'carta' : 'cartas'}`; aplicar(); await esperar(ms * 1.4); cartel = ''; return
      case 'RompeCalma': flotar(e.lado, e.criatura, '¡Calma rota!', 'critico', ms); aplicar(); await esperar(ms * 1.2); return
      case 'Soplo':
      case 'Hilos': { const [x, y] = centro(e.lado, e.criatura); retazos(x, y, e.tipo === 'Soplo' ? 'Aire' : 'Insecto', 16, ms); flotar(e.lado, e.criatura, `−${e.dano}`, 'dano', ms); aplicar(); await esperar(ms); return }
      case 'Grieta': flotar(e.lado, e.criatura, '¡Se agrieta!', 'critico', ms); aplicar(); await esperar(ms * 1.6); return
      case 'Recompone': flotar(e.lado, e.criatura, '¡Se recompone!', 'cura', ms); aplicar(); await esperar(ms * 1.2); return
      case 'Rocas': { const [x, y] = centro(e.lado, e.criatura); retazos(x, y - 40, 'Tierra', 16, ms); flotar(e.lado, e.criatura, `−${e.dano}`, 'dano', ms); aplicar(); await esperar(ms); return }
      case 'Limpia': flotar(e.lado, e.criatura, 'Limpio', 'cura', ms); aplicar(); await esperar(ms * .5); return
      case 'Esfuerzo':
      case 'Espinas':
      case 'Desgaste': flotar(e.lado, e.criatura, `−${e.dano}`, 'dano', ms); aplicar(); await esperar(ms * .5); return
      case 'Falla': flotar(e.lado, e.criatura, 'Falla', 'estado', ms); aplicar(); await esperar(ms); return
      case 'LastStand': sonar('critico'); gesto(e.lado, e.criatura, 'salta', 800); flotar(e.lado, e.criatura, '¡Last stand!', 'critico', ms * 1.3); aplicar(); await esperar(ms * 2); return
      case 'Barras': aplicar(); await esperar(ms * .5); return
      case 'Caida': { const [x, y] = centro(e.lado, e.criatura); aplicar(); retazos(x, y, criaturas[e.lado][e.criatura].cuerpo, 24, ms * 1.5); await esperar(ms * 1.6); return }
      default: aplicar(); if (hay) await esperar(ms * .3)
    }
  }
</script>

<div class={["escena", { selva: fondo === "selva" }]} bind:this={escena}>
  <Fondo {fondo} />
  <svg width="0" height="0" style="position:absolute" aria-hidden="true">{@html DEFS_RELIQUIAS}</svg>
  <div class="hueso">
    {@html HUESO}
    <ol aria-label={previsto ? 'Orden previsto por velocidad' : 'Orden de esta ronda'}>
      {#each turnos as [l, i], n (l + '-' + i)}
        {@const c = criaturas[l][i]}
        <li class={{ ahora: !previsto && n === turno, espera: !previsto && n >= orden.length, visto: senalado === l + '-' + i }} style="--n:{n - (turnos.length - 1) / 2}" title="{n + 1}. {c.nombre}{l ? ' (rival)' : ''}" {...senalar(l, i)}>{@html medallon(c.cuerpo, l === 1)}<b>{n + 1}</b></li>
      {/each}
    </ol>
  </div>
  {#each criaturas as bando, l}
    {#each bando as c, i}
      <div class={['puesto', `p${(i - frente[l] + 3) % 3}`, { rival: l === 1, jefe: !!c.aspecto, limite: !!c.barras, caida: caido(c), visto: senalado === l + '-' + i || suyo(l, i), turno: !previsto && turno >= 0 && turnos[turno]?.[0] === l && turnos[turno]?.[1] === i }]} {...senalar(l, i)}>
        {#if efecto(l, c)}<em class={efecto(l, c)}>{efecto(l, c) === 'si' ? '▲ Fuerte' : '▼ Débil'}</em>{/if}
        <div class="peana">{@html peana(c, l === 1)}</div>
        <div class="figura" bind:this={figuras[l][i]}><div><Dino cuerpo={c.cuerpo} piezas={ids(c)} nucleo={c.nucleo.id} aspecto={c.aspecto} skin={c.skin} espejo={l === 1} caido={caido(c)} gesto={ganador === l ? 'festeja' : gestos[l][i]} /></div></div>
        <button class="vital" title="Ver estadísticas" onclick={() => ver?.(l, i)}>
          {#if puestoDe(l, i)}<span class="lugar" aria-hidden="true">{puestoDe(l, i)}</span>{/if}
          <span class="datos"><span class="nombre">{c.nombre}</span> <b>{c.barras ? `Last stand ×${c.barras}` : c.vida}</b>{#if c.escudo}<i> +{c.escudo}</i>{/if}</span>
        </button>
        <span class="chapas">{#each c.estados as n, k}{#if n}<span class={{ malo: ESTADOS[k].negativo }} title={ESTADOS[k].explica}>{ESTADOS[k].nombre} {n}</span>{/if}{/each}</span>
      </div>
    {/each}
  {/each}
  <canvas class="ataques" bind:this={lienzo} aria-hidden="true"></canvas>
  <div class="efectos" bind:this={capa}></div>
  {#if oscuro}<div class="oscuro"></div>{/if}
  {#if cartel}<div class="cartel">{cartel}</div>{/if}
  <details><summary aria-label="Registro" title="Registro">{@html IC.registro}</summary><ol>{#each registro as r}<li>{r}</li>{/each}</ol></details>
</div>

<style>
  .escena { position: relative; overflow: hidden; height: 100%; container-type: size; color: var(--tinta); }
  .escena > :global(.fondo) { position: absolute; inset: 0; width: 100%; height: 100%; }
  .puesto { position: absolute; width: min(14%, 27cqh); }
  /* Cada dinosaurio en su capa: así su animación no obliga a redibujar el decorado. */
  .escena > :global(.fondo), .puesto { will-change: transform; }
  .puesto { transition: left .5s, right .5s, bottom .5s; }
  .p0 { left: 32%; bottom: max(39%, 18.2rem); z-index: 2; } .p1 { left: 18%; bottom: max(43.5%, 20.6rem); z-index: 1; } .p2 { left: 4%; bottom: max(39%, 18.2rem); z-index: 2; }
  .rival.p0 { left: auto; right: 32%; } .rival.p1 { left: auto; right: 18%; } .rival.p2 { left: auto; right: 4%; }
  .figura { position: relative; z-index: 1; pointer-events: none; }
  .jefe .figura { transform: scale(1.3); transform-origin: 50% 100%; }
  .puesto > em { position: absolute; left: 50%; bottom: 100%; z-index: 3; transform: translateX(-50%); white-space: nowrap; padding: .05rem .6rem; border: 2.5px solid var(--tinta); border-radius: 99px; font: 400 .95rem var(--titular); color: #fff; background: #4e9f36; } .puesto > em.no { background: #c43f2c; }
  .peana { position: absolute; left: -4%; right: -4%; bottom: -7%; } .peana :global(svg) { display: block; width: 100%; overflow: visible; } .peana :global(.vida) { transition: stroke-dasharray .3s; } .peana :global(.urge) { animation: urgir .7s ease-in-out infinite alternate; }
  .jefe .peana { left: -14%; right: -14%; bottom: -12%; }
  .caida .peana, .caida .vital { opacity: .5; }
  .visto .peana, .turno .peana { filter: drop-shadow(0 0 5px #fff3a6) drop-shadow(0 0 9px #ffd45e); }
  .limite .figura { filter: drop-shadow(0 0 7px #ff7a2c); } @keyframes urgir { to { filter: brightness(1.35); } }
  /* Toda la figura abre la ficha; los números van en el borde de la peana. */
  .vital, .vital:hover:not(:disabled) { position: absolute; inset: 0 -4% -1.5rem; z-index: 3; display: flex; align-items: flex-end; justify-content: center; gap: .3rem; padding: 0; border: 0; background: none; box-shadow: none; filter: none; border-radius: 18px; font: 400 1.05rem/1.25 var(--titular); color: #fff; -webkit-text-stroke: 4.5px var(--tinta); paint-order: stroke fill; }
  .datos { min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; padding: 0 .2rem; } .nombre { font-size: .84rem; } .vital i { font-style: normal; color: #a5e0fb; }
  .lugar { flex: none; width: 1.35rem; height: 1.35rem; border-radius: 50%; border: 2.5px solid var(--tinta); background: #7f8f5a; font-size: .85rem; line-height: 1.05rem; text-align: center; -webkit-text-stroke-width: 3px; } .rival .lugar { background: #a5523f; }
  .chapas { position: absolute; z-index: 4; top: calc(100% + 1.6rem); left: -4%; right: -4%; display: flex; flex-wrap: wrap; justify-content: center; gap: .15rem; }
  .chapas span { background: #2f6b22; color: var(--tela); border: 1.5px solid var(--tinta); border-radius: 5px; font-size: .68rem; font-weight: 700; padding: 0 .3rem; } .chapas .malo { background: #8f2a1b; }
  .hueso { position: absolute; z-index: 4; top: .5rem; left: 50%; transform: translateX(-50%); width: min(58cqw, 98cqh, 52rem); filter: drop-shadow(0 5px 3px #0006); } .hueso > :global(svg) { display: block; width: 100%; }
  .hueso ol { position: absolute; inset: 0; margin: 0; padding: 0; list-style: none; display: flex; justify-content: center; align-items: flex-start; gap: 3%; }
  /* Los medallones siguen la curva del hueso. */
  .hueso li { position: relative; width: 10.2%; margin-top: 1.4%; transform: translateY(calc(var(--n) * var(--n) * 6.5%)); transition: transform .25s, filter .25s; } .hueso li :global(svg) { display: block; width: 100%; }
  .hueso li b { position: absolute; right: 0; bottom: 0; min-width: 1.3rem; padding: 0 .2rem; text-align: center; font: 400 .85rem/1.2rem var(--titular); color: #fff; -webkit-text-stroke: 3.5px var(--tinta); paint-order: stroke fill; }
  .hueso .espera { filter: grayscale(.7) brightness(.72); } .hueso .ahora, .hueso .visto { filter: drop-shadow(0 0 7px #fff0a0) brightness(1.12); } .hueso .ahora { transform: translateY(calc(var(--n) * var(--n) * 6.5%)) scale(1.22); z-index: 1; }
  .ataques { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 5; }
  .efectos { position: absolute; inset: 0; pointer-events: none; z-index: 6; }
  .cartel { position: absolute; top: 30%; left: 50%; transform: translate(-50%, -50%) rotate(-2deg); background: var(--tela); border: 4px solid var(--tinta); border-radius: 16px; padding: .4rem 1.8rem; font: 400 2.1rem var(--titular); color: #fff; -webkit-text-stroke: 7px var(--tinta); paint-order: stroke fill; background: linear-gradient(#a0683f, #74472a); box-shadow: inset 0 0 0 3px #c58c5a, 0 5px 0 #0003; z-index: 7; }
  .oscuro { position: absolute; inset: 0; z-index: 5; background: #0b1318cc; }
  details { position: absolute; left: 1rem; top: .8rem; z-index: 8; max-width: 19rem; font-size: .84rem; } details[open] { background: var(--tela); border: 3px solid var(--tinta); border-radius: 12px; }
  summary { display: grid; place-items: center; width: 2.9rem; height: 2.9rem; padding: .5rem; list-style: none; cursor: pointer; color: #f3ead2; background: linear-gradient(#8f8a78, #57544a); border: 3px solid var(--tinta); border-radius: 12px; box-shadow: inset 0 2px 0 #ffffff55, 0 3px 0 #0005; } summary::-webkit-details-marker { display: none; } summary :global(svg) { width: 100%; } details[open] summary { margin: .3rem; }
  details ol { list-style: none; margin: 0; padding: 0 .7rem .5rem; max-height: 14rem; overflow-y: auto; }
  /* Pantallas bajas (móvil): todo se aprieta para dejar sitio a las cartas. */
  @media (max-height: 600px) { .escena.selva > :global(.fondo) { top: -6rem; height: calc(100% + 6rem); } .puesto { width: min(14%, 25cqh); } .p0, .p2 { bottom: 16.6rem; } .p1 { bottom: 18.4rem; } .chapas span { font-size: .62rem; } .jefe .figura { transform: scale(1.15); } .hueso { top: .2rem; } }
</style>
