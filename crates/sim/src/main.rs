use remiendos_ai::Dificultad;

/// Uso: simulador [partidas] [bot A 0-3] [bot B 0-3] [semilla]
fn main() -> Result<(), String> {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().map_err(|_| format!("Número no válido: {x}"))).collect::<Result<_, _>>()?;
    let arg = |i: usize, def: u64| a.get(i).copied().unwrap_or(def);
    let bot = |i: usize| Dificultad::TODAS.get(arg(i, 1) as usize).copied().ok_or("La dificultad va de 0 a 3".to_string());
    let bots = [bot(1)?, bot(2)?];
    let cat = remiendos_content::catalogo()?;
    let t = std::time::Instant::now();
    let r = remiendos_sim::lote(&cat, [None, None], bots, arg(0, 1000) as u32, arg(3, 1))?;
    println!("{:?} vs {:?}: {:?} de {} | empates {} | rondas: media {:.1}, max {} | {:.1?}", bots[0], bots[1], r.victorias, r.partidas, r.empates, r.rondas_media, r.rondas_max, t.elapsed());
    for (n, p) in r.cuerpos { println!("  cuerpo {n:<8} {p:.1}%"); }
    for (n, p) in r.piezas { println!("  {n:<22} {p:.1}%"); }
    Ok(())
}
