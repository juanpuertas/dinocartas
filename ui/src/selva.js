// Escena de la portada: valle prehistórico con el círculo de piedra. Lienzo de 1344 × 756.
const L = '#4a3527' // contorno
let s = 7
const az = (a, b) => { s = (s * 16807) % 2147483647; return a + (b - a) * (s / 2147483647) }
const n = (x) => Math.round(x * 10) / 10
const t = (d, f, c = L, w = 2.6, x = '') => `<path d="${d}" fill="${f}" stroke="${c}" stroke-width="${w}" stroke-linejoin="round" stroke-linecap="round" ${x}/>`
const li = (d, c, w = 2, x = '') => t(d, 'none', c, w, x)
const re = (d, f, x = '') => `<path d="${d}" fill="${f}" ${x}/>`

/** Hoja de palmera: nervio curvo con dientes a los dos lados. */
export function hoja(x, y, ang, largo, cae, f, c = '#2f6238') {
  const ex = x + Math.cos(ang) * largo, ey = y + Math.sin(ang) * largo + cae
  const cx = x + Math.cos(ang) * largo * .6, cy = y + Math.sin(ang) * largo * .8 - largo * .22
  const P = (k) => [(1 - k) ** 2 * x + 2 * k * (1 - k) * cx + k * k * ex, (1 - k) ** 2 * y + 2 * k * (1 - k) * cy + k * k * ey]
  const N = 9
  const lado = (sg) => {
    const r = []
    for (let i = 1; i < N; i++) {
      const k = i / N, [px, py] = P(k), [qx, qy] = P(k + .02), g = Math.hypot(qx - px, qy - py) || 1
      const tx = (qx - px) / g, ty = (qy - py) / g, a = largo * .2 * Math.sin(Math.PI * (.22 + k * .72))
      r.push([px - sg * ty * a * .35, py + sg * tx * a * .35], [px - sg * ty * a + tx * a * .85, py + sg * tx * a + ty * a * .85])
    }
    return r
  }
  const v = [[x, y], ...lado(-1), P(1), ...lado(1).reverse()]
  return t('M' + v.map(([a, b]) => `${n(a)} ${n(b)}`).join('L') + 'Z', f, c, largo > 60 ? 2.2 : 1.4) + li(`M${n(x)} ${n(y)}Q${n(cx)} ${n(cy)} ${n(ex)} ${n(ey)}`, '#b9dd7c', largo > 60 ? 2 : 1.1)
}
function palmera(x, y, alto, e, inclina = 0) {
  const w = 13 * e, tx = x + inclina, ty = y - alto
  let r = t(`M${x - w * 1.5} ${y}Q${x - w * .6 + inclina * .2} ${y - alto * .5} ${tx - w * .7} ${ty}L${tx + w * .7} ${ty}Q${x + w * 1.1 + inclina * .3} ${y - alto * .5} ${x + w * 1.6} ${y}Z`, 'url(#sv-tronco)', L, 2.4)
  for (let i = 1; i < alto / (13 * e); i++) { const k = i * 13 * e / alto, mx = x + inclina * k ** 1.5, a = w * (1.45 - k * .75); r += li(`M${n(mx - a)} ${n(y - alto * k)}Q${n(mx)} ${n(y - alto * k + 8 * e)} ${n(mx + a)} ${n(y - alto * k - 2 * e)}`, '#6e4426', 1.9) }
  const g = Math.PI / 180
  for (const [a, c] of [[-165, 40], [-140, 6], [-112, 0], [-88, 0], [-62, 0], [-35, 8], [-12, 42]]) r += hoja(tx, ty, a * g, 104 * e, c * e, '#4c9250')
  for (const [a, c] of [[178, 70], [-152, 34], [-125, 16], [-52, 16], [-26, 36], [4, 72], [150, 62], [30, 60]]) r += hoja(tx, ty, a * g, 92 * e, c * e, 'url(#sv-palma)')
  return r + [[-8, 6], [8, 8], [0, 13]].map(([a, b]) => `<circle cx="${tx + a * e}" cy="${ty + b * e}" r="${7.5 * e}" fill="#8a5a34" stroke="${L}" stroke-width="2"/>`).join('')
}
/** Arbusto de lóbulos. */
export function mata(x, y, w, h, f, c = '#3f7a45') {
  const k = 7, p = []
  for (let i = 0; i <= k; i++) { const a = Math.PI * (1 - i / k); p.push([x + Math.cos(a) * w, y - Math.sin(a) * h]) }
  let d = `M${n(p[0][0])} ${n(p[0][1])}`
  for (let i = 1; i <= k; i++) { const r = Math.hypot(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]) * .56; d += `A${n(r)} ${n(r)} 0 0 1 ${n(p[i][0])} ${n(p[i][1])}` }
  let luz = ''
  for (let i = 0; i < 5; i++) { const a = az(-.7, .7) * w, b = az(.35, .8) * h; luz += `M${n(x + a)} ${n(y - b)}q5-7 11 0` }
  return t(d + 'Z', f, c, 2) + li(luz, '#ffffff', 2, 'opacity=".28"')
}
export const hierba = (x, y, e = 1, f = '#6fb04e') => t(`M${x - 11 * e} ${y}Q${x - 14 * e} ${y - 13 * e} ${x - 17 * e} ${y - 17 * e}Q${x - 6 * e} ${y - 14 * e} ${x - 4 * e} ${y - 5 * e}Q${x - 4 * e} ${y - 20 * e} ${x + 1 * e} ${y - 27 * e}Q${x + 5 * e} ${y - 16 * e} ${x + 4 * e} ${y - 5 * e}Q${x + 8 * e} ${y - 15 * e} ${x + 17 * e} ${y - 17 * e}Q${x + 12 * e} ${y - 9 * e} ${x + 11 * e} ${y}Z`, f, '#40753a', 1.6)
/** Roca con cara iluminada. */
const roca = (x, y, w, h) => t(`M${x} ${y}L${x + w * .06} ${y - h * .55}L${x + w * .3} ${y - h * .96}L${x + w * .62} ${y - h}L${x + w * .9} ${y - h * .6}L${x + w} ${y}Q${x + w * .5} ${y + h * .13} ${x} ${y}Z`, 'url(#sv-piedra)') + re(`M${x + w * .1} ${y - h * .52}L${x + w * .32} ${y - h * .9}L${x + w * .6} ${y - h * .94}L${x + w * .46} ${y - h * .55}Z`, '#d8cdb8', 'opacity=".75"') + re(`M${x + w * .62} ${y - h * .97}L${x + w * .9} ${y - h * .58}L${x + w * .97} ${y - 2}L${x + w * .66} ${y}L${x + w * .48} ${y - h * .55}Z`, '#6d6156', 'opacity=".42"')
/** Piedra tallada: contorno, cara en sombra, cara con luz y grietas. */
const losa = (forma, sombra, luz, grietas) => t(forma, 'url(#sv-piedra)', L, 3) + re(sombra, '#6b5d52', 'opacity=".45"') + re(luz, '#e2d6bf', 'opacity=".65"') + li(grietas, '#6f6155', 2.2)
const glifo = (x, y, e) => `<g transform="translate(${x} ${y}) scale(${e})">${li('M0-17L14 0L0 17L-14 0ZM0-7L6 0L0 7L-6 0Z', '#6d5f53', 3.4)}${li('M1.5-15L15 1', '#e7dcc6', 1.4)}</g>`
const nube = (x, y, e, f, o = 1) => `<path transform="translate(${x} ${y}) scale(${e})" opacity="${o}" fill="${f}" d="M0 0Q-34-2-30-20Q-26-36-6-32Q-4-62 30-62Q54-62 62-44Q84-60 106-42Q122-28 112-14Q140-16 146 0Z"/>`
const salto = (x, y, w, h) => t(`M${x} ${y}Q${x + w / 2} ${y - 9} ${x + w} ${y}L${x + w * 1.16} ${y + h}H${x - w * .16}Z`, 'url(#sv-agua)', '#7fb9c4', 2) + li([.2, .42, .62, .82].map((k, i) => `M${n(x + w * k)} ${y + 8 + i * 5}L${n(x + w * (k * 1.25 - .12))} ${y + h - 14 - i * 9}`).join(''), '#ffffff', 3.4, 'opacity=".85"') + [-.25, .08, .4, .75, 1.08].map((k) => `<ellipse cx="${n(x + w * k)}" cy="${y + h}" rx="${n(w * .27)}" ry="${n(w * .16)}" fill="#fff" opacity=".9"/>`).join('')

function risco(p, vetas, verdes) {
  return t(p, 'url(#sv-risco)', '#8a6350', 2.6) + vetas.map(([d, f]) => re(d, f, 'opacity=".5"')).join('') + verdes.map(([x, y, w, h]) => mata(x, y, w, h, '#7fb765', '#4f8548')).join('')
}
function circulo() {
  const X = 667, Y = 500, A = 366, B = 96
  const pt = (g, k, dy = 0) => { const a = g * Math.PI / 180; return `${n(X + Math.cos(a) * A * k)} ${n(Y + Math.sin(a) * B * k + dy)}` }
  let r = `<ellipse cx="${X}" cy="${Y + 52}" rx="${A + 26}" ry="${B + 12}" fill="#3f6b34" opacity=".35"/>`
  const cortes = [-14, 4, 21, 37, 53, 71, 109, 126, 143, 159, 176, 194]
  const orden = cortes.slice(0, -1).map((a, i) => [a, cortes[i + 1]]).sort((p, q) => Math.sin((p[0] + p[1]) * Math.PI / 360) - Math.sin((q[0] + q[1]) * Math.PI / 360))
  for (const [a, b] of orden) {
    const m = (a + b) / 2, h = 26 + 36 * Math.max(0, Math.sin(m * Math.PI / 180)) + az(-4, 5), u = az(-5, 4), a1 = a + .7, b1 = b - .7
    r += t(`M${pt(a1, 1, u)}Q${pt(m, 1.03, u + 3)} ${pt(b1, 1, u)}L${pt(b1, .985, h - 5)}Q${pt(m, 1.03, h + 5)} ${pt(a1, .985, h - 3)}Z`, 'url(#sv-canto)', L, 2.8)
    r += t(`M${pt(a1, 1, u)}Q${pt(m, 1.03, u + 3)} ${pt(b1, 1, u)}L${pt(b1, .85, u - 3)}Q${pt(m, .87, u - 3)} ${pt(a1, .85, u - 3)}Z`, '#cfc3ae', L, 2.4)
    r += li(`M${pt(a + 3, 1, u + h * .45)}l9 5l-3 9M${pt(b - 5, 1, u + h * .6)}l-8 6`, '#6d5f53', 1.8)
  }
  r += `<ellipse cx="${X}" cy="${Y - 4}" rx="${A * .885}" ry="${B * .86}" fill="url(#sv-cesped)" stroke="#5a8f45" stroke-width="2.4"/>`
  r += `<ellipse cx="${X}" cy="${Y + 2}" rx="236" ry="50" fill="#e8cd93"/><ellipse cx="${X - 30}" cy="${Y - 6}" rx="150" ry="28" fill="#f3dfae" opacity=".8"/>`
  for (let g = 12; g < 170; g += 11) { const [x, y] = pt(g + az(-3, 3), .86, 1).split(' ').map(Number); r += hierba(x, y + 5, az(.55, .95), g % 2 ? '#8cc45c' : '#7ab552') }
  return r
}

export const SELVA = `<svg viewBox="0 0 1344 756" preserveAspectRatio="xMidYMid slice" aria-hidden="true"><defs>
<linearGradient id="sv-cielo" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8fd3d2"/><stop offset=".55" stop-color="#cdeadb"/><stop offset="1" stop-color="#fdf0d2"/></linearGradient>
<linearGradient id="sv-nube" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff6ea"/><stop offset="1" stop-color="#f7cfc2"/></linearGradient>
<linearGradient id="sv-risco" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#e3b493"/><stop offset="1" stop-color="#c39a86"/></linearGradient>
<linearGradient id="sv-agua" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8fd6e6"/><stop offset="1" stop-color="#d9f4f5"/></linearGradient>
<linearGradient id="sv-prado" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#c3dc86"/><stop offset=".45" stop-color="#92c361"/><stop offset="1" stop-color="#5d9a4a"/></linearGradient>
<linearGradient id="sv-cesped" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#b8d97a"/><stop offset="1" stop-color="#86bf57"/></linearGradient>
<linearGradient id="sv-piedra" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#c9bca6"/><stop offset="1" stop-color="#93866f"/></linearGradient>
<linearGradient id="sv-canto" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ab9e8c"/><stop offset="1" stop-color="#7a6d60"/></linearGradient>
<linearGradient id="sv-tronco" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#b98050"/><stop offset="1" stop-color="#7f5131"/></linearGradient>
<linearGradient id="sv-palma" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8cc75c"/><stop offset="1" stop-color="#4b9450"/></linearGradient>
</defs>
<rect width="1344" height="756" fill="url(#sv-cielo)"/>
${nube(395, 78, 1.35, 'url(#sv-nube)')}${nube(1130, 210, 2, 'url(#sv-nube)')}${nube(-40, 150, 1.6, 'url(#sv-nube)', .9)}${nube(700, 60, .6, '#fff6ea', .7)}
${re('M400 100Q500 84 594 99Q500 110 400 100ZM845 214Q960 196 1040 210Q940 226 845 214ZM600 268Q650 258 716 268Q650 276 600 268Z', '#fbdccd', 'opacity=".85"')}
${re('M480 385L560 325L612 350L690 312L770 298L850 340L930 316L1010 385Z', '#9cc9c4', 'opacity=".85"')}${re('M500 390L590 350L660 368L760 330L850 372L980 390Z', '#86bba9', 'opacity=".8"')}
${risco('M96 420L104 176L150 128L222 132L262 176L300 168L330 214L392 210L432 256L448 330L484 356L492 420Z', [['M150 130L176 260L160 418H112L116 180Z', '#f4d3b4'], ['M222 134L236 280L214 418H258L268 178Z', '#9c7263'], ['M300 172L306 300L290 418H326L334 216Z', '#9c7263'], ['M400 216L412 330L402 418H440L440 300Z', '#a87c6a']], [[130, 180, 48, 24], [196, 140, 44, 20], [292, 178, 34, 18], [420, 262, 36, 17], [470, 362, 26, 14]])}
${salto(338, 214, 46, 190)}
${risco('M872 420L884 338L920 296L966 300L1000 262L1050 232L1120 176L1190 158L1260 196L1344 172V420Z', [['M920 300L930 418H886L892 340Z', '#f4d3b4'], ['M1050 236L1060 418H1010L1004 266Z', '#a87c6a'], ['M1190 162L1200 418H1140L1124 180Z', '#f1cba9'], ['M1262 200L1270 418H1230L1236 186Z', '#9c7263']], [[906, 304, 32, 15], [1030, 250, 40, 19], [1150, 176, 50, 22], [1290, 194, 56, 24]])}
${salto(948, 300, 36, 104)}
${palmera(494, 372, 62, .42, 6)}${palmera(520, 384, 44, .3, -5)}${palmera(796, 380, 40, .3, 5)}
${mata(150, 428, 150, 44, '#79b562')}${mata(420, 420, 96, 26, '#8cc06c')}${mata(560, 408, 90, 16, '#a3cc7c', '#79a85f')}${mata(760, 408, 110, 18, '#a3cc7c', '#79a85f')}${mata(930, 420, 90, 24, '#8cc06c')}${mata(1230, 428, 150, 52, '#6aab5a')}
<path d="M0 418Q330 384 670 396T1344 412V756H0Z" fill="url(#sv-prado)"/>
${re('M60 470Q200 440 330 462Q250 500 340 540Q180 560 90 528Q10 500 60 470ZM980 452Q1090 430 1190 450Q1110 480 1160 512Q1060 520 1000 496ZM380 640Q520 612 640 634Q540 668 400 662ZM770 650Q900 628 1010 652Q900 690 780 676Z', '#e3cf92', 'opacity=".75"')}
${losa('M824 296L822 270L926 256L938 282L934 296ZM842 296L838 402L876 404L878 296ZM892 294L896 404L932 402L924 292Z', 'M866 298L878 298L876 402L862 402ZM914 294L924 294L931 401L918 402ZM824 288L936 282L934 296L825 296Z', 'M828 272L922 260L926 268L830 282Z', 'M860 268l4 12M905 262l-3 12M850 330l9 8M903 350l10 7')}
${losa('M232 436L240 250L262 196L292 184L312 214L322 330L330 438Q280 452 232 436Z', 'M292 186L312 214L322 330L329 438L300 442L296 260Z', 'M244 252L264 202L286 192L276 250L262 300L243 330Z', 'M250 300l16 10l-5 16M300 360l14-9M248 392l20 8M270 230v30h16v-14')}
${glifo(276, 330, .9)}
${losa('M964 208L972 170L1100 148L1122 168L1116 214L1030 226ZM1030 226L1018 444Q1066 458 1128 442L1116 214Z', 'M1086 218L1116 214L1128 442L1092 450ZM966 204L1118 194L1116 214L1030 226Z', 'M976 174L1096 153L1104 164L980 192Z', 'M1010 166l8 20M1070 156l-6 18l10 8M1036 372l22 8l-6 20M1100 300l14 9M1034 250l14 5')}
${glifo(1062, 292, 1.35)}
${losa('M1124 446L1132 356L1160 318L1184 330L1192 392L1200 446Q1160 456 1124 446Z', 'M1172 324L1184 330L1192 392L1199 446L1176 450Z', 'M1138 358L1160 326L1168 330L1152 380L1136 396Z', 'M1146 400l14 8M1164 350l8 12')}
${palmera(182, 448, 140, .82, 12)}${palmera(42, 470, 270, 1.15, 16)}${palmera(1262, 456, 208, 1.12, -14)}
${roca(168, 462, 96, 66)}${roca(238, 466, 50, 34)}${roca(1180, 462, 60, 42)}${roca(1250, 470, 110, 74)}${roca(-20, 480, 92, 66)}
${mata(60, 500, 88, 30, '#5f9f50')}${mata(1318, 506, 70, 34, '#5f9f50')}
${[[1040, 434], [1078, 440], [1196, 470]].map(([x, y]) => hoja(x, y, -2.3, 34, 0, '#e08a86', '#a8514f') + hoja(x, y, -1.6, 36, 0, '#ee9f97', '#a8514f') + hoja(x, y, -.8, 34, 0, '#e08a86', '#a8514f')).join('')}
${[[300, 480], [226, 498], [470, 418], [880, 420], [1010, 470], [130, 566], [240, 612], [1090, 540], [1180, 560], [520, 668], [720, 676], [900, 640], [60, 640]].map(([x, y]) => hierba(x, y, az(.7, 1.15))).join('')}
${circulo()}
${hierba(312, 520, 1.5, '#7ab552')}${hierba(1024, 512, 1.4, '#7ab552')}${roca(240, 612, 74, 30)}${roca(836, 634, 52, 20)}${roca(318, 624, 26, 12)}
${[[-10, 700, -.9, 170, 0], [-14, 716, -.45, 190, 20], [-20, 730, -1.25, 150, 0], [-14, 748, -.12, 176, 30]].map((h) => hoja(...h, '#3f8a4c', '#255a35')).join('')}
${[[1356, 640, -2.2, 160, 0], [1360, 670, -2.75, 180, 24], [1354, 620, -1.8, 140, 0]].map((h) => hoja(...h, '#3f8a4c', '#255a35')).join('')}
</svg>`
