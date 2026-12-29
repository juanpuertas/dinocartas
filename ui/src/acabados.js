// Acabados (skins) que se ganan en la campaña. Solo cambian la pintura del cuerpo.
export const ACABADOS = {
  porcelana: ['Porcelana', 'Supera La Cantera'],
  laton: ['Latón', 'Supera El Cuarto de Máquinas'],
  musgo: ['Musgo', 'Supera El Invernadero'],
  origami: ['Origami', 'Supera El Altillo de los Vientos'],
  vitral: ['Vitral', 'Supera La Cisterna'],
  luciernaga: ['Luciérnaga', 'Supera El Insectario'],
  hilo_de_oro: ['Hilo de oro', 'Final «El último hilo»'],
  jardin: ['Jardín', 'Final «El jardín del taller»'],
  relojeria: ['Relojería', 'Final «Un día más de cuerda»'],
  retales: ['Retales', 'Completa un viaje del Modo Retales'],
  medianoche: ['Medianoche', 'Completa la historia en dificultad 5 o más'],
}
/** Escenarios para jugar con bots y amigos. `premio` es el acabado que se gana en la misma sala. */
export const ESCENARIOS = {
  selva: ['El Claro de los Helechos'], playa: ['La Playa de los Fósiles'], helado: ['El Valle Helado'], patio: ['El Patio de los Carretes'], taller: ['El Taller'],
  Tierra: ['La Cantera', 'porcelana'], Rayo: ['El Cuarto de Máquinas', 'laton'], Planta: ['El Invernadero', 'musgo'],
  Aire: ['El Altillo de los Vientos', 'origami'], Agua: ['La Cisterna', 'vitral'], Insecto: ['El Insectario', 'luciernaga'],
}

const v = (m) => `var(--${m})`
const mez = (m, p, con) => `color-mix(in oklab, var(--${m}) ${p}%, ${con})`
const TINTA = '#1f2740'
// [ancho, alto, dibujo]: `m` es el elemento del cuerpo, para que siempre se reconozca.
const TRAMAS = {
  porcelana: (m) => [44, 44, `<rect width="44" height="44" fill="${mez(m, 14, '#ffffff')}"/><g fill="none" stroke="${mez(m, 75, '#1c2f7a')}" stroke-width="2.2" stroke-linecap="round"><circle cx="13" cy="13" r="3"/><path d="M13 7V4M13 19V22M7 13H4M19 13H22M30 30q6-8 10 0q-4 8-10 0M30 30q-6 2-8 8"/></g>`],
  laton: (m) => [40, 40, `<rect width="40" height="40" fill="#d2a243"/><path d="M0 0H40V7H0Z" fill="${v(m)}"/><path d="M0 9H40" stroke="#f3d68a" stroke-width="2.5"/><path d="M0 38H40M20 9V38" stroke="#8f6a22" stroke-width="2"/><circle cx="8" cy="16" r="2.4" fill="#8f6a22"/><circle cx="32" cy="16" r="2.4" fill="#8f6a22"/><circle cx="8" cy="31" r="2.4" fill="#8f6a22"/><circle cx="32" cy="31" r="2.4" fill="#8f6a22"/>`],
  musgo: (m) => [46, 40, `<rect width="46" height="40" fill="${mez(m, 82, '#3f4a2a')}"/><path d="M2 12q4-10 12-6q10-4 10 6q0 8-11 7Q3 20 2 12ZM26 30q2-8 10-6q9-2 8 6q-2 7-9 6q-8 1-9-6Z" fill="#8fbf5a"/><path d="M8 11l2-4M14 13l1-5M32 30l1-4M38 31l2-4" stroke="#5c8a35" stroke-width="2" stroke-linecap="round"/><circle cx="34" cy="8" r="2.5" fill="#f3e6a0"/>`],
  origami: (m) => [48, 42, `<rect width="48" height="42" fill="${v(m)}"/><path d="M0 0H24L0 21Z" fill="${mez(m, 45, '#ffffff')}"/><path d="M24 0H48V21Z" fill="${mez(m, 76, '#1f2740')}"/><path d="M0 21L24 42H0Z" fill="${mez(m, 82, '#1f2740')}"/><path d="M48 21L24 42H48Z" fill="${mez(m, 60, '#ffffff')}"/>`],
  vitral: (m) => [50, 46, `<rect width="50" height="46" fill="${v(m)}"/><path d="M0 0H20L12 18L0 14Z" fill="#ffd45e"/><path d="M20 0H50V12L30 22L12 18Z" fill="${mez(m, 55, '#ffffff')}"/><path d="M50 12V34L36 30L30 22Z" fill="#ef7b8f"/><path d="M0 14L12 18L16 34L0 32Z" fill="#7fd6c2"/><path d="M36 30L50 34V46H28Z" fill="#8fb4ff"/><path d="M0 14L12 18L20 0M12 18L30 22L50 12M30 22L36 30L50 34M12 18L16 34L0 32M36 30L28 46M16 34L28 46M16 34L36 30" fill="none" stroke="${TINTA}" stroke-width="2.4"/>`],
  luciernaga: (m) => [42, 42, `<rect width="42" height="42" fill="${mez(m, 26, '#1d2350')}"/><g fill="${mez(m, 70, '#ffffff')}"><circle cx="10" cy="10" r="7" opacity=".3"/><circle cx="10" cy="10" r="3.2"/><circle cx="31" cy="27" r="9" opacity=".3"/><circle cx="31" cy="27" r="4.2"/><circle cx="12" cy="33" r="1.8"/><circle cx="33" cy="7" r="1.8"/></g>`],
  hilo_de_oro: (m) => [36, 36, `<rect width="36" height="36" fill="${mez(m, 88, '#3a1f4a')}"/><path d="M4 4L14 14M14 4L4 14M22 22L32 32M32 22L22 32" stroke="#ffd75e" stroke-width="3" stroke-linecap="round"/><path d="M20 9H34M2 27H16" stroke="#ffe9a6" stroke-width="2.2" stroke-dasharray="4 3" stroke-linecap="round"/>`],
  jardin: (m) => { const f = (x, y, c) => `<g transform="translate(${x} ${y})"><g fill="${c}"><circle cy="-4.5" r="3.4"/><circle cx="4.3" cy="-1.4" r="3.4"/><circle cx="2.7" cy="3.7" r="3.4"/><circle cx="-2.7" cy="3.7" r="3.4"/><circle cx="-4.3" cy="-1.4" r="3.4"/></g><circle r="2.6" fill="#ffd45e"/></g>`; return [48, 44, `<rect width="48" height="44" fill="${mez(m, 60, '#ffffff')}"/><path d="M14 18q8 10 20 14M36 6q-6 8 0 16" fill="none" stroke="#5fa257" stroke-width="2.4"/>${f(12, 12, '#ffffff')}${f(36, 32, '#f58aa6')}<path d="M24 24q-1-7 6-8q1 7-6 8Z" fill="#5fa257"/>`] },
  relojeria: (m) => [50, 50, `<rect width="50" height="50" fill="#f6ead0"/><g fill="none"><circle cx="15" cy="15" r="9" stroke="${v(m)}" stroke-width="5" stroke-dasharray="4 3"/><circle cx="15" cy="15" r="7" fill="${v(m)}"/><circle cx="37" cy="36" r="7" stroke="#b98a3a" stroke-width="4.5" stroke-dasharray="3.4 2.6"/><circle cx="37" cy="36" r="5.4" fill="#d9ab52"/></g><circle cx="15" cy="15" r="2.6" fill="#f6ead0"/><circle cx="37" cy="36" r="2" fill="#f6ead0"/><path d="M34 12H44M39 7V17" stroke="#b98a3a" stroke-width="2" stroke-linecap="round"/>`],
}
TRAMAS.retales = (m) => [56, 56, `<rect width="56" height="56" fill="${v(m)}"/><path d="M28 0H56V28H28Z" fill="#f3e2bd"/><path d="M0 28H28V56H0Z" fill="#ef8f7b"/><path d="M28 28H56V56H28Z" fill="${mez(m, 55, '#ffffff')}"/><g fill="#ef7b63"><circle cx="35" cy="7" r="2.6"/><circle cx="48" cy="12" r="2.6"/><circle cx="38" cy="20" r="2.6"/></g><path d="M4 34L24 54M4 46L12 54M16 34L24 42" stroke="#fff3dd" stroke-width="2.4"/><path d="M0 28H56M28 0V56" stroke="${TINTA}" stroke-width="2.2" stroke-dasharray="5 4"/>`]
TRAMAS.medianoche = (m) => { const e = (x, y, r) => `<path d="M${x} ${y - r}L${x + r * .28} ${y - r * .28}L${x + r} ${y}L${x + r * .28} ${y + r * .28}L${x} ${y + r}L${x - r * .28} ${y + r * .28}L${x - r} ${y}L${x - r * .28} ${y - r * .28}Z" fill="#fff3c4"/>`; return [52, 48, `<rect width="52" height="48" fill="${mez(m, 34, '#2a1f5c')}"/><path d="M0 34Q14 24 28 34T56 30V42Q40 48 28 42T0 44Z" fill="${mez(m, 70, '#6b4fc4')}" opacity=".7"/>${e(13, 12, 7)}${e(39, 22, 5)}<circle cx="28" cy="8" r="1.6" fill="#fff"/><circle cx="8" cy="28" r="1.6" fill="#fff"/><circle cx="45" cy="7" r="1.4" fill="#fff"/>`] }

/** Pintura del cuerpo: [definición SVG, color]. Un acabado desconocido se dibuja normal. */
export function pintura(acabado, m) {
  if (!Object.hasOwn(TRAMAS, acabado ?? '')) return ['', v(m)]
  const [w, h, d] = TRAMAS[acabado](m), id = `ac-${acabado}-${m}`
  return [`<defs><pattern id="${id}" width="${w}" height="${h}" patternUnits="userSpaceOnUse" patternTransform="scale(3.7)">${d}</pattern></defs>`, `url(#${id})`]
}

const CLAVE = 'remiendos.escenario'
export const leerEscenario = () => localStorage.getItem(CLAVE) ?? 'selva'
export const elegirEscenario = (x) => localStorage.setItem(CLAVE, x)
