// Cuerpos de las seis especies: dinosaurios redondos como una bolita, con la cara hacia nosotros y patitas de botón.
// Miran a la derecha. La forma es la misma en todas, y así cualquier pieza encaja; cambian el color, los adornos de la cara y las marcas.
// Lienzo de trabajo de 1016 × 800; `campo()` lo pasa al espacio del juego.
import { LOMOS } from './lomos.js'
import { E, F, L, P, T } from './trazos.js'

export const campo = (dentro) => `<g transform="translate(-22 -22) scale(.25)">${dentro}</g>`

/** Luz, base y sombra de la piel, panza, marcas, rubor, cuernos y contorno. */
export const TONOS = {
  Tierra: { claro: '#ffb67a', base: '#ee8a4b', hondo: '#c05a2b', panza: '#ffdcae', marca: '#a8492a', rubor: '#ff6a4d', cuerno: '#ffe9bd', tinta: '#4a2014' },
  Rayo: { claro: '#fff08a', base: '#ffd932', hondo: '#eda21c', panza: '#fff6c4', marca: '#ea8f12', rubor: '#ff8a4a', cuerno: '#fff3cf', tinta: '#563307' },
  Agua: { claro: '#94f1f3', base: '#41cfe2', hondo: '#1b94c0', panza: '#dffbf3', marca: '#1787b4', rubor: '#ff9490', cuerno: '#5fc0dc', tinta: '#0c3c5a' },
  Aire: { claro: '#cbb2ff', base: '#9c7be8', hondo: '#6a49bd', panza: '#eadfff', marca: '#7150c4', rubor: '#ff86bf', cuerno: '#ffc23f', tinta: '#2c1a5c' },
  Insecto: { claro: '#ffb3da', base: '#fa76b8', hondo: '#cf3f8d', panza: '#ffe0ef', marca: '#d9458f', rubor: '#ff4f86', cuerno: '#ff8fb4', tinta: '#5a1240' },
  Planta: { claro: '#c9ee76', base: '#8fd048', hondo: '#539f33', panza: '#ecf8bd', marca: '#4f9a35', rubor: '#ffa46a', cuerno: '#e9b878', tinta: '#1c4420' },
}

export const CUERPO = 'M250 508 C244 334 376 210 566 210 C740 210 844 336 844 498 C844 616 750 690 546 690 C356 690 256 628 250 508Z'
const COLA = 'M276 482 C244 514 214 522 188 504 C164 490 150 508 160 532 C182 596 236 628 318 634Z'

/** Cuerno romo: base en el origen, punta hacia arriba. */
export const cuerno = (x, y, g, s = 1, f = '#fff1d2') => `<g transform="translate(${x} ${y}) rotate(${g}) scale(${s})">${P('M-34 10 C-34 -18 -18 -66 -4 -80 C2 -86 10 -84 14 -76 C28 -52 36 -16 34 8 C16 20 -16 20 -34 10Z', f, 10 / s)}${F('M8 -76 C26 -48 32 -16 30 6 C20 12 12 13 4 13 C16 -16 16 -46 8 -76Z', '#8a3f1c', 0.24)}${L('M-16 -14 C-14 -32 -10 -44 -4 -54', '#fff', 8, 0.65)}</g>`

/** Aleta pequeña en forma de hoja, con dos nervios. */
const aleta = (x, y, g, s) => `<g transform="translate(${x} ${y}) rotate(${g}) scale(${s})">${P('M-32 10 C-46 -22 -34 -66 8 -96 C38 -64 46 -20 32 10 Q0 24 -32 10Z', '#56bde0', 10 / s)}${F('M8 -90 C34 -60 42 -20 28 8 Q14 16 2 16 C16 -20 18 -56 8 -90Z', '#1f7fae', 0.4)}${L('M-18 -8 C-20 -30 -14 -46 -4 -60', '#d9f8fb', 8, 0.85)}</g>`
/** Abanico de varillas, como las orejas de un ajolote de fantasía. */
const abanico = (x, y, g, s) => `<g transform="translate(${x} ${y}) rotate(${g}) scale(${s})">${P('M-14 14 C-34 -20 -62 -52 -74 -92 Q-52 -92 -42 -108 Q-22 -100 0 -124 Q22 -100 42 -108 Q52 -92 74 -92 C62 -52 34 -20 14 14Z', '#ffc98f', 10 / s)}${F('M-14 14 C-34 -20 -62 -52 -74 -92 Q-58 -92 -48 -100 C-34 -60 -14 -22 0 14Z', '#ff8f6b', .55)}${L('M0 6 L0 -112 M-6 6 L-42 -98 M6 6 L42 -98 M-10 8 L-68 -86 M10 8 L68 -86', '#d9356f', 7, .85)}${L('M-24 -84 Q0 -98 24 -84', '#fff', 6, .55)}</g>`
const ala = (t, x, y, g, s, clase) => `<g transform="translate(${x} ${y}) rotate(${g}) scale(${s})"><g class="ala ${clase}">${P('M10 24 C-30 34 -74 30 -104 8 C-128 14 -156 2 -166 -20 C-150 -20 -146 -26 -150 -34 C-178 -40 -196 -62 -196 -88 C-178 -82 -170 -86 -172 -98 C-190 -116 -194 -142 -184 -164 C-130 -150 -34 -104 12 -22Z'  , '#d9c4ff', 10 / s)}${F('M12 -22 C-34 -104 -130 -150 -184 -164 C-188 -152 -189 -140 -186 -128 C-130 -112 -60 -76 -8 0Z', t.base)}${L('M-10 6 L-96 -6 M-14 -10 L-140 -50 M-26 -34 L-164 -112', t.marca, 7, 0.55)}</g></g>`

export const ESPECIES = {
  // Estegosaurio
  Planta: {
    detras: (t) => cuerno(812, 356, 56, 0.6, t.cuerno) + cuerno(842, 432, 80, 0.58, t.cuerno) + cuerno(846, 502, 98, 0.44, t.cuerno),
    delante: (t) => cuerno(754, 326, 12, 0.72, t.cuerno) + cuerno(540, 324, -8, 0.78, t.cuerno) + cuerno(452, 368, -70, 0.66, t.cuerno) + cuerno(430, 446, -88, 0.64, t.cuerno) + cuerno(446, 514, -102, 0.44, t.cuerno),
    marcas: (t) => E(318, 440, 14, 20, t.marca, 10, 0.85) + E(352, 398, 8, 9, t.marca, 0, 0.85) + E(330, 480, 7, 8, t.marca, 0, 0.85) + E(272, 446, 14, 40, t.marca, 8, 0.7),
  },
  // Anquilosaurio
  Tierra: {
    ceno: true,
    detras: (t) => cuerno(800, 334, 50, 0.72, t.cuerno) + cuerno(842, 440, 84, 0.62, t.cuerno),
    delante: () => '',
    marcas: (t) => `<g clip-path="url(#cuerpo)">${P('M226 574 C210 330 360 180 566 190 C660 194 740 214 780 262 C660 246 556 306 516 408 C482 500 392 578 226 574Z', '#8f5233', 12)}${F('M226 574 C214 470 236 390 276 330 C268 440 330 500 470 480 C420 540 340 578 226 574Z', '#5b2d1c', .5)}${F('M330 268 C400 206 520 190 640 212 C540 214 420 246 356 318Z', '#d08a58', .75)}${L('M286 372 L372 398 L400 480 M372 398 L432 316 L396 246 M432 316 L516 330 M516 330 L560 268 L540 200 M560 268 L640 246 M400 480 L330 560 M400 480 L478 462', '#4a2014', 9, .75)}${L('M250 574 C392 574 478 498 510 408 C550 308 652 248 776 268', '#e2a56c', 12)}</g>`
      + [[330, 330, -44, .5], [306, 470, -78, .46], [402, 352, -36, .5], [464, 262, -20, .48], [590, 226, 6, .44], [372, 452, -62, .44], [486, 390, -40, .42]].map(([x, y, g, e]) => cuerno(x, y, g, e, t.cuerno)).join('') + E(642, 560, 9, 7, t.marca, 0, .5) + E(690, 580, 12, 8, t.marca, 0, .5) + E(730, 552, 8, 6, t.marca, 0, .5),
  },
  // Triceratops
  Rayo: {
    // La gola es una herradura de ondas que rodea la cara, con una púa entre onda y onda.
    delante: (t) => [[473,455,-100],[481,363,-71],[533,286,-43],[618,242,-14],[714,242,14],[799,286,43],[851,363,71],[859,455,100]].map(([x, y, g]) => cuerno(x, y, g, 0.5, t.cuerno)).join('')
      + F('M515 537 Q450 515 477 455 Q431 406 484 364 Q468 301 536 289 Q554 225 619 246 Q666 198 713 246 Q778 225 796 289 Q864 301 848 364 Q901 406 855 455 Q882 515 817 537 C770 588 748 560 764 526 A156 148 0 1 0 568 526 C584 560 560 588 515 537Z', '#f8bd55') + L('M764 526 A156 148 0 1 0 568 526', t.marca, 9, 0.5) + L('M515 537 Q450 515 477 455 Q431 406 484 364 Q468 301 536 289 Q554 225 619 246 Q666 198 713 246 Q778 225 796 289 Q864 301 848 364 Q901 406 855 455 Q882 515 817 537 Q791 561 773 555 M515 537 Q541 561 559 555', t.tinta, 10) + L('M483 454 L504 450 M490 366 L511 373 M540 293 L555 309 M620 251 L626 273 M712 251 L706 273 M792 293 L777 309 M842 366 L821 373 M849 454 L828 450', t.tinta, 7, 0.28) + L('M534 330 C556 292 594 266 634 258', '#fff', 10, 0.5)
      + cuerno(738, 342, 12, 0.86, t.cuerno) + cuerno(594, 342, -12, 0.9, t.cuerno) + cuerno(667, 456, 1, 0.4, t.cuerno),
    marcas: (t) => F('M352 386 L318 468 L350 460 L334 526 L394 438 L358 444 L380 382Z', '#fffbe2', 0.95) + E(300, 440, 11, 16, t.marca, 10, 0.6) + E(420, 306, 13, 9, t.marca, -36, 0.6) + E(458, 280, 8, 6, t.marca, -30, 0.6),
  },
  // Espinosaurio
  Agua: {
    morro: true,
    detras: () => aleta(806, 340, 48, 0.74) + aleta(840, 420, 78, 0.74) + aleta(842, 494, 100, 0.56),
    delante: (t) => aleta(478, 348, -46, 0.8) + aleta(440, 428, -78, 0.82) + aleta(456, 506, -104, 0.6) + E(667, 476, 66, 36, t.panza, 0, 0.6) + E(656, 454, 4.5, 5, T, 10) + E(678, 454, 4.5, 5, T, -10),
    marcas: (t) => E(292, 440, 13, 38, t.marca, 12, 0.6) + E(338, 366, 13, 36, t.marca, 32, 0.6) + E(404, 304, 12, 32, t.marca, 52, 0.6) + E(348, 470, 9, 12, t.marca, 10, 0.5) + E(388, 408, 9, 11, t.marca, 20, 0.5) + E(570, 300, 14, 9, t.marca, -20, 0.5) + E(604, 278, 8, 6, t.marca, -12, 0.5),
  },
  // Pterosaurio
  Aire: {
    pico: true,
    detras: (t) => ala(t, 806, 410, 150, 0.68, 'lejos') + P('M430 268 C404 206 372 158 322 128 C306 118 312 100 332 102 C430 106 540 146 610 220Z', t.base) + F('M322 128 C306 118 312 100 332 102 C362 103 392 108 420 116 C404 134 392 152 384 178 C366 158 346 142 322 128Z', t.rubor),
    delante: (t) => ala(t, 452, 500, 8, 0.92, 'cerca'),
    marcas: (t) => E(560, 296, 12, 9, t.panza, -30, 0.9) + E(594, 274, 8, 6, t.panza, -20, 0.9),
  },
  // Bicho con branquias de ajolote
  Insecto: {
    pestanas: true,
    detras: () => abanico(806, 356, 50, 0.92) + abanico(836, 470, 88, 0.8),
    delante: () => abanico(500, 360, -44, 0.92) + abanico(480, 470, -84, 0.84),
    marcas: () => E(330, 430, 20, 20, '#ffd3e8', 0, 0.8) + E(372, 390, 12, 12, '#fff', 0, 0.55) + E(312, 484, 9, 9, '#fff', 0, 0.55) + E(370, 446, 7, 7, '#fff', 0, 0.55),
  },
}

/** Definiciones comunes. Van una sola vez en la página (ver App.svelte). */
export const DEFS = `<defs>${Object.entries(TONOS).map(([m, t]) => `<linearGradient id="tono-${m}" x1="0" y1="0" x2=".35" y2="1"><stop offset="0" stop-color="${t.claro}"/><stop offset=".5" stop-color="var(--${m})"/><stop offset="1" stop-color="color-mix(in oklab, var(--${m}) 74%, ${t.tinta})"/></linearGradient><radialGradient id="piel-${m}" gradientUnits="userSpaceOnUse" cx="470" cy="320" r="470"><stop stop-color="${t.claro}"/><stop offset=".5" stop-color="${t.base}"/><stop offset="1" stop-color="${t.hondo}"/></radialGradient>`).join('')}<clipPath id="cuerpo"><path d="${CUERPO}"/></clipPath></defs>`

/** Patita de botón: `y` es la planta. El trazo queda abierto por arriba para fundirse con el cuerpo. */
export const pata = (x, y, piel, n, tono) => {
  const d = `M${x - 46} ${y - 92} C${x - 40} ${y - 50} ${x - 34} ${y} ${x} ${y} C${x + 34} ${y} ${x + 40} ${y - 50} ${x + 48} ${y - 92}`
  return `<g class="pata p${n}" style="transform-origin:${x}px ${y - 80}px"><path d="${d}Z" fill="${piel}"/>${tono ? `<path d="${d}Z" fill="${tono}" opacity=".85"/>` : ''}${L(d, T, 10)}</g>`
}

export const ojoAbierto = (x, y) => `<g class="ojo" style="transform-origin:${x}px ${y}px">${E(x, y, 27, 32, T)}${E(x, y + 13, 17, 13, '#fff', 0, 0.16)}${E(x + 7, y - 12, 11, 12, '#fff')}${E(x - 9, y + 13, 5.5, 5.5, '#fff', 0, 0.85)}</g>`
const ojoFeliz = (x, y) => L(`M${x - 25} ${y + 9} Q${x} ${y - 28} ${x + 25} ${y + 9}`, T, 11)
const ojoSueno = (x, y) => L(`M${x - 25} ${y + 2} Q${x} ${y + 18} ${x + 25} ${y + 2}`, T, 11)
export const ojoCaido = (x, y) => L(`M${x - 18} ${y - 18} L${x + 18} ${y + 18} M${x + 18} ${y - 18} L${x - 18} ${y + 18}`, T, 11)

export const BOCAS = [
  // Gatito
  (x, y) => L(`M${x - 32} ${y - 2} Q${x - 26} ${y + 13} ${x - 13} ${y + 9} Q${x - 3} ${y + 6} ${x} ${y - 2} Q${x + 3} ${y + 6} ${x + 13} ${y + 9} Q${x + 26} ${y + 13} ${x + 32} ${y - 2}`, T, 9),
  // Risa
  (x, y) => P(`M${x - 32} ${y - 6} Q${x} ${y + 6} ${x + 32} ${y - 6} C${x + 34} ${y + 24} ${x + 18} ${y + 42} ${x} ${y + 42} C${x - 18} ${y + 42} ${x - 34} ${y + 24} ${x - 32} ${y - 6}Z`, '#8d2f3c', 9) + F(`M${x - 19} ${y + 28} Q${x} ${y + 10} ${x + 19} ${y + 28} Q${x + 10} ${y + 37} ${x} ${y + 37} Q${x - 10} ${y + 37} ${x - 19} ${y + 28}Z`, '#ff9a9c'),
  // Sonrisa
  (x, y) => L(`M${x - 26} ${y} Q${x} ${y + 24} ${x + 26} ${y}`, T, 9),
]

/** Número fijo para cada dinosaurio: decide su expresión, siempre la misma. */
const seña = (ids) => [...ids.join('')].reduce((h, c) => (h * 31 + c.charCodeAt(0)) >>> 0, 7)

/** Cuerpo completo. Devuelve las capas entre las que se colocan las demás piezas. */
export function cuerpo(m, acabado, caido, piezas) {
  const c = ESPECIES[m], t = TONOS[m], piel = acabado || `url(#piel-${m})`, h = seña(piezas)
  const [detras, delante] = LOMOS[piezas[2]]?.(t) ?? ['', '']
  const ojo = caido ? ojoCaido : h % 7 === 0 ? ojoFeliz : h % 7 === 1 && !c.ceno ? ojoSueno : ojoAbierto
  const sombra = acabado ? T : t.hondo, op = acabado ? 0.16 : 0.55
  const lejos = acabado ? '' : t.hondo
  return {
    sombra: E(536, 704, 290, 30, '#0b1318', 0, 0.18),
    cola: P(COLA, piel, 10) + F('M166 540 C190 594 240 624 318 630 L318 600 C250 598 200 572 166 540Z', t.panza, 0.9) + F('M226 519 C222 540 230 556 244 558 C254 548 256 526 254 505Z', t.marca, 0.65),
    detras,
    adornos: c.detras?.(t) ?? '',
    lejos: pata(352, 700, piel, 1, lejos) + pata(728, 704, piel, 2, ''),
    // Luz arriba y sombra lisa abajo y por la espalda, como en una pegatina.
    tronco: P(CUERPO, piel, 10) + `<g clip-path="url(#cuerpo)"><path d="M200 150 H900 V740 H200Z M872 440 C872 580 742 652 566 652 C392 652 296 580 276 452 C262 330 340 160 566 160 C760 160 872 290 872 440Z" fill-rule="evenodd" fill="${sombra}" opacity="${op}"/>${E(652, 640, 106, 76, t.panza)}<path d="M540 662 C620 660 700 650 780 610 L780 700 L540 700Z" fill="${sombra}" opacity="${op * 0.32}"/>${L('M612 228 C742 240 818 330 828 452', '#fff', 13, 0.5)}</g>` + c.marcas(t)
      // Brillo de juguete barnizado.
      + (c.ceno ? '' : F('M296 412 C312 340 356 288 414 262 C432 256 440 270 428 282 C384 312 350 356 334 416 C326 440 292 438 296 412Z', '#fff', .5) + E(312, 470, 13, 17, '#fff', 12, .5)),
    delante,
    cara: (c.delante?.(t) ?? '') + (m === 'Rayo' ? E(556, 482, 21, 15, t.rubor, 0, 0.8) + E(776, 480, 19, 15, t.rubor, 0, 0.8) : E(538, 476, 27, 18, t.rubor, 0, 0.8) + E(786, 470, 23, 17, t.rubor, 0, 0.8))
      + ojo(584, 436) + ojo(746, 434) + (c.ceno && !caido ? L('M548 392 L612 412 M784 390 L720 410', T, 13) : '')
      + (c.pico ? P('M616 462 C632 426 712 426 728 462 C722 496 696 536 672 536 C648 536 622 496 616 462Z', t.cuerno, 9) + F('M622 474 Q672 498 722 474 C712 504 692 534 672 534 C652 534 632 504 622 474Z', '#e8842a', .7) + F('M640 452 Q654 438 676 440', '#fff', .7) + L('M620 468 Q672 494 724 468', T, 7) + L('M656 450 h1 M688 450 h1', T, 8)
        : caido ? L('M646 486 Q672 462 698 484', T, 9) : BOCAS[[0, 1, 1, 2][(h >>> 3) % 4]](667, m === 'Rayo' || c.morro ? 480 : 466))
      + (c.pestanas && !caido ? L('M560 424 l-15 -9 M556 440 l-16 -2 M770 422 l13 -9 M774 438 l14 -2', T, 7) : ''),
    cerca: pata(520, 716, piel, 3, ''),
  }
}
