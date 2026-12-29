use remiendos_core::*;
use remiendos_net::*;
use remiendos_sim::{equipo_aleatorio, Equipo};
use std::io::Write;
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

// Todas las pruebas usan el mismo puerto de búsqueda: van de una en una.
static TURNO: Mutex<()> = Mutex::new(());
fn turno() -> MutexGuard<'static, ()> { TURNO.lock().unwrap_or_else(|e| e.into_inner()) }

fn cat() -> Arc<Catalogo> { Arc::new(remiendos_content::catalogo().unwrap()) }
fn equipo(s: u64) -> Equipo { equipo_aleatorio(&cat(), &mut Rng::new(s)) }
fn canal() -> (Emitir, Receiver<Aviso>) {
    let (t, r) = channel();
    let t = Mutex::new(t);
    (Arc::new(move |a| { let _ = t.lock().unwrap().send(a); }), r)
}
fn sala() -> (Sala, Receiver<Aviso>) {
    let (e, r) = canal();
    (Sala::abrir(cat(), "Ana", &equipo(1), 45, e).unwrap(), r)
}
fn entrar(s: &Sala, nombre: &str) -> Result<(Invitado, Receiver<Aviso>), String> {
    let (e, r) = canal();
    Invitado::unirse(cat(), &format!("127.0.0.1:{}", s.puerto), nombre, &equipo(2), e).map(|i| (i, r))
}
fn espera<T>(r: &Receiver<Aviso>, f: impl Fn(Aviso) -> Option<T>) -> T {
    loop {
        if let Some(x) = f(r.recv_timeout(Duration::from_secs(20)).expect("no llegó el aviso")) { return x; }
    }
}
fn inicio(r: &Receiver<Aviso>) -> Vista { espera(r, |a| match a { Aviso::Inicio { vista, .. } => Some(vista), _ => None }) }
fn ronda(r: &Receiver<Aviso>) -> (Vec<Evento>, Vista) { espera(r, |a| match a { Aviso::Ronda { eventos, vista } => Some((eventos, vista)), _ => None }) }
fn plan(v: &Vista) -> Vec<u32> {
    let (mut energia, mut n, mut p) = (v.energia[0], [0; 3], vec![]);
    for k in &v.mano {
        let c = &v.criaturas[0][k.criatura];
        let carta = &c.cartas[k.hueco];
        if carta.coste <= energia && n[k.criatura] < 4 && !c.bloqueada(carta) {
            energia -= carta.coste;
            n[k.criatura] += 1;
            p.push(k.id);
        }
    }
    p
}

#[test]
fn partida_completa_y_revancha() {
    let _t = turno();
    let (s, ra) = sala();
    let (i, rb) = entrar(&s, "Beto").unwrap();
    let (mut a, mut b) = (inicio(&ra), inicio(&rb));
    while a.resultado.is_none() {
        // Cada uno se ve en el lado 0 y nadie recibe la mano ajena.
        assert_eq!((a.lado, b.lado), (0, 0));
        assert_eq!(a.criaturas[0][0].nombre, b.criaturas[1][0].nombre);
        assert_eq!((a.energia[0], a.cartas_rival), (b.energia[1], b.mano.len()));
        s.plan(plan(&a)).unwrap();
        i.plan(plan(&b)).unwrap();
        let ((ea, va), (eb, vb)) = (ronda(&ra), ronda(&rb));
        assert_eq!(ea, eb.into_iter().map(Evento::voltear).collect::<Vec<_>>());
        (a, b) = (va, vb);
    }
    match (a.resultado.unwrap(), b.resultado.unwrap()) {
        (Resultado::Gana(x), Resultado::Gana(y)) => assert_ne!(x, y),
        (x, y) => assert_eq!(x, y),
    }
    s.revancha();
    i.revancha().unwrap();
    assert_eq!((inicio(&ra).ronda, inicio(&rb).ronda), (1, 1));
}

#[test]
fn se_reconecta_y_sigue() {
    let _t = turno();
    let (s, ra) = sala();
    let (i, rb) = entrar(&s, "Beto").unwrap();
    let (a, b) = (inicio(&ra), inicio(&rb));
    i.plan(plan(&b)).unwrap();
    espera(&ra, |x| matches!(x, Aviso::RivalListo).then_some(()));
    s.cortar();
    let (v, enviado) = espera(&rb, |x| match x { Aviso::Reanuda { vista, enviado } => Some((vista, enviado)), _ => None });
    assert!(enviado, "el plan enviado antes de la caída se conserva");
    assert_eq!(v.mano, b.mano);
    espera(&ra, |x| matches!(x, Aviso::RivalVuelve).then_some(()));
    s.plan(plan(&a)).unwrap();
    assert_eq!((ronda(&ra).1.ronda, ronda(&rb).1.ronda), (2, 2));
}

#[test]
fn rechaza_al_tercero_la_basura_y_los_planes_falsos() {
    let _t = turno();
    let (s, ra) = sala();
    std::net::TcpStream::connect(("127.0.0.1", s.puerto)).unwrap().write_all(b"hola que tal\n").unwrap();
    let (i, rb) = entrar(&s, "Beto").unwrap();
    inicio(&ra);
    inicio(&rb);
    assert_eq!(entrar(&s, "Caro").err().unwrap(), "La sala está llena");
    i.plan(vec![999]).unwrap();
    assert_eq!(espera(&rb, |a| match a { Aviso::PlanRechazado { error } => Some(error), _ => None }), "CartaAjena");
}

#[test]
fn se_encuentra_y_al_salir_avisa() {
    let _t = turno();
    let (s, ra) = sala();
    // La sala de la prueba anterior puede tardar un instante en soltar el puerto de búsqueda.
    let visible = (0..3).any(|_| buscar().unwrap().iter().any(|x| x.nombre == "Ana" && x.puerto == s.puerto));
    assert!(visible, "la sala no aparece en la búsqueda");
    let (i, rb) = entrar(&s, "Beto").unwrap();
    inicio(&ra);
    drop(i);
    assert!(espera(&ra, |a| match a { Aviso::Cerrada { motivo } => Some(motivo), _ => None }).contains("Beto"));
    drop(s);
    let (s, _ra) = sala();
    let (_i, rc) = entrar(&s, "Caro").unwrap();
    inicio(&rc);
    drop(s);
    espera(&rc, |a| matches!(a, Aviso::Cerrada { .. }).then_some(()));
    drop(rb);
}
