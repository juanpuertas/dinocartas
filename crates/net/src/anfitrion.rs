use crate::buscar::{anunciar, SalaVista};
use crate::mensajes::*;
use crate::{azar, recortar, Aviso, Emitir, PUERTO};
use remiendos_core::{Catalogo, Combate, Criatura};
use remiendos_sim::{montar, Equipo};
use std::io::BufReader;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct Interior {
    emitir: Emitir,
    cat: Arc<Catalogo>,
    nombre: String,
    limite: u32,
    ficha: u64,
    equipos: [Option<[Criatura; 3]>; 2],
    combate: Option<Combate>,
    planes: [Option<Vec<u32>>; 2],
    revancha: [bool; 2],
    conexion: Option<TcpStream>,
    /// Sube con cada conexión aceptada: los hilos de una anterior se dan por jubilados.
    generacion: u32,
    cerrada: bool,
}

impl Interior {
    fn al_invitado(&self, m: DeAnfitrion) {
        // Si falla el envío, el hilo de lectura detectará la caída.
        if let Some(c) = &self.conexion {
            let _ = enviar(c, &m);
        }
    }

    fn empezar(&mut self) {
        let equipos = self.equipos.clone().map(|e| e.expect("faltan jugadores"));
        self.combate = Some(Combate::new(equipos, azar()));
        self.planes = [None, None];
        self.revancha = [false; 2];
    }

    fn vista(&self, lado: usize) -> remiendos_core::Vista {
        self.combate.as_ref().expect("no hay combate").vista(lado)
    }

    fn anunciar_inicio(&self, rival: &str) {
        self.al_invitado(DeAnfitrion::Inicio { ficha: self.ficha, rival: self.nombre.clone(), limite: self.limite, vista: self.vista(1) });
        (self.emitir)(Aviso::Inicio { vista: self.vista(0), rival: rival.into(), limite: self.limite });
    }

    fn plan(&mut self, lado: usize, cartas: Vec<u32>) -> Result<(), String> {
        let c = self.combate.as_mut().ok_or("La partida no ha empezado")?;
        if self.planes[lado].is_some() {
            return Err("Ya has confirmado esta ronda".into());
        }
        c.validar(lado, &cartas).map_err(|e| format!("{e:?}"))?;
        self.planes[lado] = Some(cartas);
        if let [Some(a), Some(b)] = &self.planes {
            let eventos = c.resolver([a, b]).map_err(|e| format!("{e:?}"))?;
            self.planes = [None, None];
            self.al_invitado(DeAnfitrion::Ronda { eventos: eventos.clone(), vista: self.vista(1) });
            (self.emitir)(Aviso::Ronda { eventos, vista: self.vista(0) });
        } else if lado == 0 {
            self.al_invitado(DeAnfitrion::RivalListo);
        } else {
            (self.emitir)(Aviso::RivalListo);
        }
        Ok(())
    }

    fn pedir_revancha(&mut self, lado: usize, rival: &str) {
        if self.combate.as_ref().map_or(true, |c| c.resultado.is_none()) {
            return;
        }
        self.revancha[lado] = true;
        if self.revancha == [true; 2] {
            self.empezar();
            self.anunciar_inicio(rival);
        } else if lado == 0 {
            self.al_invitado(DeAnfitrion::RivalRevancha);
        } else {
            (self.emitir)(Aviso::RivalRevancha);
        }
    }

    fn cerrar(&mut self) {
        self.cerrada = true;
        self.al_invitado(DeAnfitrion::Adios);
        if let Some(c) = self.conexion.take() {
            let _ = c.shutdown(Shutdown::Write);
        }
    }
}

pub struct Sala {
    interior: Arc<Mutex<Interior>>,
    rival: Arc<Mutex<String>>,
    fin: Arc<AtomicBool>,
    pub direccion: String,
    pub puerto: u16,
}

impl Sala {
    pub fn abrir(cat: Arc<Catalogo>, nombre: &str, equipo: &Equipo, limite: u32, emitir: Emitir) -> Result<Self, String> {
        let mio = montar(&cat, equipo)?;
        let oyente = TcpListener::bind(("0.0.0.0", PUERTO))
            .or_else(|_| TcpListener::bind("0.0.0.0:0"))
            .and_then(|o| o.set_nonblocking(true).map(|_| o))
            .map_err(|e| format!("No se pudo abrir la sala: {e}"))?;
        let puerto = oyente.local_addr().map_err(|e| e.to_string())?.port();
        let nombre = recortar(nombre);
        let interior = Arc::new(Mutex::new(Interior {
            emitir, cat, limite,
            nombre: nombre.clone(),
            ficha: azar(),
            equipos: [Some(mio), None],
            combate: None,
            planes: [None, None],
            revancha: [false; 2],
            conexion: None,
            generacion: 0,
            cerrada: false,
        }));
        let sala = Self {
            interior: interior.clone(),
            rival: Arc::default(),
            fin: Arc::default(),
            direccion: direcciones(puerto),
            puerto,
        };
        // Deja de anunciarse en cuanto entra alguien.
        let ocupada = Arc::new(AtomicBool::new(false));
        anunciar(SalaVista { id: format!("{:x}", azar()), nombre, puerto, direccion: String::new() }, ocupada.clone());
        let (fin, rival) = (sala.fin.clone(), sala.rival.clone());
        std::thread::spawn(move || {
            while !fin.load(Ordering::Relaxed) {
                match oyente.accept() {
                    Ok((s, _)) => {
                        let (i, r, o) = (interior.clone(), rival.clone(), ocupada.clone());
                        std::thread::spawn(move || atender(s, i, r, o));
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(100)),
                }
            }
            ocupada.store(true, Ordering::Relaxed);
        });
        Ok(sala)
    }

    pub fn plan(&self, cartas: Vec<u32>) -> Result<(), String> {
        self.interior.lock().unwrap().plan(0, cartas)
    }
    pub fn revancha(&self) {
        let rival = self.rival.lock().unwrap().clone();
        self.interior.lock().unwrap().pedir_revancha(0, &rival);
    }
    /// Corta la conexión como si fallara la red. Solo para pruebas.
    #[doc(hidden)]
    pub fn cortar(&self) {
        if let Some(c) = &self.interior.lock().unwrap().conexion {
            let _ = c.shutdown(Shutdown::Both);
        }
    }
}

impl Drop for Sala {
    fn drop(&mut self) {
        self.fin.store(true, Ordering::Relaxed);
        self.interior.lock().unwrap().cerrar();
    }
}

fn atender(s: TcpStream, interior: Arc<Mutex<Interior>>, rival: Arc<Mutex<String>>, ocupada: Arc<AtomicBool>) {
    let Ok(copia) = preparar(&s).and_then(|_| s.try_clone()) else { return };
    let mut r = BufReader::new(copia);
    let Ok(DeInvitado::Hola(hola)) = leer(&mut r) else { return };
    let nombre = recortar(&hola.nombre);

    let generacion = {
        let mut i = interior.lock().unwrap();
        let rechazar = |motivo: &str| { let _ = enviar(&s, &DeAnfitrion::Rechazo { motivo: motivo.into() }); };
        if i.cerrada {
            return rechazar("La sala se ha cerrado");
        }
        if hola.huella != remiendos_content::huella() {
            return rechazar("Tenéis versiones distintas del juego");
        }
        if let Some(f) = hola.ficha {
            if f != i.ficha || i.combate.is_none() {
                return rechazar("Esa partida ya no existe");
            }
            if let Some(vieja) = i.conexion.replace(s) {
                let _ = vieja.shutdown(Shutdown::Both);
            }
            i.generacion += 1;
            i.al_invitado(DeAnfitrion::Reanuda { vista: i.vista(1), enviado: i.planes[1].is_some() });
            if i.planes[0].is_some() {
                i.al_invitado(DeAnfitrion::RivalListo);
            }
            (i.emitir)(Aviso::RivalVuelve);
        } else {
            if i.equipos[1].is_some() {
                return rechazar("La sala está llena");
            }
            let mut equipo = hola.equipo;
            equipo.iter_mut().for_each(|d| d.nombre = recortar(&d.nombre));
            match montar(&i.cat, &equipo) {
                Ok(e) => i.equipos[1] = Some(e),
                Err(e) => return rechazar(&e),
            }
            ocupada.store(true, Ordering::Relaxed);
            *rival.lock().unwrap() = nombre.clone();
            i.conexion = Some(s);
            i.generacion += 1;
            i.empezar();
            i.anunciar_inicio(&nombre);
        }
        i.generacion
    };

    let vigilada = interior.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(LATIDO);
        let i = vigilada.lock().unwrap();
        if i.cerrada || i.generacion != generacion || i.conexion.is_none() {
            return;
        }
        i.al_invitado(DeAnfitrion::Latido);
    });

    loop {
        let m = leer::<DeInvitado>(&mut r);
        let mut i = interior.lock().unwrap();
        if i.cerrada || i.generacion != generacion {
            return;
        }
        match m {
            Ok(DeInvitado::Plan { ronda, cartas }) => {
                // Un plan de otra ronda es un eco de antes de una reconexión.
                if i.combate.as_ref().is_some_and(|c| c.ronda == ronda) {
                    if let Err(error) = i.plan(1, cartas) {
                        i.al_invitado(DeAnfitrion::PlanRechazado { error });
                    }
                }
            }
            Ok(DeInvitado::Revancha) => i.pedir_revancha(1, &nombre),
            Ok(DeInvitado::Latido | DeInvitado::Hola(_)) => {}
            Ok(DeInvitado::Adios) => {
                i.cerrada = true;
                i.conexion = None;
                return (i.emitir)(Aviso::Cerrada { motivo: format!("{nombre} ha salido de la partida") });
            }
            Err(_) => {
                i.conexion = None;
                return (i.emitir)(Aviso::RivalCaido);
            }
        }
    }
}

/// Direcciones por las que pueden entrar los demás, la más probable primero.
fn direcciones(puerto: u16) -> String {
    let mut ips = crate::ips_locales();
    // Las que acaban en .1 suelen ser redes virtuales (Docker, máquinas virtuales): solo si no hay otra.
    if ips.iter().any(|ip| ip.octets()[3] != 1) { ips.retain(|ip| ip.octets()[3] != 1); }
    if ips.is_empty() { ips.push(std::net::Ipv4Addr::LOCALHOST); }
    ips.iter().take(2).map(|ip| format!("{ip}:{puerto}")).collect::<Vec<_>>().join(" o ")
}
