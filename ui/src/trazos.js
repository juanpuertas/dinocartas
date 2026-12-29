// Trazos básicos con los que se dibujan los dinosaurios y sus piezas grandes.
export const T = 'var(--tinta)'
export const P = (d, f, w = 9, extra = '') => `<path d="${d}" fill="${f}" stroke="${T}" stroke-width="${w}" stroke-linejoin="round" stroke-linecap="round" ${extra}/>`
export const F = (d, f, op = 1) => `<path d="${d}" fill="${f}" opacity="${op}"/>`
export const L = (d, c = T, w = 6, op = 1) => `<path d="${d}" fill="none" stroke="${c}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round" opacity="${op}"/>`
export const E = (x, y, rx, ry, f, g = 0, op = 1) => `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="${f}" opacity="${op}" transform="rotate(${g} ${x} ${y})"/>`
export const O = (x, y, r, f, w = 9) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${f}" stroke="${T}" stroke-width="${w}"/>`
