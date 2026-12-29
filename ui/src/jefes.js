// Los seis jefes. Ninguno es un dinosaurio: son los otros habitantes del taller, hechos con el mismo molde redondo.
// Lienzo de 1016 × 800, como las especies, mirando a la derecha. Las clases (torso, cola, pata, garra, ala, copete, ojo) son las que mueve estilo.css.
import { BOCAS, CUERPO, campo, ojoAbierto, ojoCaido, pata } from './especies.js'
import { E, F, L, O, P, T } from './trazos.js'

const TONOS = {
  vasija: { base: '#fbb39b', hondo: '#e58d76', panza: '#ffe8d6', marca: '#d9705a', rubor: '#f0705a', tinta: '#4d2722' },
  remache: { base: '#cbd0ea', hondo: '#a0a7d0', panza: '#f0f1fb', marca: '#8289b4', rubor: '#f58f94', tinta: '#2f3150' },
  liquen: { base: '#cdeaa2', hondo: '#9cc777', panza: '#f5f9d9', marca: '#7fb05c', rubor: '#f5a08a', tinta: '#2f4a2c' },
  veleta: { base: '#f3f9fd', hondo: '#bcd6e6', panza: '#fff4cf', marca: '#8fb9cf', rubor: '#ff9f9a', tinta: '#28465c' },
  marea: { base: '#a9cff8', hondo: '#7ba6e2', panza: '#e3f2ff', marca: '#5f8bd0', rubor: '#ff9fb0', tinta: '#253a68' },
  reina: { base: '#d3b1f0', hondo: '#ab82d4', panza: '#f3e6ff', marca: '#8f62bd', rubor: '#ff8fb4', tinta: '#42265e' },
}
const LATON = '#f9cf6b', ROJO = '#f0705f'

/** Bolita mediana, para los que llevan algo grande a la espalda. */
const MEDIANO = 'M404 508 C400 386 500 304 636 304 C774 304 866 388 866 502 C866 618 778 692 636 692 C490 692 408 624 404 508Z'
const BABOSA = 'M92 664 C116 590 180 540 252 504 C246 334 376 210 566 210 C740 210 844 336 844 498 C846 566 872 610 910 652 C934 690 902 716 862 700 Q830 684 798 702 Q766 720 734 702 Q702 684 670 702 Q638 720 606 702 Q574 684 542 702 Q510 720 478 702 Q446 684 414 702 Q382 720 350 702 Q318 684 286 702 Q254 720 222 702 Q190 684 158 702 C120 718 82 700 92 664Z'

/** Cuerpo con la luz arriba, la sombra abajo y por la espalda, y el contorno encima. */
const bola = (id, d, t, panza = [652, 640, 106, 76], dentro = '') => `<clipPath id="bola-${id}"><path d="${d}"/></clipPath><path d="${d}" fill="${t.hondo}"/><g clip-path="url(#bola-${id})"><path d="${d}" fill="${t.base}" transform="translate(30 -40)"/>${panza ? E(...panza, t.panza) : ''}${dentro}</g>${L(d, T, 10)}`
const brillo = (x = 0, y = 0) => `<g transform="translate(${x} ${y})">${L('M640 236 C742 254 806 330 818 430', '#fff', 14, 0.45)}${E(704, 296, 14, 10, '#fff', 34, 0.7)}${E(730, 322, 6, 5, '#fff', 34, 0.7)}</g>`
const sombra = (rx = 300) => `<g class="sombra" style="transform-origin:112px 154px">${campo(E(536, 704, rx, 30, '#0b1318', 0, 0.18))}</g>`
const jefe = (dentro, rx, bajo = '') => `${sombra(rx)}<g class="suelo">${campo(bajo)}</g><g class="torso" style="transform-origin:112px 156px">${campo(dentro)}</g>`
const mueve = (clase, x, y, dentro) => `<g class="${clase}" style="transform-origin:${x}px ${y}px">${dentro}</g>`
const pon = (x, y, g, s, dentro) => `<g transform="translate(${x} ${y}) rotate(${g}) scale(${s})">${dentro}</g>`
/** Brazo o tentáculo con contorno. */
const tubo = (d, c, w) => L(d, T, w + 20) + L(d, c, w)
const ojos = (k, x1 = 584, x2 = 746, y = 437) => (k ? ojoCaido : ojoAbierto)(x1, y) + (k ? ojoCaido : ojoAbierto)(x2, y)
const rubor = (t, x1 = 538, x2 = 790, y = 476) => E(x1, y, 27, 18, t.rubor, 0, 0.8) + E(x2, y - 4, 23, 17, t.rubor, 0, 0.8)
const boca = (k, x, y, n) => k ? L(`M${x - 24} ${y + 16} Q${x} ${y - 8} ${x + 24} ${y + 16}`, T, 9) : BOCAS[n](x, y)

const pinza = (t) => tubo('M0 60 L0 0', t.base, 36) + P('M-24 14 C-92 -4 -124 -72 -104 -138 C-92 -180 -58 -206 -24 -208 C-38 -176 -36 -146 -20 -124 L2 -138 L12 -108 C34 -126 46 -150 44 -178 C92 -156 112 -96 92 -44 C78 -8 38 22 -24 14Z', t.base, 10) + F('M52 -170 C92 -144 108 -92 90 -46 C74 -8 38 20 -22 12 C40 -16 66 -80 52 -170Z', t.hondo, 0.8) + L('M-84 -96 C-86 -130 -74 -160 -54 -178', '#fff', 11, 0.65)

/** La Vasija Hueca: un cangrejo ermitaño que vive en una vasija remendada. */
function vasija(k) {
  const t = TONOS.vasija
  const casa = 'M-222 12 C-222 -106 -140 -168 -92 -188 L-98 -262 L98 -262 L92 -188 C140 -168 222 -106 222 12 C222 142 124 216 0 216 C-124 216 -222 142 -222 12Z'
  const vaso = bola('vasija-casa', casa, { base: '#e8a878', hondo: '#c98258' }, null, F('M-230 -40 Q0 40 230 -40 L230 34 Q0 114 -230 34Z', '#ffe6bd') + L('M-230 -40 Q0 40 230 -40 M-230 34 Q0 114 230 34', T, 8) + L('M-206 8 L-172 -4 L-140 36 L-102 14 L-66 56 L-28 26 L10 62 L46 24', '#d9705a', 10))
    + P('M-122 -252 C-138 -290 -124 -312 -92 -314 L92 -314 C124 -312 138 -290 122 -252 Q0 -226 -122 -252Z', '#f6c194', 10) + E(0, -304, 88, 15, '#5a2c22') + L('M-98 -272 Q-60 -260 -22 -258', '#fff', 10, 0.5)
    + L('M-186 -60 C-176 -100 -156 -124 -132 -140', '#fff', 14, 0.55) + L('M-150 176 L-126 150 L-146 124', T, 8)
    + pon(-24, -122, -8, 1, P('M-44 -40 L42 -44 L46 38 L-42 42Z', '#86c6d6', 8) + L('M-58 -18 h26 M-58 14 h26 M34 -20 h26 M36 12 h26 M-20 -56 v26 M16 -58 v26 M-18 28 v26 M18 26 v26', '#fff8e6', 8))
  return jefe(`${mueve('copete', 380, 640, pon(372, 440, -15, 1.02, vaso))}
    ${pata(470, 706, t.base, 1, t.hondo)}${pata(806, 704, t.base, 2, t.hondo)}${pon(868, 480, 24, 0.94, mueve('garra', 0, 0, pinza(t)))}
    ${bola('vasija', MEDIANO, t, [640, 662, 112, 70])}${brillo(8, 88)}
    ${E(476, 446, 11, 9, t.marca, 0, 0.6)}${E(500, 416, 8, 7, t.marca, 0, 0.6)}${E(462, 482, 7, 6, t.marca, 0, 0.6)}
    ${pata(566, 716, t.base, 3, '')}${pata(706, 716, t.base, 1, '')}
    ${mueve('copete', 636, 310, tubo('M588 316 C584 268 566 242 536 232', t.base, 14) + O(530, 230, 17, t.marca, 9) + tubo('M690 316 C698 268 718 246 746 240', t.base, 14) + O(752, 238, 17, t.marca, 9))}
    ${rubor(t, 512, 778, 512)}${ojos(k, 562, 726, 470)}${k ? '' : L('M538 424 Q560 410 584 418 M706 418 Q730 410 752 424', T, 9)}${boca(k, 644, 504, 1)}
    ${pon(420, 560, -22, 0.7, mueve('garra', 0, 0, pinza(t)))}`, 330)
}

/** Don Remache: un rinoceronte caldera con chimenea y cuerno de latón. */
function remache(k) {
  const t = TONOS.remache
  const pie = (x, y, n, tono) => pata(x, y, t.base, n, tono).replace('</g>', [-19, 0, 19].map((d) => E(x + d, y - 9 - (d ? 4 : 0), 8, 7, '#fff8ea')).join('') + '</g>')
  const oreja = (x, y, g) => pon(x, y, g, 1, P('M-44 20 C-58 -34 -40 -84 4 -100 C46 -74 58 -28 42 20Z', t.base, 10) + F('M-22 14 C-30 -24 -20 -54 4 -68 C28 -48 34 -18 24 14Z', '#f7b7b6'))
  const remaches = [[472, 254], [434, 342], [418, 440], [428, 538], [462, 630]].map(([x, y]) => E(x, y, 9, 9, T)).join('')
  return jefe(`${mueve('cola', 270, 500, tubo('M282 512 C214 520 180 486 156 520', t.base, 20) + P('M168 500 C128 494 100 526 104 572 C142 582 178 556 182 522Z', t.marca, 10))}
    ${pon(398, 282, -20, 1, P('M-52 20 L-46 -128 L46 -128 L52 20Z', '#99a2c4', 10) + F('M12 14 L10 -122 L42 -122 L46 14Z', '#6a7299', 0.5) + P('M-70 -124 C-78 -164 -66 -176 -48 -176 L48 -176 C66 -176 78 -164 70 -124 Q0 -108 -70 -124Z', LATON, 10) + L('M-48 -152 h40', '#fff', 11, 0.7))}
    <g class="vapor">${O(322, 52, 34, '#fff', 9)}${O(256, 26, 22, '#fff', 9)}${O(376, 10, 20, '#fff', 9)}</g>
    ${oreja(534, 236, -24)}${oreja(782, 296, 36)}${pie(352, 700, 1, t.hondo)}${pie(738, 704, 2, '')}
    ${bola('remache', CUERPO, t, [652, 650, 106, 70], L('M492 190 Q340 450 492 710', T, 74) + L('M492 190 Q340 450 492 710', LATON, 54) + L('M474 240 Q360 420 418 610', '#fff', 9, 0.45) + remaches)}${brillo()}
    ${O(318, 440, 47, LATON, 10)}${O(318, 440, 31, '#fffaf0', 7)}${L('M299 446 A20 20 0 0 1 337 446', ROJO, 8)}${L('M318 450 L332 424', T, 8)}
    ${rubor(t, 520, 802, 484)}${E(664, 520, 118, 62, t.panza)}${L('M568 484 C600 454 726 454 760 484', t.marca, 7, 0.45)}
    ${P('M606 486 C600 390 628 262 690 172 C698 162 710 166 712 178 C736 290 738 396 726 484 Q668 514 606 486Z', LATON, 10)}${F('M706 184 C732 290 736 396 724 482 Q706 492 686 496 C708 410 716 290 706 184Z', '#d98f35', 0.5)}${L('M610 440 Q668 464 728 438 M622 372 Q674 392 730 370 M644 302 Q684 316 724 300', T, 8)}${L('M646 350 C654 300 668 262 684 232', '#fff', 11, 0.7)}
    ${E(588, 514, 9, 11, T, 14)}${E(744, 512, 9, 11, T, -14)}${boca(true, 666, 538)}
    ${ojos(k, 556, 778, 434)}${k ? '' : L('M520 384 L586 404 M812 382 L750 402', T, 14)}
    ${pie(520, 716, 3, '')}`, 300)
}

const seta = (x, y, g, s, c) => pon(x, y, g, s, P('M-26 24 C-18 -30 -22 -50 -26 -74 L28 -74 C24 -46 24 -24 34 24Z', '#fff6e0', 10 / s) + P('M-86 -62 C-88 -138 -44 -172 4 -172 C54 -172 94 -134 92 -62 Q2 -34 -86 -62Z', c, 10 / s) + F('M60 -150 C84 -130 94 -98 90 -64 Q56 -50 10 -48 C52 -70 66 -108 60 -150Z', '#7a2a30', 0.2) + E(-34, -116, 17, 14, '#fff', -20, 0.95) + E(22, -136, 13, 11, '#fff', 0, 0.95) + E(44, -86, 14, 11, '#fff', 0, 0.95) + E(-8, -78, 9, 7, '#fff', 0, 0.95))
const flor = (x, y, s, c) => pon(x, y, 0, s, [0, 72, 144, 216, 288].map((a) => `<ellipse cx="0" cy="-17" rx="13" ry="15" fill="${c}" stroke="${T}" stroke-width="5" transform="rotate(${a})"/>`).join('') + [0, 72, 144, 216, 288].map((a) => `<ellipse cx="0" cy="-15" rx="10" ry="12" fill="${c}" transform="rotate(${a})"/>`).join('') + `<circle r="9" fill="${LATON}"/>`)

/** Madre Liquen: una babosa enorme con un jardín a cuestas. */
function liquen(k) {
  const t = TONOS.liquen, musgo = '#93cc6b'
  const antena = (x, y, g) => pon(x, y, g, 1, tubo('M0 20 C-6 -30 4 -60 0 -92', t.base, 26) + O(0, -108, 30, '#ffd1c4', 10) + E(-9, -118, 9, 7, '#fff', -20, 0.9))
  return jefe(`${mueve('copete', 640, 230, antena(604, 214, -12) + antena(752, 262, 26))}
    ${seta(292, 372, -58, 0.62, '#f7c15e')}${seta(372, 296, -36, 0.98, ROJO)}${seta(502, 226, -12, 0.74, '#f59aa4')}
    ${bola('liquen', BABOSA, t, [664, 640, 116, 84], E(190, 634, 18, 12, t.marca, 0, 0.5) + E(250, 596, 12, 9, t.marca, 0, 0.5) + E(300, 650, 22, 13, t.marca, 0, 0.5) + E(410, 620, 13, 9, t.marca, 0, 0.5) + E(470, 662, 18, 11, t.marca, 0, 0.5))}${brillo()}
    ${P('M262 420 C240 372 276 334 312 336 C314 286 366 262 398 278 C418 232 482 222 508 250 C550 236 584 266 570 300 C578 338 538 352 514 334 C506 372 456 380 436 354 C424 396 374 404 356 376 C346 424 296 446 262 420Z', musgo, 10)}${L('M302 380 q14 -18 30 0 M384 322 q14 -18 30 0 M460 292 q14 -18 30 0 M424 336 q10 -14 22 0', '#5d9a44', 9)}
    ${flor(346, 344, 1, '#fff')}${flor(452, 322, 0.86, '#ffc3d2')}${flor(528, 284, 0.98, '#fff')}${flor(296, 566, 0.7, '#ffc3d2')}
    ${rubor(t)}${E(602, 386, 13, 10, '#fff', -24, 0.6)}${E(728, 384, 12, 10, '#fff', 24, 0.6)}${ojos(k)}${k ? '' : L('M560 424 l-16 -10 M556 442 l-17 -3 M770 422 l15 -10 M774 440 l16 -3', T, 8)}${boca(k, 667, 468, 0)}`, 420)
}

/** La Veleta: un gallo de tejado, redondo y presumido, sobre su propia flecha. */
function veleta(k) {
  const t = TONOS.veleta, azul = ['#8fd3e4', '#64b1d6', '#bfeaec']
  const pluma = (g, s, c) => pon(330, 470, g, s, P('M-34 0 C-84 -100 -74 -236 14 -318 C88 -226 90 -96 36 0Z', c, 10 / s) + L('M2 -20 C-4 -110 -2 -190 12 -254 M-2 -90 L-34 -122 M0 -150 L-28 -184 M0 -112 L40 -146', '#fff', 9, 0.65))
  const garra = (x) => tubo(`M${x} 660 L${x} 706`, LATON, 16)
  const flecha = tubo('M150 622 L880 622', LATON, 18) + P('M868 570 L968 622 L868 674Z', ROJO, 10) + P('M196 622 L104 570 L128 622 L104 674Z', ROJO, 10)
  return jefe(pon(76, -28, 0, 0.88, `${mueve('cola', 330, 480, pluma(-104, 0.98, azul[2]) + pluma(-26, 1.04, azul[2]) + pluma(-80, 1.16, azul[0]) + pluma(-52, 1.24, azul[1]))}
    ${garra(470)}${garra(640)}
    ${mueve('copete', 620, 230, P('M508 262 C466 210 494 148 548 156 C552 92 636 78 658 130 C704 92 776 124 762 184 C812 190 818 250 776 282Z', ROJO, 10) + L('M536 196 C540 184 550 180 560 182 M626 132 C634 128 642 130 648 138', '#fff', 11, 0.7))}
    ${bola('veleta', CUERPO, t, [660, 640, 120, 86])}${brillo()}
    ${L('M360 330 q18 22 36 0 q18 22 36 0 M326 372 q18 22 36 0 q18 22 36 0 M450 270 q16 20 32 0 q16 20 32 0', t.marca, 8, 0.7)}
    <g class="ala cerca" style="transform-origin:470px 500px">${P('M476 486 C420 436 316 440 276 500 C260 530 282 552 304 548 C300 580 330 598 356 586 C366 612 406 614 420 590 C462 590 500 540 476 486Z', azul[0], 10)}${L('M312 516 C350 500 390 498 430 508 M340 554 C370 544 396 542 424 546', '#fff', 10, 0.75)}</g>
    ${rubor(t, 534, 800, 478)}
    ${P('M636 508 C620 556 632 592 656 590 C672 588 676 574 672 562 C684 576 704 570 708 550 C710 530 700 514 694 504Z', ROJO, 10)}
    ${P('M606 466 C616 414 718 414 732 466 C722 500 692 522 670 522 C646 522 614 500 606 466Z', LATON, 10)}${L('M610 470 Q668 496 728 470', T, 8)}${L('M636 446 Q650 434 670 434', '#fff', 10, 0.75)}
    ${ojos(k, 566, 768, 430)}${k ? '' : L('M528 382 Q558 364 594 386 M742 384 Q776 362 804 380', T, 12)}`), 250, tubo('M516 626 L516 670', '#c3cfdb', 26) + P('M396 716 C398 670 430 658 470 658 L562 658 C602 658 634 670 636 716Z', '#c98f62', 10)).replace('<g class="torso"', `<g class="suelo">${campo(flecha)}</g>` + '<g class="torso"')
}

/** La Marea Quieta: un pulpo dormilón que hace su propio oleaje. */
function marea(k) {
  const t = TONOS.marea
  const ventosas = (xs) => xs.map(([x, y, r]) => E(x, y, r, r * 0.86, '#ffc9d6')).join('')
  const tent = (n, x, y, d, xs, c = t.base) => `<g class="pata p${n}" style="transform-origin:${x}px ${y}px">${tubo(d, c, 58)}${ventosas(xs)}</g>`
  const parpado = (x) => F(`M${x - 34} 434 C${x - 32} 396 ${x + 32} 396 ${x + 34} 434Z`, t.hondo) + L(`M${x - 34} 434 Q${x} 426 ${x + 34} 434`, T, 11)
  return jefe(`${mueve('cola', 300, 560, tubo('M330 580 C210 610 120 548 128 462 C134 398 222 402 212 460', t.base, 52) + ventosas([[168, 560, 10], [142, 520, 9], [131, 478, 8]]))}
    ${mueve('garra', 800, 560, tubo('M780 580 C890 606 960 540 948 456 C940 398 858 406 868 460', t.base, 52) + ventosas([[916, 556, 10], [940, 514, 9], [947, 472, 8]]))}
    ${bola('marea', CUERPO, t, [660, 640, 116, 80], E(352, 330, 26, 20, t.panza, -40, 0.75) + E(312, 392, 15, 13, t.panza, 0, 0.75) + E(398, 284, 12, 10, t.panza, 0, 0.75) + E(320, 500, 18, 22, t.panza, 0, 0.6))}${brillo()}
    ${mueve('copete', 570, 230, P('M424 264 C376 218 404 160 456 170 C462 104 548 90 572 138 C604 88 690 106 692 166 C748 154 780 212 740 262 C640 214 526 214 424 264Z', '#fbfeff', 10) + L('M462 208 q18 -22 36 0 M644 196 q18 -22 36 0 M548 158 q16 -18 32 0', '#a9d5ee', 10) + O(580, 206, 22, LATON, 9) + E(574, 199, 7, 6, '#fff', 0, 0.9))}
    ${rubor(t, 536, 794, 484)}${ojos(k, 584, 746, 442)}${k ? '' : parpado(584) + parpado(746)}${boca(k, 667, 478, 0)}
    ${L('M452 556 Q654 634 830 548', T, 26)}${L('M452 556 Q654 634 830 548', '#f0d59a', 9)}
    <g transform="translate(0 -22)">${tent(1, 380, 620, 'M390 632 C376 706 300 726 248 690', [[340, 706, 10], [302, 712, 9], [266, 702, 8]])}${tent(2, 810, 600, 'M800 606 C822 684 890 706 940 672', [[844, 676, 10], [880, 690, 9], [918, 684, 8]])}
    ${tent(3, 520, 640, 'M524 640 C522 690 496 722 440 722', [[508, 702, 10], [476, 720, 9]])}${tent(1, 730, 640, 'M722 646 C724 690 746 716 796 716', [[738, 698, 10], [768, 715, 9]])}</g>
    ${pon(640, 592, 4, 1, O(0, 0, 27, LATON, 9) + E(0, 0, 10, 10, T) + P('M-10 26 h20 v66 h26 v-20 h-14 v-14 h14 v-12 h-26 v-20Z', LATON, 8))}`, 390)
    + campo(`<g class="suelo" transform="translate(0 -14)">` + P('M66 760 C60 700 130 690 158 724 C186 688 250 692 266 728 C304 694 364 700 384 734 C426 702 488 706 508 738 C552 706 610 706 634 738 C676 702 734 700 758 732 C796 696 854 694 874 726 C910 690 976 702 968 760Z', '#d8f3fc', 10) + L('M150 744 q14 -14 28 0 M392 748 q14 -14 28 0 M640 750 q14 -14 28 0 M872 744 q14 -14 28 0', '#8fcfe8', 8) + '</g>')
}

/** La Reina de los Nudos: una araña costurera con ovillo por barriga. */
function reina(k) {
  const t = TONOS.reina, lana = '#f7afc8'
  const zanca = (n, x, y, d) => `<g class="pata p${n}" style="transform-origin:${x}px ${y}px">${tubo(d, t.hondo, 28)}</g>`
  const alfiler = (x, y, dx, dy, c) => L(`M${x} ${y} L${x + dx} ${y + dy}`, T, 11) + O(x + dx, y + dy, 19, c, 9) + E(x + dx - 6, y + dy - 7, 5, 5, '#fff', 0, 0.9)
  const ovillo = bola('ovillo', 'M96 392 C96 256 202 160 330 160 C458 160 562 258 562 392 C562 526 458 624 330 624 C200 624 96 528 96 392Z', { base: lana, hondo: '#e283a6' }, null,
    L('M70 330 Q320 170 590 300 M70 392 Q320 232 590 362 M80 456 Q330 296 590 424 M110 518 Q340 360 590 486 M170 572 Q360 430 590 548', '#ffd9e4', 19) + L('M210 150 Q110 390 260 640 M284 140 Q196 390 346 640', '#d9739a', 14, 0.85)) + L('M136 320 C150 268 184 230 222 210', '#fff', 14, 0.6)
  return jefe(`${mueve('cola', 340, 600, L('M116 470 C40 500 44 610 96 640 C140 664 150 700 110 712', T, 24) + L('M116 470 C40 500 44 610 96 640 C140 664 150 700 110 712', lana, 9) + tubo('M452 128 L236 560', '#e6edf2', 14) + ovillo + tubo('M214 128 L268 214', '#e6edf2', 14) + O(208, 118, 25, LATON, 9))}
    ${zanca(1, 440, 560, 'M452 560 C350 500 262 560 252 700')}${zanca(2, 830, 480, 'M830 480 C900 400 968 440 962 560')}
    ${zanca(2, 840, 560, 'M836 556 C920 530 956 600 946 700')}
    ${mueve('copete', 640, 320, alfiler(560, 296, -34, -84, ROJO) + alfiler(640, 280, 0, -112, LATON) + alfiler(722, 296, 34, -84, '#86cdf2'))}
    ${bola('reina', MEDIANO, t, [644, 664, 108, 66])}${brillo(8, 88)}
    ${P('M516 344 L504 236 L578 288 L638 218 L700 288 L776 236 L762 344 Q638 296 516 344Z', LATON, 10)}${F('M516 340 Q638 292 762 340 L764 318 Q638 270 514 318Z', '#d98f35', 0.4)}${E(638, 286, 15, 17, ROJO)}${E(566, 304, 9, 10, '#fff')}${E(712, 304, 9, 10, '#fff')}
    ${rubor(t, 506, 786, 526)}${ojos(k, 566, 722, 476)}${k ? '' : pon(486, 440, 0, 0.5, ojoAbierto(0, 0)) + pon(798, 440, 0, 0.5, ojoAbierto(0, 0)) + L('M540 450 l-14 -14 M554 440 l-8 -18 M748 450 l14 -14 M734 440 l8 -18', T, 8)}
    ${P('M618 520 L640 520 L630 546Z M650 520 L672 520 L660 546Z', '#fff', 7)}${boca(k, 645, 510, 0)}
    ${P('M640 626 C586 574 540 604 552 652 C572 684 616 668 640 638 C664 668 710 684 728 650 C738 602 694 574 640 626Z', ROJO, 10)}${O(640, 632, 18, '#ff9586', 9)}
    ${zanca(3, 480, 620, 'M480 606 C420 612 384 650 386 712')}${zanca(1, 560, 650, 'M548 650 C510 662 498 686 504 722')}${zanca(2, 720, 650, 'M734 650 C770 662 780 686 776 722')}${zanca(3, 800, 620, 'M800 606 C850 612 876 650 876 712')}`, 400)
}

export const JEFES = { vasija, remache, liquen, veleta, marea, reina }
export const TINTAS_JEFE = Object.fromEntries(Object.entries(TONOS).map(([id, t]) => [id, t.tinta]))
