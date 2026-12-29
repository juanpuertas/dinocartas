use remiendos_ai::{decidir, Dificultad};
use remiendos_campana::*;
use remiendos_core::*;

fn todas() -> (Catalogo, Vec<Sala>) {
    let c = remiendos_content::catalogo().unwrap();
    let s = salas(&c).unwrap();
    (c, s)
}
fn todo() -> (Catalogo, Sala) {
    let (c, s) = todas();
    (c, s.into_iter().next().unwrap())
}

/// Juega el combate pendiente con un bot en el lugar del jugador.
fn pelear(p: &Progreso, cat: &Catalogo, sala: &Sala, d: Dificultad, rng: &mut Rng) -> Combate {
    let (mut c, bot) = p.combate(cat, sala, rng.siguiente()).unwrap();
    while c.resultado.is_none() {
        let a = decidir(&c, 0, d, rng);
        let b = decidir(&c, 1, bot, rng);
        c.resolver([&a, &b]).unwrap();
    }
    c
}

#[test]
fn todo_nodo_tiene_entrada_y_salida() {
    let (_, sala) = todo();
    for s in 0..500 {
        let p = Progreso::nuevo(&sala, s);
        for (i, fila) in p.mapa.iter().enumerate() {
            let Some(sig) = p.mapa.get(i + 1) else { assert_eq!(fila.len(), 1); break };
            assert!(fila.iter().all(|n| !n.sigue.is_empty() && n.sigue.iter().all(|&j| j < sig.len())));
            assert!((0..sig.len()).all(|j| fila.iter().any(|n| n.sigue.contains(&j))), "semilla {s} piso {i}");
        }
    }
}

/// Juega la sala actual entera eligiendo al azar. Devuelve derrotas totales, en el jefe y rondas.
fn completar(p: &mut Progreso, cat: &Catalogo, sala: &Sala, rng: &mut Rng) -> [u32; 3] {
    let (antes, mut jefe, mut rondas) = (p.derrotas, 0, 0);
    while !p.superada {
        // Guardar y cargar en cada paso no cambia nada.
        *p = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
        assert!(p.valido(cat, sala));
        match p.pendiente.clone() {
            None => { let o = p.opciones(); p.entrar(o[rng.hasta(o.len())]).unwrap() }
            Some(Pendiente::Combate) => {
                let c = pelear(p, cat, sala, Dificultad::Maestra, rng);
                rondas += c.ronda;
                let es_jefe = p.nodo().unwrap().tipo == Tipo::Jefe;
                if !p.terminar(cat, &c, rng.siguiente()).unwrap() && es_jefe { jefe += 1 }
                assert!(p.derrotas - antes < 60, "atascado en {}", p.encuentro(sala).unwrap().nombre);
            }
            Some(Pendiente::Premio(_)) => p.premio(0).unwrap(),
            Some(Pendiente::Taller) => p.mejorar(Mejora::Reforzar(0)).unwrap(),
            Some(Pendiente::Perdido) => unreachable!("solo ocurre en Retales"),
            Some(Pendiente::Evento | Pendiente::Final) => { p.decidir(cat, sala, 0, rng.siguiente()).unwrap(); }
        }
    }
    [p.derrotas - antes, jefe, rondas]
}

#[test]
fn se_completan_todas_las_salas_seguidas() {
    let (cat, salas) = todas();
    const N: u64 = 40;
    let mut suma = vec![[0; 3]; salas.len()];
    for s in 0..N {
        let mut rng = Rng::new(s);
        let mut p = Progreso::nuevo(&salas[0], s);
        for (k, sala) in salas.iter().enumerate() {
            if k > 0 { p.bajar(&salas, rng.siguiente()).unwrap(); }
            assert_eq!((p.sala, p.camino.len(), p.vida), (k, 0, [100; 3]));
            let r = completar(&mut p, &cat, sala, &mut rng);
            for x in 0..3 { suma[k][x] += r[x]; }
        }
        assert!(p.bajar(&salas, 1).is_err(), "no hay más salas");
    }
    for (s, t) in salas.iter().zip(suma) {
        println!("{}: {:.1} derrotas ({:.1} en el jefe), {} rondas", s.nombre, t[0] as f32 / N as f32, t[1] as f32 / N as f32, t[2] / N as u32);
    }
}

#[test]
fn dificultad_de_cada_encuentro() {
    let (cat, salas) = todas();
    let mut rng = Rng::new(3);
    let mut jefes = vec![];
    for (k, sala) in salas.iter().enumerate() {
        let mut base = Progreso::nuevo(sala, 1);
        // Lo que se trae, como mínimo, de cada sala anterior: élite, banco y algún suceso.
        base.extra = [k as u32 * 60; 3];
        println!("== {}", sala.nombre);
        let mut medir = |tipo, dato, nombre: &str| {
            let mut p = base.clone();
            p.mapa[0][0] = Nodo { tipo, dato, sigue: vec![0] };
            p.entrar(0).ok();
            p.pendiente = Some(Pendiente::Combate);
            let n = (0..120).filter(|_| pelear(&p, &cat, sala, Dificultad::Maestra, &mut rng).resultado == Some(Resultado::Gana(0))).count();
            println!("{nombre:<24} {}%", n * 100 / 120);
            n * 100 / 120
        };
        for (i, e) in sala.combates.iter().enumerate() { assert!(medir(Tipo::Combate, i, &e.nombre) >= 35); }
        for (i, e) in sala.elites.iter().enumerate() { assert!(medir(Tipo::Elite, i, &e.nombre) >= 20); }
        let j = medir(Tipo::Jefe, 0, &sala.jefe.nombre);
        jefes.push((sala.nombre.clone(), j));
    }
    // Se miran todos juntos: al tocar las cartas conviene ver la tabla entera.
    assert!(jefes.iter().all(|(_, j)| (10..=75).contains(j)), "{jefes:?}");
}

#[test]
fn una_partida_antigua_sigue_valiendo() {
    let (cat, salas) = todas();
    let mut v = serde_json::to_value(Progreso::nuevo(&salas[0], 5)).unwrap();
    v.as_object_mut().unwrap().remove("sala");
    let p: Progreso = serde_json::from_value(v).unwrap();
    assert!(p.sala == 0 && p.valido(&cat, &salas[0]));
}

#[test]
fn los_ecos_dependen_de_lo_decidido() {
    let (_, salas) = todas();
    let mut p = Progreso::nuevo(&salas[0], 5);
    let sin = p.intro(&salas[1]).len();
    p.decisiones.push("vasija_recompuesta".into());
    assert_eq!(p.intro(&salas[1]).len(), sin + 1);
}

fn con_regla(r: Regla) -> Combate {
    let (cat, salas) = todas();
    let mut p = Progreso::nuevo(&salas[0], 1);
    p.entrar(0).unwrap();
    p.combate(&cat, &salas[0], 1).unwrap().0.con_reglas(vec![r])
}

#[test]
fn la_presion_estalla_salvo_que_abras_la_valvula() {
    let r = Regla::Presion { tope: 3, dano: 75, valvula: 2 };
    // Sin energía al cerrar la ronda: a la tercera, vapor para los tres.
    let mut c = con_regla(r);
    for ronda in 1..=3 {
        c.lados[0].energia = 0;
        let ev = c.resolver([&[], &[]]).unwrap();
        assert_eq!(ev.iter().filter(|e| matches!(e, Evento::Vapor { .. })).count(), if ronda == 3 { 3 } else { 0 });
        assert_eq!(c.vista(0).presion, Some([ronda % 3, 3]));
    }
    // Con energía de sobra se gasta en la válvula y no sube.
    let mut c = con_regla(r);
    c.resolver([&[], &[]]).unwrap();
    assert_eq!((c.vista(0).presion, c.lados[0].energia), (Some([0, 3]), 3 - 2 + 2));
}

#[test]
fn sobrecarga_y_apagon() {
    let mut c = con_regla(Regla::Sobrecarga { limite: 3, dano: 55 });
    assert!(!c.resolver([&[], &[]]).unwrap().iter().any(|e| matches!(e, Evento::Descarga { .. })), "3 no supera el límite");
    assert_eq!(c.resolver([&[], &[]]).unwrap().iter().filter(|e| matches!(e, Evento::Descarga { .. })).count(), 2);
    let mut c = con_regla(Regla::Apagon { cada: 1, energia: 2 });
    c.resolver([&[], &[]]).unwrap();
    assert_eq!((c.lados[0].energia, c.lados[1].energia), (3, 3));
}

#[test]
fn la_vasija_recompone_a_sus_anicos() {
    let (cat, sala) = todo();
    let mut p = Progreso::nuevo(&sala, 1);
    p.mapa[0][0] = Nodo { tipo: Tipo::Jefe, dato: 0, sigue: vec![] };
    p.entrar(0).unwrap();
    let (mut c, _) = p.combate(&cat, &sala, 1).unwrap();
    c.lados[1].criaturas[1].vida = 0;
    c.lados[1].criaturas[0].vida = c.lados[1].criaturas[0].vida_max / 2;
    let ev = c.resolver([&[], &[]]).unwrap();
    assert!(ev.iter().any(|e| matches!(e, Evento::Recompone { criatura: 1, .. })));
    assert!(c.lados[1].criaturas[1].viva());
    let ev = c.resolver([&[], &[]]).unwrap();
    assert!(!ev.iter().any(|e| matches!(e, Evento::Grieta { .. })), "cada grieta ocurre una sola vez");
}

#[test]
fn no_deja_hacer_trampas() {
    let (cat, sala) = todo();
    let mut p = Progreso::nuevo(&sala, 1);
    assert!(p.entrar(9).is_err() && p.premio(0).is_err() && p.mejorar(Mejora::Curar).is_err());
    let mut e = p.equipo.clone();
    e[0].piezas[0] = "rayo_cabeza".into();
    assert!(p.equipar(&cat, e.clone()).is_err());
    p.piezas.push("rayo_cabeza".into());
    p.equipar(&cat, e).unwrap();
    p.entrar(0).unwrap();
    let c = p.combate(&cat, &sala, 1).unwrap().0;
    assert!(p.terminar(&cat, &c, 1).is_err(), "no se cobra un combate sin terminar");
}

#[test]
fn liquen_riego_y_polen() {
    // Sin estados negativos la jefa no se cura; con dos enfermos, el doble de la cura.
    let mut c = con_regla(Regla::Liquen { cada: 9, cura: 35 });
    c.lados[1].criaturas[0].vida -= 200;
    let antes = c.lados[1].criaturas[0].vida;
    c.resolver([&[], &[]]).unwrap();
    assert_eq!(c.lados[1].criaturas[0].vida, antes);
    for i in 0..2 { c.lados[0].criaturas[i].estados[Estado::Empapado as usize] = 3; }
    c.resolver([&[], &[]]).unwrap();
    assert_eq!(c.lados[1].criaturas[0].vida, antes + 70);

    let mut c = con_regla(Regla::Riego { cada: 1, cura: 40 });
    for l in 0..2 { c.lados[l].criaturas[2].vida = 100; }
    let ev = c.resolver([&[], &[]]).unwrap();
    assert_eq!(ev.iter().filter(|e| matches!(e, Evento::Cura { criatura: 2, cantidad: 40, .. })).count(), 2);

    let mut c = con_regla(Regla::Polen { cada: 1, estado: Estado::Oxidado, rondas: 2 });
    c.resolver([&[], &[]]).unwrap();
    assert!((0..2).all(|l| c.lados[l].criaturas[0].tiene(Estado::Oxidado)));
}

#[test]
fn viento_veleta_y_rafaga() {
    let mut c = con_regla(Regla::Viento { cada: 1 });
    let orden = |c: &mut Combate| {
        for l in 0..2 { c.lados[l].energia = 10; }
        // Una carta por criatura, para que salgan todas en el orden.
        let plan = |l: usize, c: &Combate| (0..3).filter_map(|i| c.lados[l].mano.iter().find(|k| k.criatura == i).map(|k| k.id)).collect::<Vec<_>>();
        let (a, b) = (plan(0, c), plan(1, c));
        let v: Vec<_> = c.lados.iter().map(|l| [0, 1, 2].map(|i| l.criaturas[i].velocidad())).collect();
        let ev = c.resolver([&a, &b]).unwrap();
        let Evento::Orden { turnos } = &ev[1] else { panic!() };
        turnos.iter().map(|&(l, i)| v[l][i]).collect::<Vec<_>>()
    };
    assert_eq!(c.vista(0).viento, Some(false));
    assert!(orden(&mut c).windows(2).all(|w| w[0] >= w[1]));
    assert_eq!(c.vista(0).viento, Some(true));
    assert!(orden(&mut c).windows(2).all(|w| w[0] <= w[1]), "con viento en contra empiezan los lentos");

    let soplo = |ev: Vec<Evento>| ev.into_iter().find_map(|e| if let Evento::Soplo { criatura, .. } = e { Some(criatura) } else { None });
    let mut c = con_regla(Regla::Veleta { dano: 35 });
    assert_eq!(soplo(c.resolver([&[], &[]]).unwrap()), Some(0), "sin viento en contra, a Terrón, el más lento");

    let mut c = con_regla(Regla::Rafaga { limite: 5 });
    c.resolver([&[], &[]]).unwrap();
    assert_eq!(c.lados[0].mano.len(), 5 + 3);
}

#[test]
fn la_marea_cambia_quien_va_delante() {
    let mut c = con_regla(Regla::Marea { cada: 1 });
    assert_eq!(c.elegir_blanco(0, Apunta::Frente), Some(0));
    c.resolver([&[], &[]]).unwrap();
    assert_eq!((c.vista(0).frente, c.elegir_blanco(0, Apunta::Frente), c.elegir_blanco(0, Apunta::Retaguardia)), ([1, 1], Some(1), Some(0)));
    // Se salta a los caídos y, si solo queda uno, se queda delante.
    c.lados[0].criaturas[2].vida = 0;
    c.resolver([&[], &[]]).unwrap();
    assert_eq!(c.vista(0).frente, [0, 2]);
    c.lados[0].criaturas[1].vida = 0;
    c.resolver([&[], &[]]).unwrap();
    assert_eq!(c.vista(0).frente[0], 0);
}

#[test]
fn la_calma_da_escudo_hasta_un_critico() {
    let (cat, salas) = todas();
    let mut p = Progreso::nuevo(&salas[0], 1);
    p.entrar(0).unwrap();
    let mut rotas = 0;
    for s in 0..60 {
        let mut c = p.combate(&cat, &salas[0], s).unwrap().0.con_reglas(vec![Regla::Calma { escudo: 80 }]);
        assert_eq!(c.vista(0).calma, Some(true));
        let plan: Vec<u32> = c.lados[0].mano.iter().filter(|k| c.lados[0].carta(k).coste == 1).take(3).map(|k| k.id).collect();
        let ev = c.resolver([&plan, &[]]).unwrap();
        assert!(ev.iter().any(|e| matches!(e, Evento::Escudo { lado: 1, criatura: 0, cantidad } if *cantidad >= 80)));
        let rota = ev.iter().any(|e| matches!(e, Evento::RompeCalma { .. }));
        assert_eq!(c.vista(0).calma, Some(!rota));
        if rota {
            rotas += 1;
            let ev = c.resolver([&[], &[]]).unwrap();
            assert!(!ev.iter().any(|e| matches!(e, Evento::Escudo { lado: 1, criatura: 0, cantidad } if *cantidad >= 80)));
            assert_eq!(c.vista(0).calma, Some(true), "la calma vuelve");
        }
    }
    assert!(rotas > 0);
}

#[test]
fn nudos_y_telar_cuentan_combos_distintos() {
    let mut c = con_regla(Regla::Nudos { combos: 2, cura: 50 });
    c.lados[1].criaturas[0].vida -= 100;
    let antes = c.lados[1].criaturas[0].vida;
    c.resolver([&[], &[]]).unwrap();
    // La Semilla o el riego propio no intervienen: solo la cura del nudo.
    assert!(c.lados[1].criaturas[0].vida >= antes + 50);
    assert!(c.lados[0].criaturas.iter().any(|k| k.tiene(Estado::Enredado)));
    let mut c = con_regla(Regla::Telar { dano: 20 });
    assert!(!c.resolver([&[], &[]]).unwrap().iter().any(|e| matches!(e, Evento::Hilos { .. })), "sin combos no hay hilos");
}

#[test]
fn los_finales_dependen_de_lo_vivido() {
    let (cat, salas) = todas();
    let ultima = salas.last().unwrap();
    let mut p = Progreso::nuevo(&salas[0], 1);
    p.sala = salas.len() - 1;
    p.pendiente = Some(Pendiente::Final);
    assert!(p.clone().decidir(&cat, ultima, 1, 1).is_err() && p.clone().decidir(&cat, ultima, 2, 1).is_err());
    assert!(p.clone().decidir(&cat, ultima, 0, 1).is_ok(), "siempre hay un final posible");
    p.decisiones.push("raiz_aceptada".into());
    p.decidir(&cat, ultima, 1, 1).unwrap();
    assert!(p.superada && p.finales == ["final_raiz"]);
    // Lo que se exige o se recuerda tiene que poder ocurrir en una sala anterior o en la misma.
    let mut posibles: Vec<String> = vec![];
    for s in &salas {
        assert!(s.ecos.iter().all(|(d, _)| posibles.contains(d)), "eco imposible en {}", s.nombre);
        for o in s.eventos.iter().chain([&s.final_]).flat_map(|e| &e.opciones) {
            posibles.extend(o.efectos.iter().filter_map(|e| if let Consecuencia::Decision(d) = e { Some(d.clone()) } else { None }));
        }
        assert!(s.final_.opciones.iter().flat_map(|o| &o.requiere).all(|d| posibles.contains(d)));
    }
}

#[test]
fn los_premios_se_cobran_una_vez_y_en_partidas_antiguas() {
    let (cat, salas) = todas();
    let mut p = Progreso::nuevo(&salas[0], 1);
    p.cobrar_premios();
    assert!(p.premios.is_empty());
    // Una partida anterior a los premios, ya en la tercera sala.
    p.sala = 2;
    p.cobrar_premios();
    p.cobrar_premios();
    assert_eq!(p.premios, ["porcelana", "laton"]);
    p.sala = 5;
    p.pendiente = Some(Pendiente::Final);
    p.decidir(&cat, &salas[5], 0, 1).unwrap();
    assert_eq!(p.premios.len(), 7);
    assert!(p.premios.iter().any(|x| x == "hilo_de_oro"));
    // El acabado viaja con la criatura y no toca las reglas.
    let mut d = p.equipo[0].clone();
    let normal = cat.construir(&d).unwrap();
    d.skin = "vitral".into();
    let v = cat.construir(&d).unwrap();
    assert!(v.skin == "vitral" && v.vida_max == normal.vida_max && v.velocidad() == normal.velocidad());
}

/// Viaje de Retales jugado por un bot. Devuelve si lo termina.
fn viaje(cat: &Catalogo, salas: &[Sala], s: u64) -> bool {
    let mut rng = Rng::new(s);
    let sala = sala_retales(salas, s);
    let mut p = Progreso::nuevo_retales(cat, salas, s);
    while !p.superada {
        p = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert!(p.valido(cat, &sala));
        match p.pendiente.clone() {
            None => { let o = p.opciones(); p.entrar(o[rng.hasta(o.len())]).unwrap() }
            Some(Pendiente::Combate) => { let c = pelear(&p, cat, &sala, Dificultad::Maestra, &mut rng); p.terminar(cat, &c, rng.siguiente()).unwrap(); }
            Some(Pendiente::Premio(v)) => { assert!(v[0].starts_with("retal:")); p.premio(0).unwrap() }
            Some(Pendiente::Taller) => p.mejorar(Mejora::Reforzar(0)).unwrap(),
            Some(Pendiente::Evento | Pendiente::Final) => { p.decidir(cat, &sala, 0, rng.siguiente()).unwrap(); }
            Some(Pendiente::Perdido) => { assert_eq!(p.derrotas, HILOS); assert!(p.opciones().is_empty()); return false }
        }
    }
    assert_eq!(p.premios, ["retales"]);
    assert!(p.decisiones.is_empty() && p.bajar(salas, 1).is_err());
    true
}

#[test]
fn retales_se_puede_ganar_y_perder() {
    let (cat, salas) = todas();
    let g = (0..100).filter(|&s| viaje(&cat, &salas, s)).count();
    println!("Retales: {g}% de viajes completados");
    assert!((35..=85).contains(&g), "{g}%");
}

#[test]
fn los_retales_mejoran_lo_que_dicen() {
    let (cat, salas) = todas();
    let sala = sala_retales(&salas, 4);
    let mut p = Progreso::nuevo_retales(&cat, &salas, 4);
    p.entrar(0).unwrap();
    let antes = p.combate(&cat, &sala, 1).unwrap().0;
    p.retales = Some(RETALES.iter().map(|r| r.id.to_string()).collect());
    let c = p.combate(&cat, &sala, 1).unwrap().0;
    let (a, d) = (&antes.lados[0], &c.lados[0]);
    assert_eq!(d.energia, a.energia + 1);
    for (x, y) in a.criaturas.iter().zip(&d.criaturas) {
        assert_eq!((y.vida_max, y.vida), (x.vida_max + 45, x.vida_max + 45));
        assert_eq!(y.cartas[2].escudo, x.cartas[2].escudo + 25);
        for h in [0, 1, 3] { assert_eq!(y.cartas[h].ataque, if x.cartas[h].ataque > 0 { x.cartas[h].ataque + 12 } else { 0 }); }
        assert!(y.tiene(Estado::Acolchado) && y.tiene(Estado::Pulido) && y.tiene(Estado::Ligero));
    }
    assert!(antes.lados[1].criaturas.iter().zip(&c.lados[1].criaturas).all(|(x, y)| x.vida_max == y.vida_max), "el rival no cambia");
}

#[test]
#[ignore = "tarda minutos: cargo test --release -- --ignored nivel_diez"]
fn el_nivel_diez_se_puede_ganar_eligiendo_equipo() {
    // Con las piezas iniciales es casi imposible; cambiando de piezas, no.
    let (cat, salas) = todas();
    let mut rng = Rng::new(9);
    for (k, sala) in salas.iter().enumerate() {
        let mut p = Progreso::nuevo(sala, 9);
        p.nivel = 10;
        p.extra = [k as u32 * 60; 3];
        p.mapa[0][0] = Nodo { tipo: Tipo::Jefe, dato: 0, sigue: vec![0] };
        p.entrar(0).unwrap();
        let mut gana = |p: &Progreso, n: usize| (0..n).filter(|_| pelear(p, &cat, sala, Dificultad::Maestra, &mut rng).resultado == Some(Resultado::Gana(0))).count();
        let mut mejor = (gana(&p, 20), p.equipo.clone());
        for s in 0..40 {
            p.equipo = remiendos_sim::equipo_aleatorio(&cat, &mut Rng::new(s));
            let g = gana(&p, 20);
            if g > mejor.0 { mejor = (g, p.equipo.clone()) }
        }
        // Se mide aparte para que no sea solo suerte.
        p.equipo = mejor.1;
        let g = gana(&p, 40) * 100 / 40;
        println!("Nivel 10, {}: {g}%", sala.jefe.nombre);
        assert!(g >= 5, "{} es un muro: {g}%", sala.jefe.nombre);
    }
}

#[test]
fn el_acabado_medianoche_pide_nivel_cinco() {
    let (_, salas) = todas();
    for (nivel, hay) in [(4, false), (5, true)] {
        let mut p = Progreso::nuevo(&salas[0], 1);
        (p.sala, p.superada, p.nivel) = (5, true, nivel);
        p.cobrar_premios();
        assert_eq!(p.premios.iter().any(|x| x == "medianoche"), hay);
    }
}

#[test]
fn cada_nivel_anade_su_regla() {
    let (cat, salas) = todas();
    let con = |nivel| { let mut p = Progreso::nuevo(&salas[0], 1); p.nivel = nivel; p.mapa[0][0] = Nodo { tipo: Tipo::Jefe, dato: 0, sigue: vec![] }; p.entrar(0).unwrap(); p.combate(&cat, &salas[0], 1).unwrap() };
    let vida = |n| con(n).0.lados[1].criaturas[0].vida_max;
    assert!(vida(0) < vida(1) && vida(1) == vida(6) && vida(6) < vida(7) && vida(7) < vida(8) && vida(8) == vida(10));
    let energia = |nivel, tipo| { let mut p = Progreso::nuevo(&salas[0], 1); p.nivel = nivel; p.mapa[0][0] = Nodo { tipo, dato: 0, sigue: vec![] }; p.entrar(0).unwrap(); p.combate(&cat, &salas[0], 1).unwrap().0.lados[1].energia };
    assert_eq!((energia(4, Tipo::Combate), energia(5, Tipo::Combate), energia(5, Tipo::Jefe)), (3, 4, 3));
    assert_eq!((con(9).1, con(10).1), (Dificultad::Maestra, Dificultad::Relojera));
    let refuerzo = |nivel| { let mut p = Progreso::nuevo(&salas[0], 1); p.nivel = nivel; p.pendiente = Some(Pendiente::Taller); p.mejorar(Mejora::Reforzar(0)).unwrap(); p.extra[0] };
    assert_eq!((refuerzo(3), refuerzo(4)), (60, 40));
}

#[test]
#[ignore = "solo mide: cargo test -- --ignored --nocapture victorias_por_nivel"]
fn victorias_por_nivel() {
    let (cat, salas) = todas();
    let mut rng = Rng::new(5);
    for nivel in [0, 3, 5, 8, 10] {
        let mut linea = format!("nivel {nivel:>2}:");
        for (k, sala) in salas.iter().enumerate() {
            let mut p = Progreso::nuevo(sala, 1);
            p.nivel = nivel;
            p.extra = [k as u32 * 60; 3];
            for (tipo, dato) in [(Tipo::Combate, 8), (Tipo::Jefe, 0)] {
                p.mapa[0][0] = Nodo { tipo, dato, sigue: vec![0] };
                p.camino = vec![0];
                p.pendiente = Some(Pendiente::Combate);
                let g = (0..40).filter(|_| pelear(&p, &cat, sala, Dificultad::Maestra, &mut rng).resultado == Some(Resultado::Gana(0))).count();
                linea += &format!(" {}%", g * 100 / 40);
            }
            linea += " |";
        }
        println!("{linea}");
    }
}

#[test]
fn se_puede_jugar_con_dinosaurios_propios() {
    let (cat, salas) = todas();
    let mut p = Progreso::nuevo(&salas[0], 1);
    let d = remiendos_sim::equipo_aleatorio(&cat, &mut Rng::new(4))[0].clone();
    assert!(p.traer(&cat, 0, d.clone()).is_err());
    p.con_propios();
    p.traer(&cat, 0, d.clone()).unwrap();
    assert!(p.equipo[0].piezas == d.piezas && p.valido(&cat, &salas[0]) && p.traer(&cat, 3, d).is_err());
    let e = p.equipo.clone();
    p.equipar(&cat, e).unwrap();
}

/// Equipos de puros al azar, sin cambiar nunca de dinosaurios: el peor caso no puede quedarse atascado.
#[test]
fn la_campana_se_acaba_con_puros_de_la_granja() {
    let (cat, salas) = todas();
    let mut suma = vec![0; salas.len()];
    let mut peor = 0;
    for s in 0..40 {
        let mut rng = Rng::new(s);
        let mut p = Progreso::nuevo(&salas[0], s);
        p.con_propios();
        let mut m = Material::TODOS.to_vec();
        rng.barajar(&mut m);
        for i in 0..3 {
            let piezas = Hueco::TODOS.map(|h| { let v: Vec<_> = cat.cartas.iter().filter(|c| c.material == m[i] && c.hueco == h).collect(); v[rng.hasta(v.len())].id.clone() });
            let n: Vec<_> = cat.nucleos.iter().filter(|c| c.material == m[i]).collect();
            let nucleo = n[rng.hasta(n.len())].id.clone();
            p.traer(&cat, i, Diseno { nombre: "Puro".into(), cuerpo: m[i], piezas, nucleo, skin: String::new() }).unwrap();
        }
        for (k, sala) in salas.iter().enumerate() {
            if k > 0 { p.bajar(&salas, rng.siguiente()).unwrap(); }
            let r = completar(&mut p, &cat, sala, &mut rng);
            suma[k] += r[0];
            peor = peor.max(r[0]);
        }
    }
    println!("derrotas por sala: {:?}, peor {peor}", suma.iter().map(|x| *x as f32 / 40.0).collect::<Vec<_>>());
    assert!(peor < 30, "un equipo perdió {peor} veces en una sala");
}
