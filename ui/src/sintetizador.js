// Toda la música y los efectos se calculan al momento con WebAudio: no hay archivos de sonido.
// `crear(ctx, salida…)` sirve igual para el juego y para un OfflineAudioContext (pruebas).
import { CANCIONES } from './canciones.js'

const SEMI = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 }
/** 'C#5', 'Bb3' → frecuencia en Hz. */
export const hz = (n) => {
  const [, letra, alt, oct] = /^([A-G])([#b]?)(\d)$/.exec(n)
  return 440 * 2 ** ((SEMI[letra] + (alt === '#' ? 1 : alt === 'b' ? -1 : 0) + 12 * (+oct + 1) - 69) / 12)
}

export function crear(ctx, salida, efectos) {
  const ruidoBase = ctx.createBuffer(1, ctx.sampleRate, ctx.sampleRate)
  const datos = ruidoBase.getChannelData(0)
  for (let i = 0; i < datos.length; i++) datos[i] = Math.random() * 2 - 1

  // Eco de claro de selva, común a todo.
  const largo = ctx.sampleRate * 1.3, impulso = ctx.createBuffer(2, largo, ctx.sampleRate)
  for (let c = 0; c < 2; c++) { const d = impulso.getChannelData(c); for (let i = 0; i < largo; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / largo) ** 3.2 }
  const sala = (destino, cuanto) => {
    const envio = ctx.createGain(), eco = ctx.createConvolver()
    envio.gain.value = cuanto; eco.buffer = impulso
    envio.connect(eco).connect(destino)
    return envio
  }
  const ecoEfectos = sala(efectos, 0.16)
  let musica, ecoMusica
  /** Cada canción suena por su propia pista: así la anterior se funde mientras empieza la nueva. */
  function pista() {
    if (musica) { const vieja = musica; vieja.gain.setTargetAtTime(0, ctx.currentTime, 0.15); setTimeout(() => vieja.disconnect(), 5000) }
    musica = ctx.createGain(); musica.connect(salida)
    ecoMusica = sala(musica, 0.22)
  }

  /** Volumen que sube en `sube` segundos y se apaga en `dura`. */
  function sobre(t, vol, sube, dura, destino, sosten = 0) {
    const g = ctx.createGain()
    g.gain.setValueAtTime(0.0001, t)
    g.gain.exponentialRampToValueAtTime(vol, t + sube)
    if (sosten) g.gain.setValueAtTime(vol, t + sube + sosten)
    g.gain.exponentialRampToValueAtTime(0.0001, t + sube + sosten + dura)
    g.connect(destino); g.connect(destino === musica ? ecoMusica : ecoEfectos)
    return g
  }
  /** Oscilador. Con `hasta` la nota resbala de una frecuencia a otra. */
  function tono(t, forma, f, vol, sube, dura, destino, { hasta, sosten = 0, filtro, vibrato } = {}) {
    const o = ctx.createOscillator(), fin = t + sube + sosten + dura + 0.03
    o.type = forma
    o.frequency.setValueAtTime(f, t)
    if (hasta) o.frequency.exponentialRampToValueAtTime(hasta, t + sube + sosten + dura)
    if (vibrato) { const v = ctx.createOscillator(), g = ctx.createGain(); v.frequency.value = 5.4; g.gain.value = f * vibrato; v.connect(g).connect(o.frequency); v.start(t); v.stop(fin) }
    let n = o
    if (filtro) { const q = ctx.createBiquadFilter(); q.type = 'lowpass'; q.frequency.setValueAtTime(filtro[0], t); q.frequency.exponentialRampToValueAtTime(filtro[1], t + sube + sosten + dura); n = o.connect(q) }
    n.connect(sobre(t, vol, sube, dura, destino, sosten))
    o.start(t); o.stop(fin)
  }
  /** Soplo de ruido filtrado: golpes, viento, agua, arena. */
  function ruido(t, tipo, f, vol, sube, dura, destino, { hasta, q = 1 } = {}) {
    const s = ctx.createBufferSource(), b = ctx.createBiquadFilter()
    s.buffer = ruidoBase; s.loop = true
    b.type = tipo; b.Q.value = q; b.frequency.setValueAtTime(f, t)
    if (hasta) b.frequency.exponentialRampToValueAtTime(hasta, t + sube + dura)
    s.connect(b).connect(sobre(t, vol, sube, dura, destino))
    s.start(t, Math.random() * 0.9); s.stop(t + sube + dura + 0.03)
  }

  // --- Instrumentos: (tiempo, frecuencia, duración, volumen, destino) ---
  const INST = {
    marimba(t, f, d, v, x) { tono(t, 'sine', f, v, 0.004, 0.42, x); tono(t, 'sine', f * 3.95, v * 0.22, 0.002, 0.07, x) },
    kalimba(t, f, d, v, x) { tono(t, 'triangle', f, v, 0.003, 0.8, x); tono(t, 'sine', f * 5.4, v * 0.14, 0.002, 0.09, x) },
    cuerda(t, f, d, v, x) { tono(t, 'sawtooth', f, v * 0.62, 0.004, 0.3, x, { filtro: [Math.min(f * 7, 7000), f * 1.4] }) },
    flauta(t, f, d, v, x) { tono(t, 'triangle', f, v * 0.8, 0.045, 0.14, x, { sosten: Math.max(0.02, d - 0.12), vibrato: 0.006 }); ruido(t, 'bandpass', f * 2, v * 0.1, 0.02, 0.09, x, { q: 3 }) },
    metal(t, f, d, v, x) { for (const k of [0.996, 1.004]) tono(t, 'sawtooth', f * k, v * 0.36, 0.022, 0.12, x, { sosten: Math.max(0.03, d - 0.1), filtro: [Math.min(f * 6, 3800), f * 2.4] }) },
    bajo(t, f, d, v, x) { tono(t, 'triangle', f, v, 0.008, 0.16, x, { sosten: Math.max(0.02, d * 0.6) }); tono(t, 'sine', f * 2, v * 0.3, 0.006, 0.12, x) },
    colchon(t, f, d, v, x) { for (const k of [0.997, 1.003]) tono(t, 'triangle', f * k, v * 0.5, d * 0.3, d * 0.4, x, { sosten: d * 0.35 }) },
    bombo(t, f, d, v, x) { tono(t, 'sine', 128, v, 0.003, 0.2, x, { hasta: 42 }) },
    conga(t, f, d, v, x) { tono(t, 'sine', f, v, 0.003, 0.14, x, { hasta: f * 0.72 }); ruido(t, 'bandpass', 1500, v * 0.16, 0.002, 0.025, x) },
    caja(t, f, d, v, x) { ruido(t, 'highpass', 1700, v * 0.7, 0.002, 0.11, x); tono(t, 'triangle', 205, v * 0.6, 0.002, 0.08, x, { hasta: 140 }) },
    maraca(t, f, d, v, x) { ruido(t, 'highpass', 5600, v, 0.012, 0.045, x) },
    madera(t, f, d, v, x) { tono(t, 'sine', f, v, 0.002, 0.06, x, { hasta: f * 0.9 }) },
  }
  const arpegio = (t, notas, paso, inst, v, x = efectos) => notas.forEach((n, i) => INST[inst](t + i * paso, hz(n), paso, v, x))

  // --- Música ---
  // Un golpe de ritmo es una letra por corchea: . silencio, x normal, X fuerte, o/O grave.
  const BATERIA = { bombo: () => 0, caja: () => 0, maraca: () => 0, conga: (c) => (c === 'o' || c === 'O' ? 190 : 285), madera: (c) => (c === 'o' || c === 'O' ? 620 : 880) }
  const ACORDE = { '': [0, 4, 7], m: [0, 3, 7], 7: [0, 4, 10] }
  function voces(acorde) {
    const [, raiz, tipo] = /^([A-G][#b]?)(m|7)?$/.exec(acorde)
    const r = hz(raiz + '3')
    return ACORDE[tipo ?? ''].map((s) => r * 2 ** (s / 12))
  }
  /** Programa el compás `n` de una canción a partir de `t`; devuelve lo que dura. */
  function compas(id, n, t) {
    const c = CANCIONES[id], corchea = 30 / c.pulso
    const [nombre, vuelta] = (() => { let i = n % (c.forma.length * 8); return [c.forma[Math.floor(i / 8)], i] })()
    const s = c.partes[nombre[0]], b = vuelta % 8, llena = nombre.length > 1, notas = s.melodia[b].split(/\s+/)
    const cuando = (i) => t + i * corchea + (i % 2 ? corchea * (c.balanceo ?? 0) : 0)
    notas.forEach((x, i) => {
      if (x === '.' || x === '-') return
      let largo = 1
      while (notas[i + largo] === '-') largo++
      INST[s.voz](cuando(i), hz(x), largo * corchea, c.volumen[0], musica)
      if (llena) INST[c.doble](cuando(i), hz(x) * (c.octava ?? 2), largo * corchea, c.volumen[0] * 0.4, musica)
    })
    const v = voces(s.acordes[b]), raiz = v[0] / (v[0] > 185 ? 4 : 2)
    ;[...c.bajo].forEach((x, i) => { if (x !== '.') INST.bajo(cuando(i), x === 'q' ? raiz * 1.498 : x === 'o' ? raiz * 2 : raiz, corchea * 1.3, c.volumen[1], musica) })
    if (c.rasgueo) [...c.rasgueo].forEach((x, i) => { if (x !== '.') v.forEach((f, k) => INST[c.acompana](cuando(i) + k * 0.012, f * (c.sube ?? 1), corchea, c.volumen[2] * (x === 'X' ? 1.3 : 1), musica)) })
    if (c.arpegio) for (let i = 0; i < 8; i++) INST.kalimba(cuando(i), v[[0, 1, 2, 1, 0, 2, 1, 2][i]] * (i % 4 === 2 ? 4 : 2), corchea, c.volumen[2], musica)
    if (c.colchon) v.forEach((f) => INST.colchon(t, f, corchea * 8, c.colchon, musica))
    const final = b === 7
    for (const [inst, patron] of Object.entries(c.ritmo)) [...(final && c.redoble?.[inst] ? c.redoble[inst] : patron)].forEach((x, i, todo) => {
      if (x !== '.') INST[inst](cuando(i * (8 / todo.length)), BATERIA[inst](x), 0.1, c.volumen[3] * (x === 'X' || x === 'O' ? 1.35 : 0.85) * (inst === 'maraca' ? 0.3 : 1), musica)
    })
    if (c.pajaros && Math.random() < 0.3) { const f = 1900 + Math.random() * 900, p = t + Math.random() * corchea * 5; for (let i = 0; i < 3; i++) tono(p + i * 0.13, 'sine', f, 0.012, 0.02, 0.08, musica, { hasta: f * (i % 2 ? 0.8 : 1.35) }) }
    return corchea * 8
  }

  // --- Efectos ---
  const x = efectos, al = () => 0.94 + Math.random() * 0.12 // pequeña variación para que no canse
  const GOLPES = {
    Tierra: (t) => { tono(t, 'sine', 150 * al(), 0.8, 0.003, 0.26, x, { hasta: 42 }); ruido(t, 'lowpass', 900, 0.6, 0.002, 0.2, x, { hasta: 160 }); ruido(t + 0.07, 'bandpass', 700, 0.22, 0.003, 0.12, x) },
    Planta: (t) => { ruido(t, 'bandpass', 2600 * al(), 0.5, 0.004, 0.1, x, { hasta: 900, q: 1.4 }); tono(t, 'triangle', 320, 0.45, 0.002, 0.1, x, { hasta: 120 }); ruido(t + 0.08, 'highpass', 4200, 0.12, 0.02, 0.14, x) },
    Agua: (t) => { ruido(t, 'lowpass', 2400, 0.5, 0.004, 0.24, x, { hasta: 300 }); for (let i = 0; i < 3; i++) tono(t + 0.04 + i * 0.05, 'sine', 420 * al() + i * 130, 0.24, 0.004, 0.08, x, { hasta: 900 + i * 200 }) },
    Aire: (t) => { ruido(t, 'bandpass', 700, 0.6, 0.05, 0.2, x, { hasta: 3600, q: 2.2 }); tono(t + 0.05, 'triangle', 240, 0.4, 0.003, 0.12, x, { hasta: 90 }) },
    Rayo: (t) => { for (let i = 0; i < 4; i++) tono(t + i * 0.028, 'square', (900 + Math.random() * 1500), 0.1, 0.001, 0.035, x, { hasta: 180 }); ruido(t, 'highpass', 3000, 0.34, 0.001, 0.16, x); tono(t, 'sine', 130, 0.6, 0.003, 0.2, x, { hasta: 45 }) },
    Insecto: (t) => { tono(t, 'sawtooth', 190 * al(), 0.2, 0.006, 0.15, x, { hasta: 95, filtro: [2600, 500], vibrato: 0.12 }); ruido(t, 'bandpass', 3300, 0.32, 0.002, 0.05, x, { q: 3 }); ruido(t + 0.07, 'bandpass', 2500, 0.26, 0.002, 0.05, x, { q: 3 }) },
  }
  const FX = {
    // Menú
    toque: (t) => { INST.madera(t, 720 * al(), 0, 0.3, x); ruido(t, 'bandpass', 2600, 0.05, 0.001, 0.02, x) },
    tomar: (t) => { ruido(t, 'bandpass', 1800, 0.12, 0.01, 0.06, x, { hasta: 4200 }); INST.marimba(t + 0.01, hz('G5'), 0, 0.24, x) },
    soltar: (t) => { ruido(t, 'bandpass', 3600, 0.1, 0.01, 0.06, x, { hasta: 1400 }); INST.marimba(t + 0.01, hz('D5'), 0, 0.2, x) },
    error: (t) => { INST.conga(t, 190, 0, 0.42, x); INST.conga(t + 0.11, 145, 0, 0.42, x) },
    aviso: (t) => arpegio(t, ['G5', 'C6'], 0.08, 'kalimba', 0.24),
    botin: (t) => { arpegio(t, ['C6', 'E6', 'G6', 'C7'], 0.055, 'kalimba', 0.2); for (let i = 0; i < 4; i++) tono(t + 0.05 + i * 0.05, 'sine', 3100 * al(), 0.035, 0.001, 0.09, x) },
    comprar: (t) => { ruido(t, 'highpass', 5000, 0.12, 0.002, 0.05, x); tono(t + 0.04, 'sine', 1976, 0.14, 0.002, 0.1, x); tono(t + 0.12, 'sine', 2637, 0.16, 0.002, 0.28, x) },
    comer: (t) => { for (let i = 0; i < 3; i++) { ruido(t + i * 0.13, 'bandpass', 1300 * al(), 0.42, 0.004, 0.055, x, { q: 1.6 }); INST.conga(t + i * 0.13, 170 * al(), 0, 0.16, x) } tono(t + 0.42, 'sine', 420, 0.2, 0.02, 0.12, x, { hasta: 760 }) },
    criar: (t) => arpegio(t, ['E5', 'G5', 'B5', 'E6', 'D6', 'G6'], 0.1, 'kalimba', 0.24),
    huevo: (t) => { for (const d of [0, 0.16, 0.3]) ruido(t + d, 'bandpass', 2900 * al(), 0.5, 0.001, 0.05, x, { q: 2 }); arpegio(t + 0.42, ['G5', 'C6', 'E6', 'G6', 'C7'], 0.07, 'kalimba', 0.24); tono(t + 0.55, 'triangle', 620, 0.22, 0.02, 0.18, x, { hasta: 1250 }) },
    trabajo: (t) => { INST.madera(t, 880, 0, 0.32, x); INST.madera(t + 0.09, 620, 0, 0.32, x); INST.maraca(t + 0.18, 0, 0, 0.16, x) },
    // Pelea
    ronda: (t) => { INST.conga(t, 150, 0, 0.6, x); INST.conga(t + 0.1, 150, 0, 0.45, x); INST.conga(t + 0.2, 220, 0, 0.7, x); arpegio(t + 0.2, ['D5', 'A5'], 0.07, 'marimba', 0.24) },
    juega: (t) => ruido(t, 'bandpass', 900, 0.24, 0.05, 0.12, x, { hasta: 3200, q: 1.4 }),
    lanzar: (t) => { ruido(t, 'bandpass', 1200, 0.26, 0.06, 0.24, x, { hasta: 2800, q: 2.4 }); tono(t, 'sine', 520, 0.12, 0.02, 0.26, x, { hasta: 880 }) },
    critico: (t) => { tono(t, 'sine', 110, 0.8, 0.003, 0.34, x, { hasta: 34 }); arpegio(t + 0.03, ['E6', 'B6'], 0.05, 'kalimba', 0.24); ruido(t, 'highpass', 2600, 0.3, 0.001, 0.22, x) },
    // Golpe crítico: latigazo, trallazo metálico, bajo que retumba y un acorde que remata.
    critazo: (t) => {
      ruido(t, 'bandpass', 900, 0.5, 0.05, 0.05, x, { hasta: 6500, q: 1.6 })
      const g = t + 0.06
      ruido(g, 'highpass', 3200, 0.5, 0.001, 0.13, x); ruido(g, 'lowpass', 2200, 0.6, 0.002, 0.55, x, { hasta: 80 })
      tono(g, 'sine', 190, 0.68, 0.002, 0.75, x, { hasta: 27 }); tono(g, 'square', 95, 0.3, 0.002, 0.3, x, { hasta: 34, filtro: [900, 90] })
      for (const [f, v] of [[1568, 0.2], [2349, 0.17], [3136, 0.13], [4699, 0.08]]) tono(g + 0.01, 'sine', f, v, 0.001, 0.85, x, { vibrato: 0.004 })
      for (const n of ['E4', 'B4', 'E5', 'G#5']) INST.metal(g + 0.09, hz(n), 0.24, 0.24, x)
      arpegio(g + 0.13, ['E6', 'B6', 'E7'], 0.05, 'kalimba', 0.24)
      tono(g + 0.16, 'sine', 120, 0.45, 0.003, 0.4, x, { hasta: 30 })
    },
    tajo: (t) => { ruido(t, 'bandpass', 5200 * al(), 0.36, 0.008, 0.09, x, { hasta: 1100, q: 1.8 }); tono(t, 'sine', 2600, 0.05, 0.002, 0.1, x, { hasta: 1500 }) },
    bloqueo: (t) => { for (const f of [1240, 1870, 2960]) tono(t, 'sine', f * al(), 0.14, 0.001, 0.22, x); INST.madera(t, 420, 0, 0.5, x) },
    escudo: (t) => { tono(t, 'triangle', 330, 0.3, 0.02, 0.2, x, { hasta: 660 }); tono(t + 0.06, 'sine', 1320, 0.1, 0.01, 0.26, x) },
    cura: (t) => arpegio(t, ['C5', 'E5', 'G5', 'C6'], 0.06, 'flauta', 0.2),
    estado: (t) => tono(t, 'triangle', 560, 0.26, 0.01, 0.24, x, { hasta: 230, vibrato: 0.05 }),
    combo: (t) => arpegio(t, ['G5', 'B5', 'D6', 'G6'], 0.045, 'marimba', 0.3),
    falla: (t) => { tono(t, 'triangle', 300, 0.3, 0.01, 0.13, x, { hasta: 230 }); tono(t + 0.16, 'triangle', 230, 0.3, 0.01, 0.24, x, { hasta: 130 }) },
    caida: (t) => { tono(t, 'triangle', 640, 0.32, 0.01, 0.42, x, { hasta: 110, vibrato: 0.03 }); GOLPES.Tierra(t + 0.36) },
    vapor: (t) => { ruido(t, 'highpass', 2400, 0.34, 0.03, 0.42, x); tono(t, 'triangle', 980, 0.13, 0.05, 0.32, x, { hasta: 1320 }) },
    trueno: (t) => { GOLPES.Rayo(t); ruido(t + 0.04, 'lowpass', 420, 0.8, 0.03, 0.8, x, { hasta: 70 }) },
    apagon: (t) => tono(t, 'sawtooth', 260, 0.24, 0.01, 0.8, x, { hasta: 38, filtro: [1500, 90] }),
    viento: (t) => ruido(t, 'bandpass', 420, 0.6, 0.35, 0.6, x, { hasta: 1700, q: 2.4 }),
    marea: (t) => { ruido(t, 'lowpass', 500, 0.55, 0.4, 0.7, x, { hasta: 2200 }); GOLPES.Agua(t + 0.45) },
    rocas: (t) => { GOLPES.Tierra(t); GOLPES.Tierra(t + 0.13) },
    confirmar: (t) => { INST.conga(t, 220, 0, 0.5, x); arpegio(t, ['C5', 'G5'], 0.07, 'marimba', 0.3) },
    prisa: (t) => INST.madera(t, 1050, 0, 0.36, x),
    // Finales
    victoria: (t) => { arpegio(t, ['G4', 'C5', 'E5'], 0.12, 'metal', 0.3); for (const n of ['C5', 'E5', 'G5']) INST.metal(t + 0.38, hz(n), 0.32, 0.2, x); for (const n of ['D5', 'F5', 'A5']) INST.metal(t + 0.8, hz(n), 0.16, 0.2, x); for (const n of ['E5', 'G5', 'C6']) INST.metal(t + 1.06, hz(n), 1, 0.22, x); arpegio(t + 1.06, ['C6', 'E6', 'G6', 'C7', 'G6', 'C7'], 0.09, 'kalimba', 0.2); INST.bombo(t + 0.38, 0, 0, 0.7, x); INST.bombo(t + 1.06, 0, 0, 0.8, x); INST.caja(t + 1.06, 0, 0, 0.3, x) },
    derrota: (t) => { arpegio(t, ['G4', 'F4', 'Eb4'], 0.32, 'flauta', 0.34); INST.flauta(t + 0.98, hz('D4'), 0.9, 0.34, x); for (const n of ['G3', 'B3', 'D4']) INST.colchon(t + 0.98, hz(n), 1.4, 0.16, x) },
  }
  return { pista, compas, tocar: (id, t) => (id.startsWith('golpe:') ? GOLPES[id.slice(6)] : FX[id])(t), efectos: [...Object.keys(FX), ...Object.keys(GOLPES).map((g) => 'golpe:' + g)] }
}
