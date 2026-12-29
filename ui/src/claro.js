// Escenario de selva: un claro de tierra entre árboles gigantes, con una cascada al fondo. Lienzo de 1240 × 775.
// El suelo empieza en y = 250 para que en las pantallas bajas los dinosaurios también lo pisen.
import { hierba, hoja, mata } from './selva.js'

const L = '#1d2a1a' // contorno
const t = (d, f, w = 3, x = '') => `<path d="${d}" fill="${f}" stroke="${L}" stroke-width="${w}" stroke-linejoin="round" stroke-linecap="round" ${x}/>`
const re = (d, f, x = '') => `<path d="${d}" fill="${f}" ${x}/>`
const li = (d, c, w = 3, x = '') => `<path d="${d}" fill="none" stroke="${c}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round" ${x}/>`
const espejo = (s) => `<g transform="translate(1240 0) scale(-1 1)">${s}</g>`

/** Helecho: abanico de hojas desde un punto. */
const helecho = (x, y, e, f = 'url(#cl-hoja)', c = '#1f4a2a') => [[-2.95, 1, 26], [-.2, 1, 26], [-2.55, 1.08, 10], [-.6, 1.08, 10], [-2.1, 1.12, 0], [-1.05, 1.12, 0], [-1.57, 1.05, 0]].map(([a, k, cae]) => hoja(x, y, a, 92 * e * k, cae * e, f, c)).join('')
/** Liana con hojitas. */
const liana = (x0, y0, x1, y1, cae) => {
  const mx = (x0 + x1) / 2, my = Math.max(y0, y1) + cae
  let r = li(`M${x0} ${y0}Q${mx} ${my} ${x1} ${y1}`, L, 7) + li(`M${x0} ${y0}Q${mx} ${my} ${x1} ${y1}`, '#55743a', 3.4)
  for (let k = .12; k < .95; k += .13) {
    const x = (1 - k) ** 2 * x0 + 2 * k * (1 - k) * mx + k * k * x1, y = (1 - k) ** 2 * y0 + 2 * k * (1 - k) * my + k * k * y1
    r += re(`M${x} ${y}q-9 7 -3 19q9 -7 3 -19Z`, '#6d9a45', `stroke="${L}" stroke-width="1.6"`)
  }
  return r
}
/** Musgo que cuelga de una rama. */
const musgo = (x, y, w, h) => { const c = [.7, 1, .5, .85, .4, .65], a = w / c.length; return re(`M${x} ${y}Q${x + w / 2} ${y - 13} ${x + w} ${y}` + [...c].reverse().map((k, n) => { const d = x + w - n * a; return `Q${d + 1} ${y + h * k} ${d - a / 2} ${y + h * k}Q${d - a - 1} ${y + h * k} ${d - a} ${y + h * .16}` }).join('') + 'Z', 'url(#cl-musgo)', `stroke="${L}" stroke-width="2.4" stroke-linejoin="round"`) }

const arbolLejos = (x, w, alto, f) => re(`M${x - w} ${alto}Q${x - w * .5} 150 ${x - w * .6} 0H${x + w * .6}Q${x + w * .45} 150 ${x + w * 1.1} ${alto}Z`, f)
/** Árbol gigante de un lateral: tronco con raíces, corteza y musgo. El otro lado es su reflejo. */
const gigante = () =>
  t('M30 0Q62 120 38 214Q22 286 -20 334H262Q218 316 196 276Q170 226 174 150Q178 92 236 46Q292 12 366 0Z', 'url(#cl-tronco)', 4) +
  re('M112 0Q132 130 112 236Q108 296 134 330H254Q214 312 192 274Q166 226 170 150Q172 92 230 44Q280 14 340 0Z', '#0d1a10', 'opacity=".34"') +
  li('M66 20Q92 130 70 220M98 60Q112 150 96 260M136 30Q146 110 136 190Q134 250 160 300M52 270Q42 300 20 322M196 60Q240 24 290 10', '#7c7a4c', 3.4, 'opacity=".75"') +
  t('M84 150Q104 136 118 154Q124 182 104 190Q82 184 84 150Z', '#1c2216', 3) +
  re('M30 0Q50 70 48 130Q70 112 74 70Q92 88 104 60Q124 74 132 34Q160 40 178 14Q210 28 236 0Z', 'url(#cl-musgo)', `stroke="${L}" stroke-width="2.6" stroke-linejoin="round"`) +
  re('M36 220Q62 236 60 270Q36 262 24 300Q8 306 -10 322L-10 300Q20 268 36 220ZM190 268Q206 300 240 318Q210 316 196 304Q184 292 190 268Z', 'url(#cl-musgo)', `stroke="${L}" stroke-width="2.2" stroke-linejoin="round"`) +
  musgo(216, 48, 62, 62) + musgo(292, 14, 54, 46)
const piedra = (x, y, w, h) => t(`M${x} ${y}L${x + w * .08} ${y - h * .6}L${x + w * .34} ${y - h}L${x + w * .7} ${y - h * .92}L${x + w * .96} ${y - h * .5}L${x + w} ${y}Q${x + w / 2} ${y + h * .16} ${x} ${y}Z`, 'url(#cl-piedra)', 2.8) +
  re(`M${x + w * .08} ${y - h * .6}L${x + w * .34} ${y - h}L${x + w * .7} ${y - h * .92}L${x + w * .96} ${y - h * .5}Q${x + w * .8} ${y - h * .5} ${x + w * .7} ${y - h * .62}Q${x + w * .56} ${y - h * .4} ${x + w * .42} ${y - h * .62}Q${x + w * .24} ${y - h * .36} ${x + w * .08} ${y - h * .6}Z`, 'url(#cl-musgo)')

export const CLARO = `<defs>
<radialGradient id="cl-luz" gradientUnits="userSpaceOnUse" cx="640" cy="150" r="640"><stop stop-color="#f4f7c4"/><stop offset=".22" stop-color="#bcd98c"/><stop offset=".5" stop-color="#5d9159"/><stop offset="1" stop-color="#1c4030"/></radialGradient>
<linearGradient id="cl-tronco" x2="1" y2="0"><stop stop-color="#5d5a35"/><stop offset="1" stop-color="#3a3f27"/></linearGradient>
<linearGradient id="cl-musgo" x2="0" y2="1"><stop stop-color="#9cc04c"/><stop offset="1" stop-color="#4d7a33"/></linearGradient>
<linearGradient id="cl-hoja" x2="0" y2="1"><stop stop-color="#7fb84a"/><stop offset="1" stop-color="#33703a"/></linearGradient>
<linearGradient id="cl-prado" x2="0" y2="1"><stop stop-color="#8fb65a"/><stop offset=".3" stop-color="#5d8a42"/><stop offset="1" stop-color="#28502f"/></linearGradient>
<linearGradient id="cl-tierra" x2="0" y2="1"><stop stop-color="#e6d596"/><stop offset=".35" stop-color="#c4a868"/><stop offset="1" stop-color="#806a40"/></linearGradient>
<linearGradient id="cl-piedra" x2="1" y2="1"><stop stop-color="#a5a48d"/><stop offset="1" stop-color="#5f6455"/></linearGradient>
<linearGradient id="cl-agua" x2="0" y2="1"><stop stop-color="#e9fbf4"/><stop offset="1" stop-color="#a5dfe0"/></linearGradient>
<linearGradient id="cl-rayo" x2="0" y2="1"><stop stop-color="#fffbd0" stop-opacity=".5"/><stop offset="1" stop-color="#fffbd0" stop-opacity="0"/></linearGradient>
<linearGradient id="cl-pie" x2="0" y2="1"><stop stop-color="#0d1f14" stop-opacity="0"/><stop offset="1" stop-color="#0d1f14" stop-opacity=".72"/></linearGradient>
</defs>
<rect width="1240" height="775" fill="url(#cl-luz)"/>
${[[330, 26], [418, 17], [496, 12], [770, 13], [846, 19], [930, 27]].map(([x, w], i) => arbolLejos(x, w, 262, i % 5 ? '#6fa066' : '#517f55')).join('')}
${mata(420, 262, 130, 56, '#6fa35e', '#558a50')}${mata(850, 262, 130, 60, '#6fa35e', '#558a50')}
${re('M548 262Q552 190 584 160Q604 138 618 140L622 262ZM676 262L672 142Q700 136 716 164Q744 196 748 262Z', '#7d9a76')}${re('M590 262Q586 196 604 160L622 150V262ZM676 262V150L692 162Q704 210 700 262Z', '#5f8064')}
${re('M616 142Q646 132 676 142L682 258H610Z', 'url(#cl-agua)')}${li('M630 150L627 240M646 146V250M662 152L666 236', '#ffffff', 4, 'opacity=".85"')}
<ellipse cx="646" cy="258" rx="118" ry="15" fill="#a9dcd6"/><path d="M580 256h40M660 262h62M610 266h30" stroke="#f3fffb" stroke-width="3.4" stroke-linecap="round"/><ellipse cx="646" cy="248" rx="54" ry="10" fill="#f5fffa" opacity=".75"/>
${mata(520, 266, 70, 30, '#86b862', '#558a50')}${mata(770, 266, 70, 30, '#86b862', '#558a50')}
${re('M470 -10H560L470 330H290ZM610 -10H668L690 300H580ZM720 -10H800L960 330H800Z', 'url(#cl-rayo)')}
<path d="M0 270Q320 246 620 262T1240 270V775H0Z" fill="url(#cl-prado)"/>
<path d="M590 266Q620 262 700 266Q742 280 852 294Q1040 318 1240 372V640Q900 672 620 664Q300 672 0 640V372Q210 320 420 298Q540 282 590 266Z" fill="#6d7a3c"/>
<path d="M604 270Q646 264 688 270Q734 288 838 304Q1040 330 1240 392V628Q900 652 620 646Q300 652 0 628V392Q210 334 432 306Q560 288 604 270Z" fill="url(#cl-tierra)"/>
${re('M380 372Q520 350 640 362Q600 384 460 392Q380 390 380 372ZM760 420Q900 398 1030 414Q960 440 830 442ZM120 440Q240 420 340 436Q270 462 160 462ZM470 500Q640 480 790 500Q680 528 520 524Z', '#f0dfa4', 'opacity=".42"')}
${li('M250 392l46 8l20 14M560 326l34 6M700 340l40 -6l22 8M900 368l44 12l34 -4M420 452l50 -8l24 12M620 440l30 10l44 -4M1060 470l40 -12M170 520l50 8M760 556l60 -8l28 12M340 560l44 6', '#87703f', 3.4, 'opacity=".7"')}
${gigante()}${espejo(gigante())}
${[[0, -10], [110, -16], [430, -20], [560, -26], [690, -26], [800, -20], [1120, -16], [1220, -10]].map(([x, y], i) => `<g transform="translate(${x} ${y}) scale(1 -1)">${mata(0, 0, i % 7 ? 84 : 110, i % 7 ? 42 : 70, i % 2 ? '#2f6237' : '#3d7a3d', L)}</g>`).join('')}
${liana(330, 0, 520, 0, 120)}${liana(740, 0, 930, 0, 120)}${liana(180, 40, 372, 0, 170)}${liana(1060, 40, 868, 0, 170)}
${helecho(250, 330, .82)}${helecho(990, 330, .82)}${helecho(330, 304, .5, '#77aa50')}${helecho(906, 304, .5, '#77aa50')}
${piedra(36, 372, 92, 48)}${piedra(1112, 372, 92, 48)}
${helecho(24, 376, 1.25)}${helecho(1216, 376, 1.25)}${helecho(128, 356, .85, '#5c9a48')}${helecho(1112, 356, .85, '#5c9a48')}
${[[300, 356], [420, 324], [520, 298], [760, 300], [856, 324], [948, 356], [180, 398], [1060, 398], [60, 470], [1186, 470], [30, 560], [1210, 560]].map(([x, y], i) => hierba(x, y, .8 + (i % 3) * .2, i % 2 ? '#7fae4d' : '#69994a')).join('')}
<path d="M0 622Q170 604 340 628Q620 650 900 628Q1080 604 1240 622V775H0Z" fill="#2c4a2c"/><path d="M0 640Q170 622 340 646Q620 668 900 646Q1080 622 1240 640V775H0Z" fill="#1d3523"/>
<rect y="430" width="1240" height="345" fill="url(#cl-pie)"/>
${helecho(-6, 660, 1.5, '#4d8a42', '#17351f')}${helecho(1246, 660, 1.5, '#4d8a42', '#17351f')}`
