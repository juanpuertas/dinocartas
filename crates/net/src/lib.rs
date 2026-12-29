//! Partidas en red local. El anfitrión ejecuta las reglas; el invitado solo recibe lo que puede ver.
//! Protocolo: una línea JSON por mensaje sobre TCP. Las salas se descubren preguntando por UDP.
mod anfitrion;
mod buscar;
mod invitado;
mod mensajes;

pub use anfitrion::Sala;
pub use buscar::{buscar, SalaVista};
pub use invitado::Invitado;

use remiendos_core::{Evento, Vista};
use serde::Serialize;
use std::sync::Arc;

pub const PUERTO: u16 = 47616;
pub(crate) const PUERTO_BUSCA: u16 = 47615;

/// Todas las IP de este aparato, primero las de red doméstica. Con una VPN encendida, la ruta por defecto
/// da la dirección de la VPN, por la que nadie de casa puede entrar: por eso se miran también las demás.
pub(crate) fn ips_locales() -> Vec<std::net::Ipv4Addr> {
    use std::net::{IpAddr, ToSocketAddrs, UdpSocket};
    // `connect` en UDP no envía nada: solo elige la interfaz.
    let ruta = UdpSocket::bind("0.0.0.0:0").and_then(|s| s.connect("8.8.8.8:80").and_then(|_| s.local_addr())).ok();
    let nombre = std::env::var("COMPUTERNAME").ok().and_then(|n| (n.as_str(), 0).to_socket_addrs().ok());
    let mut ips = vec![];
    for a in ruta.into_iter().chain(nombre.into_iter().flatten()) {
        if let IpAddr::V4(ip) = a.ip() {
            if !ip.is_loopback() && !ip.is_link_local() && !ips.contains(&ip) { ips.push(ip); }
        }
    }
    ips.sort_by_key(|ip| (ip.octets()[..2] != [192, 168], !ip.is_private()));
    ips
}

/// Lo que la interfaz necesita saber. Siempre desde el punto de vista de quien lo recibe: "yo" es el lado 0.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "tipo")]
pub enum Aviso {
    Inicio { vista: Vista, rival: String, limite: u32 },
    Reanuda { vista: Vista, enviado: bool },
    Ronda { eventos: Vec<Evento>, vista: Vista },
    RivalListo,
    RivalRevancha,
    RivalCaido,
    RivalVuelve,
    Reconectando,
    PlanRechazado { error: String },
    Cerrada { motivo: String },
}

pub type Emitir = Arc<dyn Fn(Aviso) + Send + Sync>;

/// Número impredecible sin dependencias (semillas y fichas de reconexión).
pub(crate) fn azar() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new().build_hasher().finish()
}

pub(crate) fn recortar(nombre: &str) -> String {
    let n: String = nombre.trim().chars().filter(|c| !c.is_control()).take(18).collect();
    if n.is_empty() { "Sin nombre".into() } else { n }
}
