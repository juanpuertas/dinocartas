// Las canciones del juego, escritas para él. Cada compás son ocho corcheas: nota, `-` la alarga, `.` calla.
// `forma` es el orden de las partes; con apóstrofo ("A'") la melodía va doblada.
// `volumen` = [melodía, bajo, acompañamiento, ritmo]. En `bajo`: r raíz, q quinta, o octava.
export const CANCIONES = {
  // Portada y granja: selva alegre en do mayor.
  valle: {
    pulso: 104, balanceo: 0.22, forma: ['A', "A'", 'B', "A'"], doble: 'flauta', octava: 1, volumen: [0.26, 0.26, 0.05, 0.15], pajaros: true,
    bajo: 'r..rq...', rasgueo: '..x..xx.', acompana: 'cuerda', sube: 2, colchon: 0.016,
    ritmo: { maraca: 'xxXxxxXx', conga: 'O..x.oX.', madera: 'x...x...' }, redoble: { conga: 'O.xXO.XX' },
    partes: {
      A: { voz: 'marimba', acordes: ['C', 'Am', 'F', 'G', 'C', 'Em', 'F', 'G'], melodia: ['E5 . G5 . C6 . G5 E5', 'A5 - G5 E5 . C5 E5 .', 'F5 . A5 . C6 A5 F5 .', 'G5 - - D5 . E5 F5 .', 'E5 . G5 . C6 . D6 C6', 'B5 - G5 . E5 . G5 .', 'A5 . G5 F5 . E5 D5 .', 'G5 - - . . . D5 D#5'] },
      B: { voz: 'flauta', acordes: ['F', 'G', 'Em', 'Am', 'Dm', 'G', 'C', 'C'], melodia: ['A5 - - - C6 - A5 -', 'B5 - - - D6 - B5 -', 'G5 - - B5 - - E5 -', 'C6 - B5 - A5 - - .', 'F5 - A5 - D6 - C6 -', 'B5 - A5 - G5 - F5 -', 'E5 - - G5 - - C6 -', 'C6 - - - . . . .'] },
    },
  },
  // Mapa de la aventura: tranquila y con misterio, en re menor.
  mapa: {
    pulso: 88, forma: ['A', 'C', "A'", 'C'], doble: 'kalimba', octava: 2, volumen: [0.2, 0.22, 0.075, 0.1], pajaros: true,
    bajo: 'r...q...', arpegio: true, colchon: 0.03,
    ritmo: { maraca: 'x.x.x.x.', conga: 'o.....x.' },
    partes: {
      A: { voz: 'flauta', acordes: ['Dm', 'Bb', 'F', 'C', 'Dm', 'Bb', 'C', 'Dm'], melodia: ['D5 - - F5 - - A5 -', 'G5 - F5 - D5 - - .', 'C5 - - F5 - - A5 -', 'G5 - - - - - E5 F5', 'D5 - - F5 - - A5 -', 'D6 - C6 - Bb5 - A5 -', 'G5 - A5 - G5 - E5 -', 'D5 - - - - . . .'] },
      C: { voz: 'marimba', acordes: ['Gm', 'Dm', 'Bb', 'F', 'Gm', 'Dm', 'A', 'A'], melodia: ['. . D5 . G5 . . .', '. . F5 . A5 . . .', '. . D5 . F5 . Bb5 .', 'A5 - - . . . . .', '. . D5 . G5 . Bb5 .', 'A5 - F5 - D5 - - .', '. . E5 . A5 . C#6 .', 'E5 - - - - . . .'] },
    },
  },
  // Pelea normal: tambores y melodía saltarina en la menor.
  pelea: {
    pulso: 136, forma: ['A', "A'", 'B', "A'"], doble: 'marimba', octava: 1, volumen: [0.24, 0.27, 0.045, 0.24],
    bajo: 'r.rrq.ro', rasgueo: '..x...x.', acompana: 'cuerda', sube: 2,
    ritmo: { bombo: 'X..xX...', caja: '..X...X.', maraca: 'xxxxxxxx', conga: '.x.oO.xx' }, redoble: { caja: '..X.x.XX', conga: 'OoxXOoxX' },
    partes: {
      A: { voz: 'cuerda', acordes: ['Am', 'F', 'G', 'Am', 'Am', 'F', 'G', 'E'], melodia: ['A4 . C5 . E5 . A5 G5', 'F5 . E5 C5 . A4 C5 .', 'B4 . D5 . G5 . F5 D5', 'E5 - - C5 . B4 C5 .', 'A4 . C5 . E5 . A5 B5', 'C6 . A5 F5 . A5 G5 .', 'B5 . G5 D5 . G5 F5 .', 'E5 - - - G#4 B4 D5 E5'] },
      B: { voz: 'flauta', acordes: ['C', 'G', 'Am', 'F', 'Dm', 'F', 'E', 'E'], melodia: ['G5 - - E5 - - C6 -', 'B5 - - G5 - - D5 -', 'C6 - - A5 - - E5 -', 'A5 - G5 - F5 - E5 -', 'D5 - F5 - A5 - D6 -', 'C6 - A5 - F5 - A5 -', 'B5 - - - G#5 - - -', 'E5 . E5 . G#5 . B5 .'] },
    },
  },
  // Jefes: más rápida y grave, en re menor.
  jefe: {
    pulso: 152, forma: ['A', "A'", 'B', "A'"], doble: 'marimba', octava: 2, volumen: [0.26, 0.3, 0.05, 0.27],
    bajo: 'rrrrrrqo', rasgueo: 'X..X..x.', acompana: 'cuerda', sube: 1, colchon: 0.02,
    ritmo: { bombo: 'X.xXX.x.', caja: '..X...X.', maraca: 'XxxxXxxx', conga: 'O.xO.xOx' }, redoble: { caja: '..X.XXXX', conga: 'OOxxOOXX' },
    partes: {
      A: { voz: 'metal', acordes: ['Dm', 'Dm', 'Eb', 'Dm', 'Gm', 'Dm', 'A', 'A'], melodia: ['D4 . D4 F4 . D4 G4 F4', 'D4 . D4 A4 . G4 F4 E4', 'Eb4 . Eb4 G4 . Bb4 A4 G4', 'F4 - E4 - D4 - - .', 'G4 . Bb4 . D5 . C5 Bb4', 'A4 . F4 . D5 . A4 F4', 'E4 . G4 . A4 . C#5 E5', 'A4 - - - C#5 - E5 -'] },
      B: { voz: 'flauta', acordes: ['Bb', 'C', 'Dm', 'A', 'Bb', 'Gm', 'A', 'A'], melodia: ['D5 - - - F5 - D5 -', 'E5 - - - G5 - E5 -', 'F5 - - - A5 - F5 -', 'E5 - - - C#5 - - -', 'F5 - D5 - Bb5 - A5 -', 'G5 - Bb5 - D6 - Bb5 -', 'A5 - - - G5 - E5 -', 'A5 . A5 . C#6 . E6 .'] },
    },
  },
}
