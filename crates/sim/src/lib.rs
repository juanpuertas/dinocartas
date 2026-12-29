//! Entrenamiento: combates entre bots, uno a uno o en lote.
use remiendos_ai::{decidir, Dificultad};
use remiendos_core::*;
use serde::Serialize;

pub type Equipo = [Diseno; 3];

const NOMBRES: [&str; 14] = [
    "Pespunte", "Tachuela", "Grumo", "Dobladillo", "Canica", "Tuerca", "Migajón",
    "Pelusa", "Astilla", "Garabato", "Botones", "Hollín", "Retoño", "Tintero",
];

pub fn equipo_aleatorio(cat: &Catalogo, rng: &mut Rng) -> Equipo {
    let mut nombres = NOMBRES;
    rng.barajar(&mut nombres);
    std::array::from_fn(|i| Diseno {
        nombre: nombres[i].into(),
        cuerpo: Material::TODOS[rng.hasta(6)],
        piezas: Hueco::TODOS.map(|h| {
            let op: Vec<_> = cat.cartas.iter().filter(|c| c.hueco == h).collect();
            op[rng.hasta(op.len())].id.clone()
        }),
        nucleo: cat.nucleos[rng.hasta(cat.nucleos.len())].id.clone(),
        skin: String::new(),
    })
}

pub fn montar(cat: &Catalogo, e: &Equipo) -> Result<[Criatura; 3], String> {
    Ok([cat.construir(&e[0])?, cat.construir(&e[1])?, cat.construir(&e[2])?])
}

#[derive(Serialize)]
pub struct Repeticion { pub inicial: Vista, pub eventos: Vec<Evento>, pub resultado: Resultado, pub rondas: u32 }

pub fn combate(cat: &Catalogo, equipos: [&Equipo; 2], bots: [Dificultad; 2], semilla: u64) -> Result<Repeticion, String> {
    let mut c = Combate::new([montar(cat, equipos[0])?, montar(cat, equipos[1])?], semilla);
    let mut rng = Rng::new(semilla ^ 0xB07);
    let inicial = c.vista(0);
    let mut eventos = vec![];
    loop {
        let a = decidir(&c, 0, bots[0], &mut rng);
        let b = decidir(&c, 1, bots[1], &mut rng);
        eventos.extend(c.resolver([&a, &b]).map_err(|e| format!("{e:?}"))?);
        if let Some(resultado) = c.resultado {
            return Ok(Repeticion { inicial, eventos, resultado, rondas: c.ronda });
        }
    }
}

#[derive(Serialize, Default)]
pub struct Resumen {
    pub partidas: u32,
    pub victorias: [u32; 2],
    pub empates: u32,
    pub rondas_media: f32,
    pub rondas_max: u32,
    /// Por material de cuerpo y de pieza: (nombre, % de victorias).
    pub cuerpos: Vec<(String, f32)>,
    pub piezas: Vec<(String, f32)>,
}

/// Con `equipos` en `None`, cada partida usa equipos al azar.
pub fn lote(cat: &Catalogo, equipos: [Option<&Equipo>; 2], bots: [Dificultad; 2], n: u32, semilla: u64) -> Result<Resumen, String> {
    let mut rng = Rng::new(semilla);
    let mut r = Resumen { partidas: n, ..Default::default() };
    let mut rondas = 0;
    let mut cuerpos = [[0u32; 2]; 6];
    let mut piezas = vec![[0u32; 2]; cat.cartas.len() + cat.nucleos.len()];
    for _ in 0..n {
        let e: [Equipo; 2] = equipos.map(|e| e.cloned().unwrap_or_else(|| equipo_aleatorio(cat, &mut rng)));
        let rep = combate(cat, [&e[0], &e[1]], bots, rng.siguiente())?;
        rondas += rep.rondas;
        r.rondas_max = r.rondas_max.max(rep.rondas);
        let Resultado::Gana(g) = rep.resultado else {
            r.empates += 1;
            continue;
        };
        r.victorias[g] += 1;
        for (l, equipo) in e.iter().enumerate() {
            let k = (l == g) as usize;
            for d in equipo {
                cuerpos[d.cuerpo as usize][k] += 1;
                for id in d.piezas.iter().chain([&d.nucleo]) {
                    let i = cat.cartas.iter().position(|c| &c.id == id)
                        .or_else(|| cat.nucleos.iter().position(|c| &c.id == id).map(|i| i + cat.cartas.len()));
                    piezas[i.unwrap()][k] += 1;
                }
            }
        }
    }
    let pct = |v: &[u32; 2]| 100.0 * v[1] as f32 / (v[0] + v[1]).max(1) as f32;
    r.rondas_media = rondas as f32 / n.max(1) as f32;
    r.cuerpos = Material::TODOS.iter().zip(&cuerpos).map(|(m, v)| (format!("{m:?}"), pct(v))).collect();
    let nombres = cat.cartas.iter().map(|c| &c.nombre).chain(cat.nucleos.iter().map(|c| &c.nombre));
    r.piezas = nombres.zip(&piezas).map(|(m, v)| (m.clone(), pct(v))).collect();
    r.piezas.sort_by(|a, b| b.1.total_cmp(&a.1));
    Ok(r)
}
