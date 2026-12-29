// Piezas del marcador de combate: hueso de los turnos, medallones, peana, brasas y nido. Todas se dibujan aquí.
const T = '#2b1c10'
const p = (d, f, w = 3, x = '') => `<path d="${d}" fill="${f}" stroke="${T}" stroke-width="${w}" stroke-linejoin="round" stroke-linecap="round" ${x}/>`
const li = (d, c, w = 3, o = 1) => `<path d="${d}" fill="none" stroke="${c}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round" opacity="${o}"/>`

export const DEFS_RELIQUIAS = `<defs>
<linearGradient id="rl-hueso" x2="0" y2="1"><stop stop-color="#fff6dc"/><stop offset=".55" stop-color="#e6d3a6"/><stop offset="1" stop-color="#b09462"/></linearGradient>
<linearGradient id="rl-roca" x2="0" y2="1"><stop stop-color="#a29b87"/><stop offset="1" stop-color="#57544a"/></linearGradient>
<linearGradient id="rl-aro" x2="1" y2="1"><stop stop-color="#efe3c4"/><stop offset="1" stop-color="#8d7a57"/></linearGradient>
<linearGradient id="rl-aro-r" x2="1" y2="1"><stop stop-color="#c79a86"/><stop offset="1" stop-color="#6d3a30"/></linearGradient>
<linearGradient id="rl-musgo" x2="0" y2="1"><stop stop-color="#9cc04c"/><stop offset="1" stop-color="#4d7a33"/></linearGradient>
<linearGradient id="rl-brasa" x2="0" y2="1"><stop stop-color="#ffb02e"/><stop offset=".6" stop-color="#f4731c"/><stop offset="1" stop-color="#c93c12"/></linearGradient>
<radialGradient id="rl-huevo" cx=".38" cy=".3" r=".8"><stop stop-color="#fffbe9"/><stop offset=".6" stop-color="#ecdcb4"/><stop offset="1" stop-color="#b48f5c"/></radialGradient>
<linearGradient id="rl-bien" x2="1" y2="0"><stop stop-color="#5fc23a"/><stop offset="1" stop-color="#b8ec5c"/></linearGradient>
<linearGradient id="rl-mal" x2="1" y2="0"><stop stop-color="#e0431f"/><stop offset="1" stop-color="#ff9a3c"/></linearGradient>
<linearGradient id="rl-fin" x2="1" y2="0"><stop stop-color="#ffd45e"/><stop offset="1" stop-color="#f0702c"/></linearGradient>
</defs>`

/** Hueso arqueado donde cuelgan los seis medallones. 860 × 124. */
export const HUESO = `<svg viewBox="0 0 860 124" aria-hidden="true">
${p('M62 74Q40 50 24 62Q6 76 20 92Q6 104 18 116Q38 128 54 108Q62 100 74 100Q240 62 430 62Q620 62 786 100Q798 100 806 108Q822 128 842 116Q854 104 840 92Q854 76 836 62Q820 50 798 74Q620 30 430 30Q240 30 62 74Z', 'url(#rl-hueso)', 4)}
${li('M84 78Q250 40 430 40Q610 40 776 78', '#fffdf0', 4, .8)}${li('M168 80l22 -6l8 6M330 54l18 6M520 56l24 -4l10 6M676 78l20 4', '#9c8252', 2.4, .8)}${li('M28 72Q34 66 42 68M832 72Q826 66 818 68', '#fff', 4, .8)}</svg>`

/** Medallón de piedra con la huella tallada sobre el color del elemento. */
export const medallon = (m, rival) => `<svg viewBox="0 0 64 64" aria-hidden="true">
<circle cx="32" cy="32" r="29" fill="url(#rl-aro${rival ? '-r' : ''})" stroke="${T}" stroke-width="3"/>${li('M32 4v5M32 55v5M4 32h5M55 32h5M12 12l4 4M52 12l-4 4M12 52l4 -4M52 52l-4 -4', T, 2.2, .6)}
<circle cx="32" cy="32" r="21.5" fill="var(--${m})" stroke="${T}" stroke-width="3"/><path d="M13 27A20 20 0 0 1 51 27Q32 16 13 27Z" fill="#fff" opacity=".35"/>
<path d="M32 49Q25 47 26.500 40Q20 35 16.500 24.500Q21 22 26 30L28.500 33Q27.500 20 32 14Q36.500 20 35.500 33L38 30Q43 22 47.500 24.500Q44 35 37.500 40Q39 47 32 49Z" fill="${T}" opacity=".82"/></svg>`

const ARCO = 'M9 30A91 27 0 0 0 191 30'
/** Peana con la vida en arco. `barras` son las de last stand. 200 × 72. */
export function peana({ vida, vida_max, escudo, barras }, rival) {
  const n = barras || 1
  const lleno = barras ? `<path class="urge" d="${ARCO}" fill="none" stroke="url(#rl-fin)" stroke-width="9" pathLength="${n * 10}" stroke-dasharray="8.600 1.400"/>`
    : vida ? `<path class="vida" d="${ARCO}" fill="none" stroke="url(#rl-${rival ? 'mal' : 'bien'})" stroke-width="9" pathLength="100" style="stroke-dasharray:${(100 * vida) / vida_max} 200"/>` : ''
  return `<svg viewBox="0 0 200 72" aria-hidden="true"><ellipse cx="100" cy="36" rx="97" ry="31" fill="#1b1a14" opacity=".45"/>
<ellipse cx="100" cy="30" rx="92" ry="27" fill="#3b382e" stroke="${T}" stroke-width="3"/><ellipse cx="100" cy="26" rx="82" ry="21" fill="#6c6752"/><ellipse cx="96" cy="23" rx="66" ry="14" fill="#8a846a" opacity=".7"/>
<path d="${ARCO}" fill="none" stroke="${T}" stroke-width="15"/><path d="${ARCO}" fill="none" stroke="#4c3a2a" stroke-width="9"/>${lleno}
${escudo ? `<path d="M2 34A98 35 0 0 0 198 34" fill="none" stroke="${T}" stroke-width="8"/><path class="vida" d="M2 34A98 35 0 0 0 198 34" fill="none" stroke="#7fd0f5" stroke-width="4.500" pathLength="100" style="stroke-dasharray:${Math.min(100, (100 * escudo) / vida_max)} 200"/>` : ''}</svg>`
}

/** Brasa de energía. */
export const BRASA = `<svg viewBox="0 0 48 60" aria-hidden="true">${p('M24 2Q28 14 36 23Q45 34 42 45Q37 58 24 58Q11 58 6 45Q3 34 12 23Q20 14 24 2Z', 'url(#rl-brasa)')}
<path d="M24 20Q34 31 33 42Q31 52 24 52Q17 52 15 42Q14 31 24 20Z" fill="#ffd64f"/><path d="M24 32Q29 38 28 44Q27 49 24 49Q21 49 20 44Q19 38 24 32Z" fill="#fffbd6"/>${li('M12 34Q13 28 18 23', '#ffe39a', 3, .9)}</svg>`

/** Losa cubierta de musgo donde se apoyan las brasas y el huevo. 220 × 84. */
export const LOSA = `<svg viewBox="0 0 220 84" preserveAspectRatio="none" aria-hidden="true">${p('M10 24L4 62Q20 82 60 80L160 82Q206 80 216 60L210 24Z', 'url(#rl-roca)', 3.4)}${p('M10 24Q14 6 52 6L168 5Q206 6 210 24Q206 40 110 40Q14 40 10 24Z', '#b7ae96', 3)}
${li('M40 50l10 12l-6 12M150 48l-8 10l12 8M188 44l6 14', '#3d3a31', 2.600, .7)}
${p('M10 24Q14 6 52 6Q66 6 78 7Q62 14 60 22Q46 18 40 30Q26 24 22 38Q12 34 10 24ZM210 24Q206 6 168 5Q160 12 172 18Q184 16 186 28Q198 26 200 36Q208 32 210 24Z', 'url(#rl-musgo)', 2.400)}</svg>`

/** Huevo que resuelve la ronda. */
export const HUEVO = `<svg viewBox="0 0 120 150" aria-hidden="true">${p('M60 6C90 6 108 52 108 90C108 124 88 144 60 144C32 144 12 124 12 90C12 52 30 6 60 6Z', 'url(#rl-huevo)', 4)}
<g fill="#a5713e" opacity=".8"><path d="M40 34q8 -6 12 2q0 9 -8 9q-8 -2 -4 -11ZM76 28q7 0 7 7q-5 6 -9 1q-2 -5 2 -8ZM86 60q10 -2 11 8q-4 9 -12 5q-6 -7 1 -13ZM28 76q10 -4 13 5q-2 11 -12 9q-8 -6 -1 -14ZM60 66q6 -2 7 4q-2 6 -7 4q-4 -5 0 -8ZM72 98q11 -3 13 7q-3 11 -13 8q-8 -7 0 -15ZM42 112q7 -2 9 5q-3 8 -10 5q-5 -6 1 -10ZM92 96q5 0 5 5q-4 4 -6 0ZM56 130q6 -3 8 2q-2 6 -7 4Z"/></g>
<path class="grieta" d="M18 84l16 -12l12 14l16 -16l14 14l14 -14l14 12" fill="none" stroke="${T}" stroke-width="3.400" stroke-linejoin="round" stroke-linecap="round"/>${li('M30 58Q36 34 50 22', '#fff', 6, .8)}</svg>`

export const IC = {
  guia: '<svg viewBox="0 0 32 32" aria-hidden="true"><path d="M11 12Q11 6 16.500 6Q22 6 22 11.500Q22 15 17 17.500V20" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><circle cx="17" cy="26" r="2.600" fill="currentColor"/></svg>',
  salir: '<svg viewBox="0 0 32 32" aria-hidden="true"><path d="M14 6H7V26H14M13 16H26M21 10L27 16L21 22" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>',
  registro: '<svg viewBox="0 0 32 32" aria-hidden="true"><path d="M7 9H25M7 16H25M7 23H18" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round"/></svg>',
}
