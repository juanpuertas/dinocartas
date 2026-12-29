// Efectos de los ataques, dibujados en un lienzo sobre la escena. Cada elemento lanza y revienta a su manera,
// y cada parte del cuerpo golpea distinto. Aquí no hay reglas: Escenario.svelte dice cuándo y dónde.
// Un efecto es { dibuja(c, k), desde, dura }: `k` va de 0 a 1. El lienzo solo trabaja mientras quede alguno.

/** Luz, color y sombra de cada elemento. */
const PAL = {
  Tierra: ['#ffe2b8', '#e07f3f', '#5c2a18'], Rayo: ['#fffde0', '#ffd42a', '#a35a00'], Agua: ['#e8fdff', '#3fc6ee', '#0d4f86'],
  Aire: ['#ffffff', '#b79bff', '#432a8f'], Insecto: ['#ffe6f5', '#ff69b4', '#841a5c'], Planta: ['#f0ffc9', '#84d13a', '#245f24'],
}
const { PI, sin, cos, random, hypot, atan2, max, min, floor } = Math
const TAU = PI * 2
const al = (a, b) => a + random() * (b - a)
const sale = (k) => 1 - (1 - k) ** 3 // rápido y frena
const veces = (n, f) => { for (let i = 0; i < n; i++) f(i) }

function forma(c, puntos, relleno, borde, ancho = 3) {
  c.beginPath(); puntos.forEach(([x, y], i) => (i ? c.lineTo(x, y) : c.moveTo(x, y))); c.closePath()
  if (borde) { c.strokeStyle = borde; c.lineWidth = ancho * 2; c.lineJoin = 'round'; c.stroke() }
  c.fillStyle = relleno; c.fill()
}
const estrella = (n, r, d) => Array.from({ length: n * 2 }, (_, i) => { const a = (i * PI) / n - PI / 2, q = i % 2 ? d : r; return [cos(a) * q, sin(a) * q] })
function brillo(c, r, color, op = 1) {
  const g = c.createRadialGradient(0, 0, 0, 0, 0, r)
  g.addColorStop(0, color); g.addColorStop(1, color + '00')
  c.globalCompositeOperation = 'lighter'; c.globalAlpha *= op; c.fillStyle = g; c.beginPath(); c.arc(0, 0, r, 0, TAU); c.fill(); c.globalCompositeOperation = 'source-over'
}
/** Media luna afilada: el rastro de garras y coletazos. */
function luna(c, r, grosor, a0, a1, color, borde) {
  const pinta = (g, f) => {
    c.beginPath(); c.arc(0, 0, r, a0, a1)
    const N = 14
    for (let i = N; i >= 0; i--) { const k = i / N, a = a0 + (a1 - a0) * k, q = r - g * sin(PI * k) ** .8; c.lineTo(cos(a) * q, sin(a) * q) }
    c.closePath(); c.fillStyle = f; c.fill()
    if (f === borde) { c.strokeStyle = borde; c.lineWidth = 5; c.lineJoin = 'round'; c.stroke() }
  }
  pinta(grosor, borde); pinta(grosor, color); pinta(grosor * .5, '#fff')
}

/** El trocito que suelta cada elemento, centrado en el origen y de radio `r`. */
const TROZO = {
  Tierra: (c, r, [l, m, s]) => { forma(c, [[-r, .2 * r], [-.5 * r, -.8 * r], [.4 * r, -r], [r, -.1 * r], [.6 * r, .8 * r], [-.5 * r, .9 * r]], m, s, 2.5); forma(c, [[-.5 * r, -.8 * r], [.4 * r, -r], [.1 * r, -.2 * r], [-.6 * r, 0]], l) },
  Rayo: (c, r, [l, m, s]) => { forma(c, [[.3 * r, -1.2 * r], [-.7 * r, .2 * r], [-.05 * r, .2 * r], [-.3 * r, 1.2 * r], [.7 * r, -.25 * r], [.05 * r, -.25 * r]], m, s, 2.5); forma(c, [[.1 * r, -.7 * r], [-.35 * r, .05 * r], [.1 * r, 0]], l) },
  Agua: (c, r, [l, m, s]) => { c.beginPath(); c.moveTo(0, -1.3 * r); c.bezierCurveTo(r * 1.2, 0, r * .9, r, 0, r); c.bezierCurveTo(-r * .9, r, -r * 1.2, 0, 0, -1.3 * r); c.lineWidth = 5; c.strokeStyle = s; c.stroke(); c.fillStyle = m; c.fill(); c.fillStyle = l; c.beginPath(); c.ellipse(-.3 * r, .25 * r, .2 * r, .38 * r, .3, 0, TAU); c.fill() },
  Aire: (c, r, [l, m, s]) => { c.beginPath(); c.moveTo(-1.2 * r, .5 * r); c.quadraticCurveTo(-.4 * r, -1.1 * r, 1.3 * r, -.7 * r); c.quadraticCurveTo(.8 * r, .7 * r, -1.2 * r, .5 * r); c.lineWidth = 4.5; c.strokeStyle = s; c.stroke(); c.fillStyle = l; c.fill(); c.strokeStyle = m; c.lineWidth = 2.5; c.beginPath(); c.moveTo(-r, .4 * r); c.quadraticCurveTo(0, -.3 * r, r, -.55 * r); c.stroke() },
  Insecto: (c, r, [, m, s]) => { c.fillStyle = '#ffffffd0'; c.strokeStyle = s; c.lineWidth = 2; for (const g of [-.7, .5]) { c.beginPath(); c.ellipse(g * .3 * r, -.8 * r, .4 * r, .8 * r, g, 0, TAU); c.fill(); c.stroke() } c.beginPath(); c.ellipse(0, 0, 1.1 * r, .72 * r, 0, 0, TAU); c.lineWidth = 5; c.stroke(); c.fillStyle = m; c.fill(); c.fillStyle = s; c.fillRect(-.45 * r, -.62 * r, .28 * r, 1.24 * r); c.fillRect(.12 * r, -.68 * r, .28 * r, 1.36 * r); forma(c, [[-1 * r, -.22 * r], [-1.7 * r, 0], [-1 * r, .22 * r]], s) },
  Planta: (c, r, [l, m, s]) => { c.beginPath(); c.moveTo(-1.3 * r, 0); c.quadraticCurveTo(0, -1.1 * r, 1.3 * r, 0); c.quadraticCurveTo(0, 1.1 * r, -1.3 * r, 0); c.lineWidth = 5; c.strokeStyle = s; c.stroke(); c.fillStyle = m; c.fill(); c.strokeStyle = l; c.lineWidth = 2.2; c.beginPath(); c.moveTo(-r, 0); c.lineTo(r, 0); c.stroke() },
}

export function crearAtaques(lienzo) {
  const c = lienzo.getContext('2d')
  let vivos = [], corre = false, ancho = 0, alto = 0
  function mide() {
    const d = min(2, devicePixelRatio || 1), w = lienzo.clientWidth, h = lienzo.clientHeight
    if (lienzo.width !== floor(w * d) || lienzo.height !== floor(h * d)) { lienzo.width = floor(w * d); lienzo.height = floor(h * d) }
    ancho = w; alto = h; c.setTransform(d, 0, 0, d, 0, 0)
  }
  function cuadro(t) {
    if (!lienzo.isConnected) { vivos = []; corre = false; return }
    c.clearRect(0, 0, ancho, alto)
    vivos = vivos.filter((e) => t < e.desde + e.dura)
    for (const e of vivos) if (t >= e.desde) { c.save(); e.dibuja(c, (t - e.desde) / e.dura); c.restore() }
    if (vivos.length) requestAnimationFrame(cuadro); else { corre = false; c.clearRect(0, 0, ancho, alto) }
  }
  function pon(dura, dibuja, espera = 0) {
    vivos.push({ dura: max(60, dura), desde: performance.now() + espera, dibuja })
    if (!corre) { corre = true; mide(); requestAnimationFrame(cuadro) }
  }

  const onda = (x, y, r, color, ms, w = 14, espera = 0, chata = 1) => pon(ms, (c, k) => { c.translate(x, y); c.scale(1, chata); c.globalAlpha = 1 - k; c.strokeStyle = color; c.lineWidth = w * (1 - k) + 1; c.beginPath(); c.arc(0, 0, r * sale(k), 0, TAU); c.stroke() }, espera)
  const destello = (x, y, r, color, ms, espera = 0) => pon(ms, (c, k) => { c.translate(x, y); brillo(c, r * (.6 + .4 * sale(k)), color, 1 - k) }, espera)
  function lluvia(m, x, y, n, fuerza, ms, talla = 9) {
    veces(n, () => {
      const a = al(0, TAU), d = al(.35, 1) * fuerza, r = al(.6, 1.25) * talla, giro = al(-7, 7)
      pon(ms * al(.7, 1.2), (c, k) => { c.translate(x + cos(a) * d * sale(k), y + sin(a) * d * sale(k) * .8 + (m === 'Aire' ? -40 * k : 120 * k * k)); c.rotate(a + giro * k); const e = 1 - k ** 3; c.scale(e, e); TROZO[m](c, r, PAL[m]) })
    })
  }
  const humo = (x, y, color, r, ms, espera = 0) => { const dx = al(-26, 26); pon(ms, (c, k) => { c.globalAlpha = .7 * (1 - k); c.fillStyle = color; c.beginPath(); c.arc(x + dx * k, y - 22 * k, r * (.4 + .8 * sale(k)), 0, TAU); c.fill() }, espera) }
  /** Rayo quebrado entre dos puntos; cambia de forma varias veces mientras dura. */
  function relampago(a, b, ms, grueso = 1, espera = 0) {
    let visto = -1, pts = [], ramas = []
    const quiebra = ([x0, y0], [x1, y1], n, s) => Array.from({ length: n + 1 }, (_, i) => { const k = i / n, q = i && i < n ? al(-s, s) : 0, d = hypot(x1 - x0, y1 - y0) || 1; return [x0 + (x1 - x0) * k - ((y1 - y0) / d) * q, y0 + (y1 - y0) * k + ((x1 - x0) / d) * q] })
    pon(ms, (c, k) => {
      const f = floor(k * 6)
      if (f !== visto) { visto = f; pts = quiebra(a, b, 9, 34 * grueso); ramas = [2, 5, 7].map((i) => quiebra(pts[i], [pts[i][0] + al(-70, 70), pts[i][1] + al(-80, 80)], 3, 14)) }
      c.lineJoin = 'round'; c.lineCap = 'round'; c.globalAlpha = k > .7 ? (1 - k) / .3 : 1
      const traza = (p, w, col) => { c.strokeStyle = col; c.lineWidth = w * grueso; c.beginPath(); p.forEach(([x, y], i) => (i ? c.lineTo(x, y) : c.moveTo(x, y))); c.stroke() }
      for (const p of [pts, ...ramas]) { const e = p === pts ? 1 : .5; traza(p, 19 * e, '#a35a00'); traza(p, 12 * e, '#ffd42a'); traza(p, 5 * e, '#fffef0') }
    }, espera)
  }
  const tornado = (x, y, h, ms) => pon(ms, (c, k) => {
    c.globalAlpha = k > .7 ? (1 - k) / .3 : min(1, k * 6)
    veces(8, (i) => { const q = i / 7, w = (14 + 58 * q) * min(1, k * 3), dx = sin(k * 22 + i * .8) * 11; c.beginPath(); c.ellipse(x + dx, y + 46 - h * q, w, w * .28, 0, 0, TAU); c.lineWidth = 9; c.strokeStyle = '#432a8f88'; c.stroke(); c.lineWidth = 5; c.strokeStyle = i % 2 ? '#ffffff' : '#cbb5ff'; c.stroke() })
  })
  /** Púas que brotan del suelo. */
  const brota = (m, x, y, n, ms, h = 74) => { const [l, col, s] = PAL[m]; veces(n, (i) => { const px = x + (i - (n - 1) / 2) * 27, alto = h * al(.65, 1.15), g = (i - (n - 1) / 2) * .16; pon(ms, (c, k) => { const e = k < .25 ? sale(k * 4) : k > .75 ? (1 - k) * 4 : 1; c.translate(px, y + 52); c.rotate(g); forma(c, [[-14, 0], [0, -alto * e], [14, 0]], col, s, 3); forma(c, [[-9, 0], [0, -alto * e * .9], [-1, 0]], l) }, i * ms * .035) }) }

  const LANZA = {
    // Un pedrusco en parábola que deja polvo.
    Tierra(a, b, ms) { const [x0, y0] = a, [x1, y1] = b; pon(ms, (c, k) => { const x = x0 + (x1 - x0) * k, y = y0 + (y1 - y0) * k - 190 * sin(PI * k); c.translate(x, y); c.rotate(k * 11); TROZO.Tierra(c, 22 + 13 * k, PAL.Tierra) }); veces(8, (i) => { const k = i / 8; humo(x0 + (x1 - x0) * k, y0 + (y1 - y0) * k - 190 * sin(PI * k), '#d9b48a', 15, ms * .7, ms * k) }) },
    // Carga y descarga.
    Rayo(a, b, ms) { destello(...a, 90, '#ffe36b', ms); veces(5, () => { const g = al(0, TAU); relampago(a, [a[0] + cos(g) * 62, a[1] + sin(g) * 62], ms * .5, .32, al(0, ms * .4)) }); relampago([b[0] + al(-40, 40), -20], b, ms * .55, 1, ms * .62); relampago(a, b, ms * .5, .85, ms * .62) },
    // Chorro con cresta y gotas.
    Agua(a, b, ms) {
      const [x0, y0] = a, [x1, y1] = b, N = 22
      const en = (k, t) => { const s = sin(k * 9 - t * 16) * 13 * (1 - k * .5); return [x0 + (x1 - x0) * k, y0 + (y1 - y0) * k - 58 * sin(PI * k) + s] }
      pon(ms * 1.35, (c, t) => {
        const cab = min(1, t * 1.36), col = max(0, t * 1.9 - .9); c.lineCap = 'round'; c.lineJoin = 'round'
        for (const [w, f, dy] of [[36, '#0d4f86', 0], [27, '#3fc6ee', 0], [10, '#e8fdff', -6]]) { c.strokeStyle = f; veces(N, (i) => { const p = i / N, q = (i + 1) / N; if (q > cab || p < col) return; const [ax, ay] = en(p, t), [bx, by] = en(q, t); c.lineWidth = w * (.5 + .5 * p); c.beginPath(); c.moveTo(ax, ay + dy); c.lineTo(bx, by + dy); c.stroke() }) }
        if (cab < 1) { const [x, y] = en(cab, t); c.translate(x, y); c.rotate(atan2(y1 - y0, x1 - x0) + PI / 2); TROZO.Agua(c, 21, PAL.Agua) }
      })
      veces(12, () => { const k = al(.1, .95), g = al(-50, 20); pon(ms * .7, (c, t) => { const [x, y] = en(k, 0); c.translate(x, y + g * t + 90 * t * t); c.scale(1 - t, 1 - t); TROZO.Agua(c, 7, PAL.Agua) }, ms * k) })
    },
    // Cuchillas de viento que giran.
    Aire(a, b, ms) { const g = atan2(b[1] - a[1], b[0] - a[0]); veces(3, (i) => pon(ms * .72, (c, k) => { const q = k ** 1.4, o = (i - 1) * 46 * sin(PI * k); c.translate(a[0] + (b[0] - a[0]) * q - sin(g) * o, a[1] + (b[1] - a[1]) * q + cos(g) * o); c.rotate(g); c.globalAlpha = min(1, k * 5); luna(c, 38, 27, -1.25, 1.25, '#b79bff', '#432a8f'); c.strokeStyle = '#ffffffb0'; c.lineWidth = 4; c.lineCap = 'round'; for (const y of [-19, 0, 19]) { c.beginPath(); c.moveTo(4 - abs(y), y); c.lineTo(-54 - abs(y) * 2, y); c.stroke() } }, i * ms * .13)) },
    // Un enjambre, cada bicho por su camino.
    Insecto(a, b, ms) { veces(9, (i) => { const s = al(-150, 90), f = al(8, 14), r = al(8, 12); pon(ms * .74, (c, k) => { const q = k * k * (3 - 2 * k), x = a[0] + (b[0] - a[0]) * q, y = a[1] + (b[1] - a[1]) * q + s * sin(PI * k) + sin(k * f) * 13; c.translate(x, y); c.scale(b[0] > a[0] ? 1 : -1, 1); c.rotate(sin(k * 40) * .18); TROZO.Insecto(c, r, PAL.Insecto) }, (i * ms * .26) / 9) }) },
    // Remolino de hojas afiladas.
    Planta(a, b, ms) { veces(12, (i) => { const f0 = (i / 12) * TAU * 2; pon(ms * .74, (c, k) => { const o = 40 * sin(PI * k) + 5; c.translate(a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k + sin(f0 + k * 13) * o - 28 * sin(PI * k)); c.rotate(k * 24 + i); TROZO.Planta(c, 13, PAL.Planta) }, (i * ms * .26) / 12) }) },
  }
  const abs = Math.abs
  /** Marca del golpe según la parte del cuerpo. `s` es 1 si va hacia la derecha. */
  const TAJO = {
    Cabeza(m, x, y, s, ms) { const [l, col, b] = PAL[m]; pon(ms * .8, (c, k) => { c.translate(x, y); c.rotate(.2 * s); const e = k < .3 ? sale(k / .3) : 1; c.globalAlpha = k > .6 ? (1 - k) / .4 : 1; c.scale(e, e); forma(c, estrella(9, 96, 50), col, b, 5); forma(c, estrella(9, 66, 34), l) }) },
    Manos(m, x, y, s, ms) { const [, col, b] = PAL[m]; veces(3, (i) => pon(ms * .85, (c, k) => { c.translate(x - s * 30 + (i - 1) * 32 * s, y - 6); c.scale(s, 1); c.rotate(-.35); const q = min(1, k * 3.2); c.globalAlpha = k > .55 ? (1 - k) / .45 : 1; luna(c, 92, 24, -1.15, -1.15 + 2.3 * q, col, b) }, i * ms * .09)) },
    Lomo(m, x, y, s, ms) { const [l, col, b] = PAL[m]; veces(12, (i) => pon(ms * .8, (c, k) => { c.translate(x, y); c.rotate((i / 12) * TAU); const e = sale(min(1, k * 1.7)); c.translate(0, -24 - 72 * e); const q = 1 - k ** 3; c.scale(q, q); forma(c, [[-11, 14], [0, -32], [11, 14]], col, b, 3); forma(c, [[-6, 11], [0, -24], [0, 11]], l) })) },
    Cola(m, x, y, s, ms) { const [, col, b] = PAL[m]; pon(ms, (c, k) => { c.translate(x - s * 12, y + 12); c.scale(s, .72); const q = sale(min(1, k * 2.2)); c.globalAlpha = k > .5 ? (1 - k) * 2 : 1; luna(c, 128, 52, -2.7 + 1.5 * max(0, k * 2 - 1), -2.7 + 4 * q, col, b) }) },
  }
  /** Remate propio de cada elemento donde cae el golpe. */
  const REMATE = {
    Tierra: (x, y, f, ms) => { brota('Tierra', x, y, 5, ms * 1.9); veces(5, () => humo(x + al(-60, 60), y + 48, '#d9b48a', 24, ms * 1.6)) },
    Rayo: (x, y, f, ms) => veces(6, (i) => { const g = (i / 6) * TAU + al(-.3, .3); relampago([x, y], [x + cos(g) * 105 * f, y + sin(g) * 80 * f], ms * .9, .42, al(0, ms * .3)) }),
    Agua: (x, y, f, ms) => { veces(2, (i) => onda(x, y + 50, 100 * f, i ? '#e8fdff' : '#3fc6ee', ms * 1.4, 13, i * ms * .22, .34)); veces(11, (i) => { const d = (i - 5) * 15; pon(ms * 1.5, (c, k) => { c.translate(x + d * (.6 + k), y + 44 - (115 - abs(d)) * 4 * k * (1 - k)); c.scale(1 - k * .5, 1 - k * .5); TROZO.Agua(c, 12, PAL.Agua) }) }) },
    Aire: (x, y, f, ms) => tornado(x, y, 128 * f, ms * 2),
    Insecto: (x, y, f, ms) => veces(11, () => { const dx = al(-62, 62), r = al(6, 17); pon(ms * al(1.1, 1.9), (c, k) => { c.translate(x + dx + sin(k * 9) * 6, y + 36 - 96 * k); c.globalAlpha = k > .8 ? (1 - k) * 5 : 1; c.beginPath(); c.arc(0, 0, r * min(1, k * 4), 0, TAU); c.fillStyle = '#ff69b4b8'; c.fill(); c.lineWidth = 3; c.strokeStyle = '#841a5c'; c.stroke(); c.fillStyle = '#fff'; c.beginPath(); c.arc(-r * .3, -r * .35, r * .24, 0, TAU); c.fill() }, al(0, ms * .3)) }),
    Planta: (x, y, f, ms) => veces(7, (i) => { const g = (i / 7) * TAU; pon(ms * 1.7, (c, k) => { const e = k < .3 ? sale(k / .3) : k > .7 ? (1 - k) / .3 : 1; c.translate(x, y); c.rotate(g + k * .7); c.translate(46 * e * f, 0); c.scale(e, e); TROZO.Planta(c, 25, PAL.Planta) }) }),
  }

  return {
    /** El atacante reúne fuerzas: aro en el suelo y motas que acuden a él. */
    carga(m, [x, y], ms) {
      const [l, col] = PAL[m]
      destello(x, y, 105, col, ms * 1.3); onda(x, y + 48, 88, l, ms * 1.1, 8, 0, .34)
      veces(9, (i) => { const g = (i / 9) * TAU + al(-.2, .2), d = al(85, 125); pon(ms * .8, (c, k) => { const q = 1 - k * k; c.translate(x + cos(g + k) * d * q, y + sin(g + k) * d * q * .8); c.globalAlpha = min(1, k * 4); c.scale(.4 + .6 * q, .4 + .6 * q); TROZO[m](c, 8, PAL[m]) }, al(0, ms * .2)) })
    },
    /** Llega al blanco cuando han pasado `ms`. */
    lanza: (m, a, b, ms) => LANZA[m](a, b, ms),
    /** Estela que sigue a una figura en movimiento. `donde()` da su centro. */
    estela(m, donde, ms) {
      const [l, col] = PAL[m], pts = []
      pon(ms, (c, k) => { pts.push(donde()); if (pts.length > 11) pts.shift(); c.lineCap = 'round'; c.globalAlpha = .75 * (1 - k * k); for (const [w, f] of [[76, col + '66'], [40, l + 'a0']]) { c.strokeStyle = f; for (let i = 1; i < pts.length; i++) { c.lineWidth = (w * i) / pts.length; c.beginPath(); c.moveTo(...pts[i - 1]); c.lineTo(...pts[i]); c.stroke() } } })
    },
    tajo: (hueco, m, [x, y], s, ms) => TAJO[hueco](m, x, y, s, ms),
    impacto(m, [x, y], fuerza, critico, ms) {
      const [l, col] = PAL[m], f = fuerza * (critico ? 1.35 : 1)
      destello(x, y, 150 * f, l, ms * .7); onda(x, y, 118 * f, '#ffffff', ms * .9, 18); onda(x, y, 150 * f, col, ms * 1.2, 12, ms * .1)
      REMATE[m](x, y, f, ms); lluvia(m, x, y, floor(11 * f), 125 * f, ms * 1.7, 10)
      if (!critico) return
      // Fondo oscuro con líneas de velocidad que apuntan al blanco, y estallido dorado.
      const lineas = Array.from({ length: 46 }, () => [al(0, TAU), al(190, 290), al(5, 17)]), R = hypot(ancho, alto)
      vivos.unshift({ desde: performance.now(), dura: ms * 2.1, dibuja: (c, k) => {
        const o = k < .1 ? k * 10 : k > .6 ? (1 - k) / .4 : 1
        const g = c.createRadialGradient(x, y, 90, x, y, R * .7); g.addColorStop(0, '#1a062000'); g.addColorStop(1, '#1a0620e0'); c.globalAlpha = o; c.fillStyle = g; c.fillRect(0, 0, ancho, alto)
        c.translate(x, y); c.fillStyle = '#fff1a8'
        for (const [a, r, w] of lineas) { const q = r + al(-18, 34); c.save(); c.rotate(a); c.globalAlpha = o * .85; c.beginPath(); c.moveTo(q, 0); c.lineTo(R, -w); c.lineTo(R, w); c.fill(); c.restore() }
      } })
      pon(ms * .75, (c, k) => { c.translate(x, y); c.rotate(-.2 + k * .16); const e = k < .2 ? sale(k * 5) * 1.12 : 1.12 - k * .12; c.globalAlpha = k > .6 ? (1 - k) / .4 : 1; c.scale(e, e); forma(c, estrella(12, 156, 86), '#ff8a1e', '#5c1408', 6); forma(c, estrella(12, 122, 66), '#ffd93b'); forma(c, estrella(12, 78, 42), '#fffbe0') })
      veces(26, () => { const a = al(0, TAU), d = al(130, 310), w = al(4, 9); pon(ms * al(1, 1.9), (c, k) => { c.translate(x + cos(a) * d * sale(k), y + sin(a) * d * sale(k) + 70 * k * k); c.rotate(a); const e = 1 - k; forma(c, [[-26 * e, 0], [0, -w * e], [20 * e, 0], [0, w * e]], '#ffe45c', '#a8480a', 1.5) }, ms * .06) })
    },
    /** El escudo lo para: placas de cristal que saltan. */
    bloqueo([x, y], s, ms) {
      pon(ms * 1.1, (c, k) => { c.translate(x - s * 46, y); c.globalAlpha = 1 - k * k; const e = 1 + .16 * sin(PI * min(1, k * 3)); c.scale(e * .5, e); forma(c, Array.from({ length: 6 }, (_, i) => [cos((i * PI) / 3 + PI / 6) * 82, sin((i * PI) / 3 + PI / 6) * 82]), '#7fd0f5a8', '#14567f', 4); c.strokeStyle = '#ffffffd0'; c.lineWidth = 6; c.beginPath(); c.moveTo(-44, -26); c.lineTo(-10, -52); c.moveTo(-48, 6); c.lineTo(22, -52); c.stroke() })
      veces(9, () => { const a = al(-1.2, 1.2) + (s > 0 ? PI : 0), d = al(50, 125); pon(ms * 1.2, (c, k) => { c.translate(x - s * 46 + cos(a) * d * sale(k), y + sin(a) * d * sale(k) + 60 * k * k); c.rotate(k * 9); c.scale(1 - k, 1 - k); forma(c, [[-9, 7], [0, -12], [9, 7]], '#c9efff', '#14567f', 2) }) })
    },
    escudo: ([x, y], ms) => pon(ms * 1.6, (c, k) => { c.translate(x, y + 8); const e = sale(min(1, k * 2.4)); c.scale(e, e); c.globalAlpha = k > .5 ? (1 - k) * 2 : 1; c.beginPath(); c.arc(0, 0, 88, 0, TAU); c.fillStyle = '#7fd0f530'; c.fill(); c.lineWidth = 5; c.strokeStyle = '#a5e0fb'; c.stroke(); c.lineWidth = 8; c.strokeStyle = '#ffffffc0'; c.beginPath(); c.arc(0, 0, 72, -2.7, -1.9); c.stroke() }),
    cura([x, y], ms) {
      destello(x, y, 110, '#a8f06a', ms * 1.8)
      veces(8, () => { const dx = al(-62, 62), r = al(7, 13); pon(ms * al(1.3, 2), (c, k) => { c.translate(x + dx, y + 46 - 112 * k); c.globalAlpha = k > .7 ? (1 - k) / .3 : 1; const e = min(1, k * 5); c.scale(e, e); forma(c, [[-r / 3, -r], [r / 3, -r], [r / 3, -r / 3], [r, -r / 3], [r, r / 3], [r / 3, r / 3], [r / 3, r], [-r / 3, r], [-r / 3, r / 3], [-r, r / 3], [-r, -r / 3], [-r / 3, -r / 3]], '#b8f56a', '#256b1f', 2.5) }, al(0, ms * .6)) })
    },
  }
}
