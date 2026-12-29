use crate::PUERTO_BUSCA;
use serde::{Deserialize, Serialize};
use std::io::Result;
use std::net::{Ipv4Addr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const PREGUNTA: &[u8] = b"remiendos: hay sala?";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SalaVista {
    pub id: String,
    pub nombre: String,
    pub puerto: u16,
    /// La rellena quien busca, con la IP de la que llegó la respuesta.
    #[serde(default)]
    pub direccion: String,
}

/// Pregunta a toda la red local y reúne respuestas durante segundo y medio.
pub fn buscar() -> Result<Vec<SalaVista>> {
    // Un aviso por cada red del aparato: el sistema solo usaría la principal, que con una VPN no es la de casa.
    let mut bocas = vec![];
    let mut fallo = None;
    for ip in std::iter::once(Ipv4Addr::UNSPECIFIED).chain(crate::ips_locales()) {
        let abrir = || -> Result<UdpSocket> {
            let s = UdpSocket::bind((ip, 0))?;
            s.set_broadcast(true)?;
            s.set_nonblocking(true)?;
            let todos = s.send_to(PREGUNTA, (Ipv4Addr::BROADCAST, PUERTO_BUSCA));
            let propio = ip.is_unspecified() && s.send_to(PREGUNTA, (Ipv4Addr::LOCALHOST, PUERTO_BUSCA)).is_ok();
            if !propio { todos?; }
            Ok(s)
        };
        match abrir() { Ok(s) => bocas.push(s), Err(e) => fallo = Some(e) }
    }
    if let (true, Some(e)) = (bocas.is_empty(), fallo) { return Err(e); }
    let mut salas: Vec<SalaVista> = vec![];
    let (inicio, mut b) = (Instant::now(), [0; 512]);
    while inicio.elapsed() < Duration::from_millis(1500) {
        let Some((n, de)) = bocas.iter().find_map(|s| s.recv_from(&mut b).ok()) else {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        };
        let Ok(mut v) = serde_json::from_slice::<SalaVista>(&b[..n]) else { continue };
        if salas.iter().all(|x| x.id != v.id) {
            v.nombre = crate::recortar(&v.nombre);
            v.direccion = format!("{}:{}", de.ip(), v.puerto);
            salas.push(v);
        }
    }
    Ok(salas)
}

/// Responde a las búsquedas hasta que `fin` se active. Si el puerto está ocupado (por ejemplo, por una
/// sala recién cerrada) lo reintenta; mientras tanto, se puede entrar por IP.
pub fn anunciar(sala: SalaVista, fin: Arc<AtomicBool>) {
    let respuesta = serde_json::to_vec(&sala).unwrap();
    std::thread::spawn(move || {
        let s = loop {
            if fin.load(Ordering::Relaxed) {
                return;
            }
            match UdpSocket::bind(("0.0.0.0", PUERTO_BUSCA)) {
                Ok(s) => break s,
                Err(_) => std::thread::sleep(Duration::from_millis(200)),
            }
        };
        let _ = s.set_read_timeout(Some(Duration::from_millis(300)));
        let mut b = [0; 64];
        while !fin.load(Ordering::Relaxed) {
            if let Ok((n, de)) = s.recv_from(&mut b) {
                if &b[..n] == PREGUNTA {
                    let _ = s.send_to(&respuesta, de);
                }
            }
        }
    });
}
