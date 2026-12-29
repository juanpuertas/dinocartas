use remiendos_ai::{decidir, Dificultad};
use remiendos_core::*;
use remiendos_sim::*;

fn cat() -> Catalogo { remiendos_content::catalogo().unwrap() }

fn puro(m: Material) -> Diseno {
    let s = format!("{m:?}").to_lowercase();
    Diseno { nombre: s.clone(), cuerpo: m, piezas: ["cabeza", "manos", "lomo", "cola"].map(|h| format!("{s}_{h}")), nucleo: format!("nucleo_{s}"), skin: String::new() }
}
fn equipo(m: Material) -> Equipo { [puro(m), puro(m), puro(m)] }
fn duelo(a: Material, b: Material, semilla: u64) -> Combate {
    let c = cat();
    Combate::new([montar(&c, &equipo(a)).unwrap(), montar(&c, &equipo(b)).unwrap()], semilla)
}
/// Busca una semilla en la que la mano inicial permita jugar `huecos` con la criatura 0.
fn con_mano(a: Material, b: Material, huecos: &[Hueco]) -> (Combate, Vec<u32>) {
    for s in 0..5000 {
        let c = duelo(a, b, s);
        let ids: Vec<u32> = huecos.iter()
            .filter_map(|h| c.lados[0].mano.iter().find(|k| k.criatura == 0 && k.hueco == *h as usize).map(|k| k.id))
            .collect();
        if ids.len() == huecos.len() && c.validar(0, &ids).is_ok() { return (c, ids); }
    }
    panic!("ninguna semilla sirve");
}

#[test]
fn rueda_equilibrada() {
    for a in Material::TODOS {
        let v: Vec<_> = Material::TODOS.iter().map(|b| a.ventaja(*b, 40, 40)).collect();
        assert_eq!((v.iter().filter(|x| **x == 116).count(), v.iter().filter(|x| **x == 84).count()), (2, 2));
        // Más skill, más ventaja: para el que pega y para el que aguanta.
        for b in Material::TODOS {
            assert!(a.ventaja(b, 60, 40) >= a.ventaja(b, 40, 40) && a.ventaja(b, 40, 60) <= a.ventaja(b, 40, 40));
        }
        let t = a.atributos();
        assert_eq!(t.vida + t.velocidad + t.skill + t.moral, 160);
    }
}

#[test]
fn inicio_y_siguiente_ronda() {
    let mut c = duelo(Material::Tierra, Material::Insecto, 1);
    assert_eq!((c.lados[0].mano.len(), c.lados[0].energia), (6, 3));
    c.resolver([&[], &[]]).unwrap();
    assert_eq!((c.ronda, c.lados[0].mano.len(), c.lados[0].energia), (2, 9, 5));
    c.resolver([&[], &[]]).unwrap();
    assert_eq!(c.lados[0].mano.len(), MAX_MANO);
}

#[test]
fn dano_exacto_con_ventaja_y_afinidad() {
    // Puño de Adobe: 95 x 115% x 110% = 119 (178 con crítico).
    let (mut c, ids) = con_mano(Material::Tierra, Material::Rayo, &[Hueco::Manos]);
    // Valor fijo: la prueba es de la fórmula, no del equilibrio de la carta.
    let k = std::sync::Arc::make_mut(&mut c.lados[0].criaturas[0].cartas[Hueco::Manos as usize]);
    (k.ataque, k.apunta) = (95, Apunta::Frente);
    let ev = c.resolver([&ids, &[]]).unwrap();
    let golpe = ev.iter().find_map(|e| match e { Evento::Golpe { dano, critico, ventaja, .. } => Some((*dano, *critico, *ventaja)), _ => None }).unwrap();
    assert_eq!(golpe, (if golpe.1 { 178 } else { 119 }, golpe.1, 115));
    assert_eq!(c.lados[1].criaturas[0].vida, 440 - golpe.0);
}

#[test]
fn obra_maestra_y_puntada() {
    let (mut c, ids) = con_mano(Material::Agua, Material::Tierra, &Hueco::TODOS);
    let ev = c.resolver([&ids, &[]]).unwrap();
    for x in [Combo::ObraMaestra, Combo::Puntada] {
        assert!(ev.iter().any(|e| matches!(e, Evento::Combo { combo, .. } if *combo == x)), "falta {x:?}");
    }
}

#[test]
fn costura_da_escudo_a_las_dos() {
    let c0 = (0..500).map(|s| duelo(Material::Insecto, Material::Tierra, s)).find(|c| (0..2).all(|i| c.lados[0].mano.iter().any(|k| k.criatura == i))).unwrap();
    let mut c = c0;
    let ids: Vec<_> = (0..2).map(|i| c.lados[0].mano.iter().find(|k| k.criatura == i).unwrap().id).collect();
    let ev = c.resolver([&ids, &[]]).unwrap();
    assert_eq!(ev.iter().filter(|e| matches!(e, Evento::Combo { combo: Combo::Costura, .. })).count(), 2);
}

#[test]
fn plan_invalido_no_cambia_nada() {
    let mut c = duelo(Material::Rayo, Material::Aire, 3);
    let id = c.lados[0].mano[0].id;
    let antes = format!("{c:?}");
    assert_eq!(c.resolver([&[id, id], &[]]), Err(ErrorPlan::Repetida));
    assert_eq!(c.resolver([&[99], &[]]), Err(ErrorPlan::CartaAjena));
    c.lados[0].energia = 0;
    let cara = c.lados[0].mano.iter().find(|k| c.lados[0].carta(k).coste > 0).unwrap().id;
    assert_eq!(c.resolver([&[cara], &[]]), Err(ErrorPlan::SinEnergia));
    c.lados[0].energia = 3;
    assert_eq!(antes, format!("{c:?}"));
}

#[test]
fn enredado_bloquea_manos_y_provocar_atrae() {
    let (mut c, ids) = con_mano(Material::Insecto, Material::Tierra, &[Hueco::Manos]);
    c.lados[0].criaturas[0].estados[Estado::Enredado as usize] = 1;
    assert_eq!(c.validar(0, &ids), Err(ErrorPlan::Bloqueada));
    c.lados[1].criaturas[2].estados[Estado::Provocar as usize] = 1;
    assert_eq!(c.elegir_blanco(1, Apunta::Frente), Some(2));
}

#[test]
fn sin_jugar_termina_en_empate_por_desgaste() {
    let mut c = duelo(Material::Aire, Material::Aire, 9);
    while c.resultado.is_none() { c.resolver([&[], &[]]).unwrap(); }
    assert_eq!(c.resultado, Some(Resultado::Empate));
}

#[test]
fn misma_semilla_misma_partida() {
    let cat = cat();
    let (a, b) = (equipo(Material::Planta), equipo(Material::Agua));
    let jugar = |s| combate(&cat, [&a, &b], [Dificultad::Maestra; 2], s).unwrap().eventos;
    assert_eq!(jugar(42), jugar(42));
    assert_ne!(jugar(42), jugar(43));
}

#[test]
fn el_bot_no_usa_la_mano_rival() {
    // Dos estados que solo difieren en lo oculto deben producir la misma cantidad de información visible.
    let c = duelo(Material::Insecto, Material::Rayo, 5);
    let m = c.imaginar(0, 77);
    assert_eq!(c.lados[0].mano, m.lados[0].mano);
    assert_eq!(c.lados[1].mano.len(), m.lados[1].mano.len());
    assert_ne!(c.lados[1].mano, m.lados[1].mano);
    assert_eq!(decidir(&c, 0, Dificultad::Oficial, &mut Rng::new(1)), decidir(&m, 0, Dificultad::Oficial, &mut Rng::new(1)));
}

#[test]
fn cada_dificultad_supera_a_la_anterior() {
    let cat = cat();
    for p in Dificultad::TODAS.windows(2) {
        let r = lote(&cat, [None, None], [p[1], p[0]], 300, 11).unwrap();
        assert!(r.victorias[0] > r.victorias[1], "{:?} no gana a {:?}: {:?}", p[1], p[0], r.victorias);
    }
}

#[test]
fn diez_mil_partidas_sin_fallos() {
    let r = lote(&cat(), [None, None], [Dificultad::Oficial, Dificultad::Aprendiz], 10_000, 1).unwrap();
    assert_eq!(r.victorias[0] + r.victorias[1] + r.empates, 10_000);
    assert!(r.rondas_max < 30);
}

/// Equipo de Tierra contra un rival cuya criatura 0 lleva el núcleo indicado.
fn contra_nucleo(nucleo: &str, vida_rival: u32) -> (Combate, Vec<u32>, Vec<Evento>) {
    let (c, ids) = con_mano(Material::Tierra, Material::Planta, &[Hueco::Manos]);
    let mut c = c;
    std::sync::Arc::make_mut(&mut c.lados[0].criaturas[0].cartas[Hueco::Manos as usize]).apunta = Apunta::Frente;
    let n = cat().nucleos.iter().find(|n| n.id == nucleo).unwrap().clone();
    c.lados[1].criaturas[0].nucleo = n;
    c.lados[1].criaturas[0].vida = vida_rival;
    let ev = c.resolver([&ids, &[]]).unwrap();
    (c, ids, ev)
}

#[test]
fn espinas_hieren_a_quien_golpea() {
    let (c, _, ev) = contra_nucleo("nucleo_insecto_2", 480);
    assert!(!ev.iter().any(|e| matches!(e, Evento::Espinas { .. })));
    assert_eq!(c.lados[0].criaturas[0].vida, c.lados[0].criaturas[0].vida_max);
    let (c, _, _) = contra_nucleo("nucleo_insecto_3", 480);
    assert!(c.lados[0].criaturas[0].vida < c.lados[0].criaturas[0].vida_max);
}

#[test]
fn herencia_da_energia_al_caer() {
    let (c, _, _) = contra_nucleo("nucleo_aire_4", 1);
    assert!(!c.lados[1].criaturas[0].viva());
    assert!(c.lados[1].energia > 5, "3 iniciales + 2 de la ronda + herencia");
}

#[test]
fn cada_carta_y_nucleo_se_puede_jugar() {
    // Cada pieza entra al menos una vez en un combate completo entre bots que anticipan.
    let cat = cat();
    for v in 0..36 {
        let e: Equipo = std::array::from_fn(|i| {
            let m = Material::TODOS[(v + i) % 6];
            Diseno {
                nombre: "x".into(),
                cuerpo: m,
                piezas: Hueco::TODOS.map(|h| cat.cartas.iter().filter(|c| c.hueco == h).cycle().nth(v + i).unwrap().id.clone()),
                nucleo: cat.nucleos[(v + i) % 24].id.clone(), skin: String::new(),
            }
        });
        combate(&cat, [&e, &e], [Dificultad::Maestra; 2], v as u64).unwrap();
    }
}

/// Equipo del jugador 0 con las piezas dadas, contra Tierra; toda la mano disponible y energía de sobra.
fn mesa(m: Material, piezas: [&str; 4]) -> Combate {
    let cat = cat();
    let mut d = puro(m);
    d.piezas = piezas.map(String::from);
    let e = std::array::from_fn(|_| cat.construir(&d).unwrap());
    let r = std::array::from_fn(|_| cat.construir(&puro(Material::Tierra)).unwrap());
    let mut c = Combate::new([e, r], 7);
    for l in 0..2 {
        c.lados[l].energia = 5;
        c.lados[l].mano = (0..12).map(|n| Copia { id: n as u32, criatura: n / 4, hueco: n % 4 }).collect();
    }
    c
}
const AIRE: [&str; 4] = ["aire_cabeza_3", "aire_manos_4", "aire_lomo", "aire_cola_2"];

/// Mesa sin azar ni ventajas: cuerpos de Agua con cartas de Aire contra Tierra, sin núcleos que molesten ni críticos.
/// Las cartas propias pegan 100 y las rivales 60; ninguna tiene escudo ni efectos.
fn banco() -> Combate {
    let mut c = mesa(Material::Agua, AIRE);
    let n = cat().nucleos.iter().find(|n| n.id == "nucleo_tierra_2").unwrap().clone();
    for l in 0..2 {
        for k in &mut c.lados[l].criaturas {
            k.nucleo = n.clone();
            k.estados[Estado::Maldito as usize] = 1;
            for h in 0..4 {
                let m = k.cartas[h].material;
                *std::sync::Arc::make_mut(&mut k.cartas[h]) = Carta {
                    id: format!("{l}{h}"), nombre: format!("{l}{h}"), material: if l == 1 { Material::Agua } else { m }, hueco: Hueco::TODOS[h], accion: Accion::Cuerpo,
                    coste: 0, ataque: if l == 0 { 100 } else { 60 }, escudo: 0, apunta: Apunta::Frente, familia: String::new(), efectos: vec![], texto: String::new(),
                };
            }
        }
    }
    c
}
/// Cambia una carta: la `h` de la criatura `i` del lado `l`.
fn carta(c: &mut Combate, l: usize, i: usize, h: usize) -> &mut Carta { std::sync::Arc::make_mut(&mut c.lados[l].criaturas[i].cartas[h]) }
fn pon(c: &mut Combate, h: usize, e: Vec<Efecto>) { carta(c, 0, 0, h).efectos = e }
/// (rival golpeado, vida quitada, bloqueado, crítico) de cada golpe que da el lado 0.
fn golpes(ev: &[Evento]) -> Vec<(usize, u32, u32, bool)> {
    ev.iter().filter_map(|e| if let Evento::Golpe { lado: 1, criatura, dano, bloqueado, critico, .. } = e { Some((*criatura, *dano, *bloqueado, *critico)) } else { None }).collect()
}
fn estado(c: &mut Combate, l: usize, i: usize, e: Estado, n: u8) { c.lados[l].criaturas[i].estados[e as usize] = n }
use Efecto as E;
use Estado as S;

#[test]
fn las_condiciones_de_combo_cadena_y_familia() {
    let prueba = |cond: Condicion, plan: &[u32], prepara: &dyn Fn(&mut Combate)| {
        let mut c = banco();
        pon(&mut c, 0, vec![E::MasDanoSi(cond, 50)]);
        prepara(&mut c);
        golpes(&c.resolver([plan, &[]]).unwrap())[0].1 == 150
    };
    let nada = |_: &mut Combate| {};
    assert!(!prueba(Condicion::Combo(1), &[0], &nada) && prueba(Condicion::Combo(1), &[0, 1], &nada));
    assert!(!prueba(Condicion::Combo(2), &[0, 1], &nada) && prueba(Condicion::Combo(2), &[0, 1, 2], &nada));
    // La cadena la hace un aliado, no otra carta propia.
    assert!(!prueba(Condicion::Cadena, &[0, 1], &nada) && prueba(Condicion::Cadena, &[0, 5], &nada));
    let planta = |c: &mut Combate| carta(c, 0, 0, 1).material = Material::Planta;
    assert!(!prueba(Condicion::ComboDe(Material::Planta), &[0, 1], &nada) && prueba(Condicion::ComboDe(Material::Planta), &[0, 1], &planta));
    let familia = |c: &mut Combate| for (i, h) in [(0, 0), (1, 1)] { carta(c, 0, i, h).familia = "Embestida".into() };
    assert!(!prueba(Condicion::CadenaFamilia, &[0], &familia) && prueba(Condicion::CadenaFamilia, &[0, 5], &familia));
    assert!(!prueba(Condicion::ComboFamilia, &[0, 5], &familia));
    assert!(prueba(Condicion::ActuaPrimero, &[0], &nada) && prueba(Condicion::ActuaUltimo, &[0], &nada));
    assert!(!prueba(Condicion::TrasRonda(4), &[0], &nada) && prueba(Condicion::TrasRonda(4), &[0], &|c| c.ronda = 5));
    assert!(prueba(Condicion::BlancoInactivo, &[0], &nada) && prueba(Condicion::BlancoMasRapido, &[0], &|c| estado(c, 0, 0, S::Empapado, 1)));
    assert!(prueba(Condicion::YoHerido, &[0], &|c| c.lados[0].criaturas[0].vida = 100));
}

#[test]
fn elige_blanco_segun_la_carta() {
    let a_quien = |apunta: Apunta, prepara: &dyn Fn(&mut Combate)| {
        let mut c = banco();
        carta(&mut c, 0, 0, 0).apunta = apunta;
        prepara(&mut c);
        golpes(&c.resolver([&[0], &[]]).unwrap())[0].0
    };
    let nada = |_: &mut Combate| {};
    assert_eq!([Apunta::Frente, Apunta::Segundo, Apunta::Retaguardia].map(|a| a_quien(a, &nada)), [0, 1, 2]);
    assert_eq!(a_quien(Apunta::MasRapido, &|c| estado(c, 1, 2, S::Ligero, 1)), 2);
    assert_eq!(a_quien(Apunta::De(Material::Aire), &|c| c.lados[1].criaturas[1].cuerpo = Material::Aire), 1);
    assert_eq!(a_quien(Apunta::De(Material::Aire), &nada), 0, "si no hay, al de delante");
    assert_eq!(a_quien(Apunta::SinLastStand, &|c| (c.lados[1].criaturas[0].vida, c.lados[1].criaturas[0].barras) = (0, 3)), 1);
    assert_eq!(a_quien(Apunta::Frente, &|c| estado(c, 1, 0, S::Apestado, 1)), 1);
    assert_eq!(a_quien(Apunta::Segundo, &|c| estado(c, 1, 0, S::Provocar, 1)), 0, "Provocar manda");
    // Con condición: solo cambia de blanco si se cumple.
    let con = |vida| {
        let mut c = banco();
        pon(&mut c, 0, vec![E::ApuntaSi(Condicion::YoHerido, Apunta::Retaguardia)]);
        c.lados[0].criaturas[0].vida = vida;
        golpes(&c.resolver([&[0], &[]]).unwrap())[0].0
    };
    assert_eq!([con(400), con(100)], [0, 2]);
    // Tronco Impermeable: las cartas de ese elemento van a otro mientras lo haya.
    let mut c = banco();
    carta(&mut c, 1, 0, 0).efectos = vec![E::EsquivaCartasDe(Material::Aire)];
    assert_eq!(golpes(&c.resolver([&[0], &[0]]).unwrap())[0].0, 1);
}

#[test]
fn varios_golpes_criticos_y_marcas() {
    let mut c = banco();
    pon(&mut c, 0, vec![E::Golpes(3)]);
    assert_eq!(golpes(&c.resolver([&[0], &[]]).unwrap()).len(), 3);
    // 250 % en crítico, y solo si está libre de Maldito.
    for (maldito, dano) in [(0, 250), (1, 100)] {
        let mut c = banco();
        estado(&mut c, 0, 0, S::Maldito, maldito);
        pon(&mut c, 0, vec![E::CriticoSeguro, E::DanoCritico(250)]);
        assert_eq!(golpes(&c.resolver([&[0], &[]]).unwrap())[0].1, dano);
    }
    let mut c = banco();
    estado(&mut c, 0, 0, S::Maldito, 0);
    estado(&mut c, 1, 0, S::Marcado, 1);
    pon(&mut c, 0, vec![E::EnergiaPorCritico(1)]);
    let ev = c.resolver([&[0], &[]]).unwrap();
    assert!(golpes(&ev)[0].3 && ev.contains(&Evento::Energia { lado: 0, cambio: 1 }) && !c.lados[1].criaturas[0].tiene(S::Marcado));
    // Refugio de Conchas lo impide.
    let mut c = banco();
    estado(&mut c, 0, 0, S::Maldito, 0);
    pon(&mut c, 0, vec![E::CriticoSeguro]);
    (carta(&mut c, 1, 0, 0).efectos, carta(&mut c, 1, 0, 0).ataque) = (vec![E::SinCriticos], 0);
    assert!(!golpes(&c.resolver([&[0], &[0]]).unwrap())[0].3);
}

#[test]
fn el_escudo_y_lo_que_lo_rompe() {
    // Rival con 80 de escudo en su carta 0; recibe un golpe de 100.
    let prueba = |efecto: Option<Efecto>, estados: &[Estado], mio: Vec<Efecto>| {
        let mut c = banco();
        let k = carta(&mut c, 1, 0, 0);
        (k.escudo, k.ataque, k.efectos) = (80, 0, efecto.into_iter().collect());
        for e in estados { estado(&mut c, 1, 0, *e, 2) }
        pon(&mut c, 0, mio);
        let ev = c.resolver([&[0], &[0]]).unwrap();
        (golpes(&ev)[0], c, ev)
    };
    assert_eq!(prueba(None, &[], vec![]).0, (0, 20, 80, false));
    assert_eq!(prueba(None, &[], vec![E::IgnoraEscudo]).0, (0, 100, 0, false));
    assert_eq!(prueba(None, &[S::Dormido], vec![]).0, (0, 100, 0, false));
    assert_eq!(prueba(None, &[S::Quebradizo], vec![]).0, (0, 60, 40, false));
    assert_eq!(prueba(Some(E::Contencion), &[], vec![]).0, (0, 0, 80, false));
    assert_eq!(prueba(Some(E::Resguardo(15)), &[], vec![]).0, (0, 5, 80, false));
    assert!(prueba(Some(E::AlRomper(Box::new(E::Estado(S::Aturdido, 1, Quien::Blanco)))), &[], vec![]).1.lados[0].criaturas[0].tiene(S::Aturdido));
    assert!(prueba(Some(E::AlRomper(Box::new(E::Energia(1)))), &[], vec![]).2.contains(&Evento::Energia { lado: 1, cambio: 1 }));
    // Reflejar cuenta el golpe entero, y solo el del tipo indicado.
    assert_eq!(prueba(Some(E::Reflejar(Accion::Cuerpo, 40)), &[], vec![]).1.lados[0].criaturas[0].vida, 400 - 40);
    assert_eq!(prueba(Some(E::Reflejar(Accion::Distancia, 50)), &[], vec![]).1.lados[0].criaturas[0].vida, 400);
    // Se cura solo la vida quitada, no lo que para el escudo.
    let mut c = prueba(None, &[], vec![]).1;
    c.lados[0].criaturas[0].vida = 100;
    c.lados[0].mano = vec![Copia { id: 0, criatura: 0, hueco: 0 }];
    pon(&mut c, 0, vec![E::CurarPorDano]);
    c.resolver([&[0], &[]]).unwrap();
    assert_eq!(c.lados[0].criaturas[0].vida, 200);
}

#[test]
fn escudos_que_crecen_al_revelar() {
    let escudos = |c: &mut Combate, plan: &[u32]| {
        let ev = c.resolver([plan, &[]]).unwrap();
        ev.iter().filter_map(|e| if let Evento::Escudo { lado: 0, criatura, cantidad } = e { Some((*criatura, *cantidad)) } else { None }).collect::<Vec<_>>()
    };
    let con = |e: Efecto| { let mut c = banco(); carta(&mut c, 0, 0, 0).escudo = 100; pon(&mut c, 0, vec![e]); c };
    assert_eq!(escudos(&mut con(E::MasEscudoSi(Condicion::Combo(1), 100)), &[0, 1]), [(0, 200)]);
    // Maldito cuenta como uno: +20 % por cada uno de los dos.
    let mut c = con(E::MasEscudoPorNegativo(20));
    estado(&mut c, 0, 0, S::Oxidado, 1);
    assert_eq!(escudos(&mut c, &[0]), [(0, 140)]);
    // Desde delante solo tiene un vecino.
    assert_eq!(escudos(&mut con(E::EscudoVecinos(15)), &[0]), [(0, 100), (1, 15)]);
}

#[test]
fn miedo_veneno_y_helado() {
    let mut c = banco();
    estado(&mut c, 0, 0, S::Asustado, 2);
    let ev = c.resolver([&[0, 1, 2], &[]]).unwrap();
    assert_eq!((ev.iter().filter(|e| matches!(e, Evento::Falla { .. })).count(), golpes(&ev).len()), (2, 1));
    // El veneno se queda y se acumula.
    let mut c = banco();
    estado(&mut c, 1, 2, S::Envenenado, 3);
    for _ in 0..2 { c.resolver([&[], &[]]).unwrap(); }
    assert_eq!(c.lados[1].criaturas[2].vida, 520 - 60);
    // Polen Tóxico: una acumulación por carta jugada.
    let mut c = banco();
    pon(&mut c, 0, vec![E::VenenoPorCarta]);
    c.resolver([&[0, 1, 2], &[]]).unwrap();
    assert_eq!(c.lados[1].criaturas[0].estados[S::Envenenado as usize], 3);
    // Con 95 de vida, un golpe de 100 deja en last stand, salvo Helado o con la carta que lo impide.
    for (helado, e, viva) in [(0, vec![], true), (2, vec![], false), (0, vec![E::SinLastStand], false), (0, vec![E::AcabarLastStand(Quien::Blanco)], false)] {
        let mut c = banco();
        c.lados[1].criaturas[0].vida = 95;
        estado(&mut c, 1, 0, S::Helado, helado);
        pon(&mut c, 0, e);
        c.resolver([&[0], &[]]).unwrap();
        assert_eq!(c.lados[1].criaturas[0].viva(), viva);
    }
}

#[test]
fn los_bloqueos_valen_para_la_ronda_siguiente() {
    for (e, bloquea) in [(S::Mareado, [true, false, false, false]), (S::Enredado, [false, true, false, false]), (S::Entumecido, [true, true, true, false]), (S::Cegado, [false, false, false, true])] {
        let mut c = banco();
        carta(&mut c, 1, 0, 3).accion = Accion::Distancia;
        pon(&mut c, 0, vec![E::Estado(e, 2, Quien::Blanco)]);
        let mano = c.lados[1].mano.clone();
        // En la ronda en curso todavía puede usarlas.
        let ev = c.resolver([&[0], &[0, 1]]).unwrap();
        assert!(!ev.iter().any(|e| matches!(e, Evento::Falla { .. })));
        c.lados[1].mano = mano.clone();
        assert_eq!([0, 1, 2, 3].map(|id| c.validar(1, &[id]) == Err(ErrorPlan::Bloqueada)), bloquea, "{e:?}");
        c.resolver([&[], &[]]).unwrap();
        c.lados[1].mano = mano;
        assert!((0..4).all(|id| c.validar(1, &[id]).is_ok()));
    }
}

#[test]
fn energia_cartas_y_limpieza() {
    let mut c = banco();
    pon(&mut c, 0, vec![E::RobarEnergia(1), E::Descartar(1)]);
    let ev = c.resolver([&[0], &[]]).unwrap();
    assert_eq!([c.lados[0].energia, c.lados[1].energia], [5 + 1 + 2, 5 - 1 + 2]);
    assert!(ev.contains(&Evento::Descarta { lado: 1, cantidad: 1 }));
    // Los estados negativos pasan al rival.
    let mut c = banco();
    estado(&mut c, 0, 0, S::Oxidado, 3);
    pon(&mut c, 0, vec![E::PasarNegativos]);
    c.resolver([&[0], &[]]).unwrap();
    assert!(c.lados[0].criaturas[0].negativos() == 0 && c.lados[1].criaturas[0].tiene(S::Oxidado));
    // Manto de Menta limpia a los de al lado, no a sí mismo.
    let mut c = banco();
    for i in 0..3 { estado(&mut c, 0, i, S::Oxidado, 5) }
    pon(&mut c, 0, vec![E::LimpiarVecinos]);
    c.resolver([&[0], &[]]).unwrap();
    assert_eq!([0, 1, 2].map(|i| c.lados[0].criaturas[i].tiene(S::Oxidado)), [true, false, true]);
}

#[test]
fn curas_y_esfuerzos() {
    let vidas = |e: Efecto, i: usize, reseco: u8| {
        let mut c = banco();
        for k in &mut c.lados[0].criaturas { k.vida = 200 }
        for j in 0..3 { estado(&mut c, 0, j, S::Reseco, reseco) }
        carta(&mut c, 0, i, 0).efectos = vec![e];
        c.resolver([&[i as u32 * 4], &[]]).unwrap();
        [0, 1, 2].map(|j| c.lados[0].criaturas[j].vida)
    };
    assert_eq!(vidas(E::Curar(120), 0, 0), [320, 200, 200]);
    assert_eq!(vidas(E::Curar(120), 0, 1), [200; 3]);
    assert_eq!(vidas(E::CurarDelante(190), 2, 0), [200, 390, 200]);
    assert_eq!(vidas(E::CurarDelante(190), 0, 0), [390, 200, 200]);
    assert_eq!(vidas(E::DanoPropio(30), 0, 0), [80, 200, 200]);
}

#[test]
fn en_last_stand_hay_cartas_mejores() {
    let mut c = banco();
    (c.lados[0].criaturas[0].vida, c.lados[0].criaturas[0].barras) = (0, 3);
    pon(&mut c, 0, vec![E::PrimeroSi(Condicion::YoEnLastStand), E::MasDanoSi(Condicion::YoEnLastStand, 100), E::Si(Condicion::YoEnLastStand, Box::new(E::AcabarLastStand(Quien::Propio)))]);
    // Aunque el rival sea mucho más rápido.
    estado(&mut c, 0, 0, S::Empapado, 1);
    let ev = c.resolver([&[0], &[0]]).unwrap();
    assert!(matches!(&ev[1], Evento::Orden { turnos } if turnos[0] == (0, 0)));
    assert!(golpes(&ev)[0].1 == 200 && !c.lados[0].criaturas[0].viva());
}

#[test]
fn acelera_dos_rondas_si_lo_golpean() {
    let mut c = banco();
    pon(&mut c, 0, vec![E::AlRecibir(vec![], Box::new(E::Estado(S::Ligero, 3, Quien::Propio)))]);
    let v = c.lados[0].criaturas[0].velocidad();
    let mut sin = c.clone();
    sin.resolver([&[0], &[]]).unwrap();
    assert_eq!(sin.lados[0].criaturas[0].velocidad(), v);
    c.resolver([&[0], &[0]]).unwrap();
    for esperada in [v * 120 / 100, v * 120 / 100, v] {
        assert_eq!(c.lados[0].criaturas[0].velocidad(), esperada);
        c.resolver([&[], &[]]).unwrap();
    }
}

#[test]
fn el_muro_roba_si_no_lo_rompen() {
    let robadas = |rival: &[u32], ataque: u32| {
        let mut c = banco();
        c.lados[0].mano.truncate(4);
        let k = carta(&mut c, 0, 0, 2);
        (k.ataque, k.escudo, k.efectos) = (0, 115, vec![E::RobarSiAguanta(1)]);
        carta(&mut c, 1, 0, 0).ataque = ataque;
        c.resolver([&[2], rival]).unwrap().iter().filter(|e| matches!(e, Evento::Roba { lado: 0, .. })).count()
    };
    assert_eq!([robadas(&[], 0), robadas(&[0], 20), robadas(&[0], 250)], [1, 1, 0]);
}

/// La criatura 0 rival, con la vida dada, recibe una carta neutra de `ataque` sin crítico posible.
fn golpear(vida: u32, barras: u32, ataque: u32) -> (Criatura, Vec<Evento>) {
    let mut c = mesa(Material::Aire, AIRE);
    let mi = &mut c.lados[0].criaturas[0];
    // Sin efectos, ni afinidad, ni ventaja: Aire contra Tierra es neutro y el cuerpo es otro.
    mi.cuerpo = Material::Agua;
    let k = std::sync::Arc::make_mut(&mut mi.cartas[0]);
    (k.ataque, k.efectos) = (ataque, vec![]);
    c.lados[1].criaturas.iter_mut().for_each(|r| r.nucleo = cat().nucleos.iter().find(|n| n.id == "nucleo_tierra_2").unwrap().clone());
    (c.lados[1].criaturas[0].vida, c.lados[1].criaturas[0].barras) = (vida, barras);
    for s in 0.. {
        // Se repite hasta que no salga crítico.
        let mut d = c.imaginar(0, s);
        let ev = d.resolver([&[0], &[]]).unwrap();
        if !ev.iter().any(|e| matches!(e, Evento::Golpe { critico: true, .. })) { return (d.lados[1].criaturas[0].clone(), ev) }
    }
    unreachable!()
}

#[test]
fn last_stand_entre_el_100_y_el_120_por_ciento() {
    assert_eq!(golpear(100, 0, 99).0.vida, 1);
    for ataque in [100, 119] {
        let (k, ev) = golpear(100, 0, ataque);
        assert!(k.last_stand() && k.barras == 3, "Tierra tiene 40 de moral: 3 barras");
        assert!(ev.iter().any(|e| matches!(e, Evento::LastStand { barras: 3, .. })));
    }
    let (k, ev) = golpear(100, 0, 120);
    assert!(!k.viva() && !ev.iter().any(|e| matches!(e, Evento::LastStand { .. })));
}

#[test]
fn un_golpe_quita_dos_barras_y_cada_carta_una() {
    assert_eq!(golpear(0, 3, 500).0.barras, 1);
    assert!(!golpear(0, 2, 5).0.viva());
    let mut c = banco();
    (c.lados[0].criaturas[0].vida, c.lados[0].criaturas[0].barras) = (0, 2);
    let ev = c.resolver([&[1, 2, 3], &[]]).unwrap();
    assert_eq!(ev.iter().filter(|e| matches!(e, Evento::Juega { .. })).count(), 2, "la tercera carta ya no sale");
    assert!(!c.lados[0].criaturas[0].viva());
}

#[test]
fn en_last_stand_no_se_cura_y_el_escudo_protege() {
    let mut c = banco();
    pon(&mut c, 0, vec![E::Curar(120)]);
    (c.lados[0].criaturas[0].vida, c.lados[0].criaturas[0].barras) = (0, 3);
    let ev = c.resolver([&[0], &[]]).unwrap();
    assert!(c.lados[0].criaturas[0].vida == 0 && !ev.iter().any(|e| matches!(e, Evento::Cura { .. })));
    let mut c = mesa(Material::Aire, AIRE);
    (c.lados[1].criaturas[0].vida, c.lados[1].criaturas[0].barras) = (0, 3);
    c.lados[1].criaturas[0].nucleo = cat().nucleos.iter().find(|n| n.id == "nucleo_tierra").unwrap().clone();
    std::sync::Arc::make_mut(&mut c.lados[0].criaturas[0].cartas[1]).ataque = 5;
    c.resolver([&[1], &[]]).unwrap();
    assert_eq!(c.lados[1].criaturas[0].barras, 3, "un golpe bloqueado no quita barras");
}

#[test]
fn la_moral_da_barras() {
    let k = |m| cat().construir(&puro(m)).unwrap();
    assert_eq!(Material::TODOS.map(|m| k(m).atributos().barras), [3, 2, 2, 1, 1, 2]);
    let mut t = k(Material::Tierra);
    t.estados[Estado::Animado as usize] = 1;
    assert_eq!((t.moral(), t.atributos().barras), (55, 4));
}
