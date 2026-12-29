use crate::mensajes::*;
use crate::{recortar, Aviso, Emitir, PUERTO};
use remiendos_core::{Catalogo, Vista};
use remiendos_sim::{montar, Equipo};
use std::io::BufReader;
use std::net::{Shutdown, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const REINTENTAR: Duration = Duration::from_secs(60);

enum Fallo { Red(String), Rechazo(String) }

pub struct Invitado {
    salida: Arc<Mutex<Option<TcpStream>>>,
    fin: Arc<AtomicBool>,
    ronda: Arc<AtomicU32>,
}

impl Invitado {
    pub fn unirse(cat: Arc<Catalogo>, direccion: &str, nombre: &str, equipo: &Equipo, emitir: Emitir) -> Result<Self, String> {
        montar(&cat, equipo)?;
        let direccion = direccion.trim();
        let completa = if direccion.contains(':') { direccion.to_string() } else { format!("{direccion}:{PUERTO}") };
        let destino = completa.to_socket_addrs().ok().and_then(|mut d| d.find(|a| a.is_ipv4())).ok_or("Esa dirección no es válida")?;
        let mut hola = Hola { huella: remiendos_content::huella(), nombre: recortar(nombre), equipo: equipo.clone(), ficha: None };
        let (s, mut r, primero) = conectar(destino, &hola).map_err(|f| match f {
            Fallo::Red(e) => format!("No se pudo conectar: {e}"),
            Fallo::Rechazo(m) => m,
        })?;

        let yo = Self { salida: Arc::new(Mutex::new(Some(s))), fin: Arc::default(), ronda: Arc::default() };
        let (salida, fin) = (yo.salida.clone(), yo.fin.clone());
        std::thread::spawn(move || {
            while !fin.load(Ordering::Relaxed) {
                std::thread::sleep(LATIDO);
                if let Some(s) = &*salida.lock().unwrap() {
                    let _ = enviar(s, &DeInvitado::Latido);
                }
            }
        });

        let (salida, fin, ronda) = (yo.salida.clone(), yo.fin.clone(), yo.ronda.clone());
        std::thread::spawn(move || {
            let cerrar = |motivo: &str| {
                *salida.lock().unwrap() = None;
                if !fin.swap(true, Ordering::Relaxed) {
                    emitir(Aviso::Cerrada { motivo: motivo.into() });
                }
            };
            let mut pendiente = Some(primero);
            loop {
                while let Some(m) = pendiente.take().or_else(|| leer(&mut r).ok()) {
                    if fin.load(Ordering::Relaxed) {
                        return;
                    }
                    let aviso = match m {
                        DeAnfitrion::Inicio { ficha, rival, limite, vista } => {
                            hola.ficha = Some(ficha);
                            propia(&cat, vista).map(|vista| Aviso::Inicio { vista, rival: recortar(&rival), limite })
                        }
                        DeAnfitrion::Reanuda { vista, enviado } => propia(&cat, vista).map(|vista| Aviso::Reanuda { vista, enviado }),
                        DeAnfitrion::Ronda { eventos, vista } => propia(&cat, vista)
                            .map(|vista| Aviso::Ronda { eventos: eventos.into_iter().map(|e| e.voltear()).collect(), vista }),
                        DeAnfitrion::RivalListo => Some(Aviso::RivalListo),
                        DeAnfitrion::RivalRevancha => Some(Aviso::RivalRevancha),
                        DeAnfitrion::PlanRechazado { error } => Some(Aviso::PlanRechazado { error }),
                        DeAnfitrion::Rechazo { motivo } => return cerrar(&motivo),
                        DeAnfitrion::Adios => return cerrar("El anfitrión ha cerrado la sala"),
                        DeAnfitrion::Latido => continue,
                    };
                    let Some(aviso) = aviso else { return cerrar("El anfitrión ha enviado datos no válidos") };
                    if let Aviso::Inicio { vista, .. } | Aviso::Reanuda { vista, .. } | Aviso::Ronda { vista, .. } = &aviso {
                        ronda.store(vista.ronda, Ordering::Relaxed);
                    }
                    emitir(aviso);
                }
                if fin.load(Ordering::Relaxed) {
                    return;
                }
                *salida.lock().unwrap() = None;
                emitir(Aviso::Reconectando);
                let inicio = Instant::now();
                loop {
                    if fin.load(Ordering::Relaxed) {
                        return;
                    }
                    match conectar(destino, &hola) {
                        Ok((s, lector, m)) => {
                            *salida.lock().unwrap() = Some(s);
                            r = lector;
                            pendiente = Some(m);
                            break;
                        }
                        Err(Fallo::Rechazo(m)) => return cerrar(&m),
                        Err(Fallo::Red(_)) if inicio.elapsed() > REINTENTAR => return cerrar("Se perdió la conexión"),
                        Err(Fallo::Red(_)) => std::thread::sleep(Duration::from_millis(1500)),
                    }
                }
            }
        });
        Ok(yo)
    }

    fn mandar(&self, m: DeInvitado) -> Result<(), String> {
        match &*self.salida.lock().unwrap() {
            Some(s) => enviar(s, &m).map_err(|e| format!("No se pudo enviar: {e}")),
            None => Err("Sin conexión: espera a que se recupere".into()),
        }
    }
    pub fn plan(&self, cartas: Vec<u32>) -> Result<(), String> {
        self.mandar(DeInvitado::Plan { ronda: self.ronda.load(Ordering::Relaxed), cartas })
    }
    pub fn revancha(&self) -> Result<(), String> {
        self.mandar(DeInvitado::Revancha)
    }
}

impl Drop for Invitado {
    fn drop(&mut self) {
        self.fin.store(true, Ordering::Relaxed);
        let _ = self.mandar(DeInvitado::Adios);
        if let Some(s) = self.salida.lock().unwrap().take() {
            let _ = s.shutdown(Shutdown::Write);
        }
    }
}

fn conectar(destino: SocketAddr, hola: &Hola) -> Result<(TcpStream, BufReader<TcpStream>, DeAnfitrion), Fallo> {
    let red = |e: std::io::Error| Fallo::Red(e.to_string());
    let s = TcpStream::connect_timeout(&destino, Duration::from_secs(4)).map_err(red)?;
    preparar(&s).map_err(red)?;
    let mut r = BufReader::new(s.try_clone().map_err(red)?);
    enviar(&s, &DeInvitado::Hola(hola.clone())).map_err(red)?;
    match leer(&mut r).map_err(red)? {
        DeAnfitrion::Rechazo { motivo } => Err(Fallo::Rechazo(recortar_motivo(motivo))),
        m => Ok((s, r, m)),
    }
}

fn recortar_motivo(m: String) -> String { m.chars().take(120).collect() }

/// Gira la vista y cambia cada carta por la del catálogo propio: no se confía en textos ni ids ajenos.
fn propia(cat: &Catalogo, v: Vista) -> Option<Vista> {
    let mut v = v.voltear();
    for c in v.criaturas.iter_mut().flatten() {
        for k in &mut c.cartas {
            *k = cat.cartas.iter().find(|x| x.id == k.id)?.clone();
        }
        c.nucleo = cat.nucleos.iter().find(|x| x.id == c.nucleo.id)?.clone();
        c.nombre = recortar(&c.nombre);
    }
    let validas = v.lado == 0 && v.mano.iter().all(|k| k.criatura < 3 && k.hueco < 4);
    validas.then_some(v)
}
