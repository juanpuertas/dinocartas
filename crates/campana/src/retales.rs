//! Modo Retales: un viaje corto con equipo al azar, mezclando rivales de todas las salas.
use crate::*;

/// Derrotas que terminan el viaje.
pub const HILOS: u32 = 3;

/// Mejoras que duran lo que dura el viaje. Se acumulan.
#[derive(Clone, Debug, Serialize)]
pub struct Retal { pub id: &'static str, pub nombre: &'static str, pub texto: &'static str }

pub const RETALES: [Retal; 10] = [
    Retal { id: "relleno", nombre: "Relleno extra", texto: "+45 de vida máxima para todos." },
    Retal { id: "cabezal", nombre: "Cabezal de plomo", texto: "+12 de ataque en las cartas de Cabeza que ya atacan." },
    Retal { id: "guantes", nombre: "Guantes de cuero", texto: "+12 de ataque en las cartas de Manos que ya atacan." },
    Retal { id: "latigo", nombre: "Cola trenzada", texto: "+12 de ataque en las cartas de Cola que ya atacan." },
    Retal { id: "forro", nombre: "Forro doble", texto: "+25 de escudo en las cartas de Lomo." },
    Retal { id: "chispa", nombre: "Chispa de repuesto", texto: "Empiezas cada combate con 1 más de energía." },
    Retal { id: "algodon", nombre: "Algodón de azúcar", texto: "Todos empiezan cada combate con Acolchado (1)." },
    Retal { id: "cera", nombre: "Cera de lustrar", texto: "Todos empiezan cada combate con Pulido (2)." },
    Retal { id: "cordones", nombre: "Cordones nuevos", texto: "Todos empiezan cada combate con Ligero (3)." },
    Retal { id: "vendas", nombre: "Vendas de lino", texto: "Recuperas un 15% más de vida después de ganar." },
];

/// Sala del viaje. Sale entera de la semilla, así que no hace falta guardarla.
pub fn sala_retales(salas: &[Sala], semilla: u64) -> Sala {
    let mut rng = Rng::new(semilla ^ 0x2E7A);
    use Tipo::*;
    let pisos = vec![Combate, Combate, Evento, Combate, Elite, Taller, Combate, Evento, Combate, Jefe];
    let combates = (0..7u32).map(|i| {
        let s = &salas[rng.hasta(salas.len())];
        let mut e = s.combates[rng.hasta(s.combates.len())].clone();
        // Aquí la dificultad la marca el piso, no la sala de donde viene el rival.
        e.vida = 52 + i * 4;
        e.bot = if i < 5 { Dificultad::Oficial } else { Dificultad::Maestra };
        e
    }).collect();
    let elites = (0..2).map(|_| {
        let s = &salas[rng.hasta(salas.len())];
        let mut e = s.elites[rng.hasta(s.elites.len())].clone();
        e.vida = 63;
        e
    }).collect();
    let mut jefe = salas[rng.hasta(salas.len())].jefe.clone();
    jefe.vida = 51;
    let mut eventos: Vec<Suceso> = salas.iter().flat_map(|s| s.eventos.clone()).collect();
    rng.barajar(&mut eventos);
    eventos.truncate(6);
    // Lo que se decide aquí no toca la historia.
    for o in eventos.iter_mut().flat_map(|e| &mut e.opciones) {
        o.efectos.retain(|x| !matches!(x, Consecuencia::Decision(_)));
    }
    Sala {
        id: "retales".into(), nombre: "Modo Retales".into(), material: Material::TODOS[rng.hasta(6)], pisos,
        intro: vec![
            "El cajón de los retales se ha volcado. Tres dinosaurios que no se conocían de nada salen rodando.".into(),
            format!("Tenéis {HILOS} hilos: cada derrota gasta uno. Después de cada victoria, elegid un retal que os haga más fuertes durante este viaje."),
        ],
        ecos: vec![], cierre: "El cajón se cierra con un suspiro. Hasta la próxima.".into(),
        combates, elites, jefe, eventos,
        final_: Suceso { titulo: "El fondo del cajón".into(), texto: "Debajo de todo queda un retal que no combina con nada. Os queda perfecto.".into(), opciones: vec![
            Opcion { texto: "Coserlo".into(), efectos: vec![Consecuencia::Curar(100)], resultado: "Torcido, a la vista y muy vuestro.".into(), requiere: vec![] },
        ] },
    }
}

/// Aplica las mejoras al equipo antes de un combate.
pub(crate) fn coser(retales: &[String], c: &mut Combate) {
    let n = |id: &str| retales.iter().filter(|r| *r == id).count() as u32;
    let l = &mut c.lados[0];
    l.energia = (l.energia + n("chispa")).min(MAX_ENERGIA);
    let ataque = [n("cabezal"), n("guantes"), 0, n("latigo")];
    for k in &mut l.criaturas {
        k.vida_max += 45 * n("relleno");
        for (h, carta) in k.cartas.iter_mut().enumerate() {
            let mut x = (**carta).clone();
            if x.ataque > 0 { x.ataque += 12 * ataque[h] }
            if h == Hueco::Lomo as usize { x.escudo += 25 * n("forro") }
            *carta = std::sync::Arc::new(x);
        }
        for (id, e, cuanto) in [("algodon", Estado::Acolchado, 1), ("cera", Estado::Pulido, 2), ("cordones", Estado::Ligero, 3)] {
            k.estados[e as usize] = (n(id) * cuanto).min(5) as u8;
        }
    }
}
