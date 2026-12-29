use remiendos_core::{Evento, Vista};
use remiendos_sim::Equipo;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::io::{BufRead, BufReader, Error, ErrorKind, Read, Result, Write};
use std::net::TcpStream;
use std::time::Duration;

const MAXIMO: u64 = 256 * 1024;
pub const LATIDO: Duration = Duration::from_secs(4);
/// Sin noticias durante este tiempo, la conexión se da por perdida.
const SILENCIO: Duration = Duration::from_secs(12);

#[derive(Clone, Serialize, Deserialize)]
pub struct Hola { pub huella: u64, pub nombre: String, pub equipo: Equipo, pub ficha: Option<u64> }

#[derive(Serialize, Deserialize)]
pub enum DeInvitado { Hola(Hola), Plan { ronda: u32, cartas: Vec<u32> }, Revancha, Latido, Adios }

#[derive(Serialize, Deserialize)]
pub enum DeAnfitrion {
    Inicio { ficha: u64, rival: String, limite: u32, vista: Vista },
    Reanuda { vista: Vista, enviado: bool },
    Ronda { eventos: Vec<Evento>, vista: Vista },
    RivalListo,
    RivalRevancha,
    PlanRechazado { error: String },
    Rechazo { motivo: String },
    Latido,
    Adios,
}

pub fn preparar(s: &TcpStream) -> Result<()> {
    s.set_nonblocking(false)?;
    s.set_nodelay(true)?;
    s.set_read_timeout(Some(SILENCIO))?;
    s.set_write_timeout(Some(Duration::from_secs(5)))
}

pub fn enviar<T: Serialize>(mut s: &TcpStream, m: &T) -> Result<()> {
    let mut b = serde_json::to_vec(m)?;
    b.push(b'\n');
    s.write_all(&b)
}

pub fn leer<T: DeserializeOwned>(r: &mut BufReader<TcpStream>) -> Result<T> {
    let mut b = vec![];
    r.by_ref().take(MAXIMO).read_until(b'\n', &mut b)?;
    if b.last() != Some(&b'\n') {
        return Err(Error::new(ErrorKind::UnexpectedEof, "mensaje incompleto"));
    }
    Ok(serde_json::from_slice(&b)?)
}
