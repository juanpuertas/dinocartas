//! Bots. Nunca miran la mano rival: los que anticipan trabajan sobre `Combate::imaginar`.
use remiendos_core::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dificultad { Aprendiz, Oficial, Maestra, Relojera }

impl Dificultad {
    pub const TODAS: [Dificultad; 4] = [Self::Aprendiz, Self::Oficial, Self::Maestra, Self::Relojera];
}

pub fn decidir(c: &Combate, lado: usize, d: Dificultad, rng: &mut Rng) -> Vec<u32> {
    match d {
        Dificultad::Aprendiz => al_azar(c, lado, 55, rng),
        Dificultad::Oficial => voraz(c, lado),
        Dificultad::Maestra => anticipar(c, lado, 10, 3, rng),
        Dificultad::Relojera => anticipar(c, lado, 40, 8, rng),
    }
}

fn anadir(c: &Combate, lado: usize, plan: &mut Vec<u32>, id: u32) -> bool {
    // En last stand no llega a jugar más cartas que barras le quedan.
    let l = &c.lados[lado];
    let de = |id: u32| l.mano.iter().find(|k| k.id == id).map(|k| k.criatura);
    if let Some(i) = de(id).filter(|&i| l.criaturas[i].last_stand()) {
        if plan.iter().filter(|&&p| de(p) == Some(i)).count() as u32 >= l.criaturas[i].barras { return false }
    }
    plan.push(id);
    let ok = c.validar(lado, plan).is_ok();
    if !ok {
        plan.pop();
    }
    ok
}

fn al_azar(c: &Combate, lado: usize, prob: u32, rng: &mut Rng) -> Vec<u32> {
    let mut ids: Vec<_> = c.lados[lado].mano.iter().map(|k| k.id).collect();
    rng.barajar(&mut ids);
    let mut plan = vec![];
    for id in ids {
        if rng.por_ciento(prob) {
            anadir(c, lado, &mut plan, id);
        }
    }
    plan
}

/// Elige siempre la carta que más aporta ahora mismo.
fn voraz(c: &Combate, lado: usize) -> Vec<u32> {
    let l = &c.lados[lado];
    let mut plan = vec![];
    let mut restantes: Vec<(u32, Copia)> = l
        .mano
        .iter()
        .map(|k| {
            let carta = l.carta(k);
            let ventaja = c
                .blanco_de(lado, k.criatura, carta)
                .map_or(100, |b| {
                    let el = &c.lados[1 - lado].criaturas[b];
                    carta.material.ventaja(el.cuerpo, l.criaturas[k.criatura].atributos().skill, el.atributos().skill)
                });
            let yo = &l.criaturas[k.criatura];
            let falta = |k: &Criatura| if k.last_stand() { 0 } else { k.vida_max - k.vida };
            let mut golpe = carta.ataque;
            let mut extra = 0;
            for e in &carta.efectos {
                match e {
                    Efecto::Curar(n) => extra += falta(yo).min(*n),
                    Efecto::CurarDelante(n) => extra += l.criaturas.iter().map(falta).max().unwrap_or(0).min(*n) / 2,
                    Efecto::Golpes(n) => golpe *= n,
                    Efecto::Energia(n) => extra += 40 * n,
                    _ => extra += 18,
                }
            }
            let valor = golpe * ventaja / 100 + carta.escudo / 2 + extra;
            (valor * 2 / (carta.coste + 1), *k)
        })
        .collect();
    // Lo que se hace daño a sí mismo, solo con vida de sobra.
    restantes.retain(|(_, k)| {
        let yo = &l.criaturas[k.criatura];
        !l.carta(k).efectos.iter().any(|e| matches!(e, Efecto::DanoPropio(p) if yo.vida * 100 <= yo.vida_max * (p + 10)))
    });
    let mut usadas = [0u32; 3];
    while !restantes.is_empty() {
        let (pos, _) = restantes
            .iter()
            .enumerate()
            .max_by_key(|(_, (v, k))| v * if usadas[k.criatura] > 0 { 125 } else { 100 })
            .unwrap();
        let (_, k) = restantes.remove(pos);
        if anadir(c, lado, &mut plan, k.id) {
            usadas[k.criatura] += 1;
        }
    }
    plan
}

fn valorar(c: &Combate, lado: usize) -> i64 {
    match c.resultado {
        Some(Resultado::Gana(g)) => return if g == lado { 100_000 } else { -100_000 },
        Some(Resultado::Empate) => return 0,
        None => {}
    }
    let total = |l: &Lado| -> i64 {
        let vida: i64 = l.criaturas.iter().filter(|k| k.viva()).map(|k| if k.last_stand() { 30 + 25 * k.barras as i64 } else { k.vida as i64 + 120 }).sum();
        let estados: i64 = l.criaturas.iter().filter(|k| k.viva()).flat_map(|k| Estado::TODOS.map(|e| k.estados[e as usize] as i64 * if e.es_negativo() { -10 } else { 8 })).sum();
        vida + estados + l.energia as i64 * 25 + l.mano.len() as i64 * 8
    };
    total(&c.lados[lado]) - total(&c.lados[1 - lado])
}

/// Prueba varios planes contra varios futuros imaginados y se queda con el mejor promedio.
fn anticipar(c: &Combate, lado: usize, planes: usize, mundos: usize, rng: &mut Rng) -> Vec<u32> {
    let mut candidatos = vec![voraz(c, lado), vec![]];
    for _ in 0..planes {
        candidatos.push(al_azar(c, lado, 80, rng));
    }
    let futuros: Vec<_> = (0..mundos)
        .map(|_| {
            let m = c.imaginar(lado, rng.siguiente());
            let respuesta = voraz(&m, 1 - lado);
            (m, respuesta)
        })
        .collect();
    let puntuar = |plan: &Vec<u32>| -> i64 {
        futuros
            .iter()
            .map(|(m, resp)| {
                let mut m = m.clone();
                let par: [&[u32]; 2] = if lado == 0 { [plan, resp] } else { [resp, plan] };
                m.resolver(par).expect("los bots solo proponen planes válidos");
                valorar(&m, lado)
            })
            .sum()
    };
    candidatos.into_iter().max_by_key(|p| puntuar(p)).unwrap()
}
