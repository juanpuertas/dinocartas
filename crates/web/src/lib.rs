//! El juego dentro del navegador. Sin dependencias de JavaScript: la página copia un texto JSON en la memoria,
//! llama a `orden` y lee otro. Ver ui/src/puente-obrero.js.
use remiendos_puente::{Disco, Juego};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// La partida en memoria. Lo que cambia se devuelve con cada respuesta para que la página lo guarde.
#[derive(Default)]
struct Dentro { datos: BTreeMap<String, String>, cambios: BTreeMap<String, String>, ms: u64 }
struct Memoria(Arc<Mutex<Dentro>>);
impl Disco for Memoria {
    fn leer(&self, nombre: &str) -> Option<Vec<u8>> { self.0.lock().unwrap().datos.get(nombre).map(|t| t.clone().into_bytes()) }
    fn escribir(&self, nombre: &str, datos: &[u8]) -> Result<(), String> {
        let t = String::from_utf8(datos.to_vec()).map_err(|e| e.to_string())?;
        let mut d = self.0.lock().unwrap();
        d.cambios.insert(nombre.into(), t.clone());
        d.datos.insert(nombre.into(), t);
        Ok(())
    }
    fn apartar(&self, nombre: &str) {
        let mut d = self.0.lock().unwrap();
        if let Some(t) = d.datos.remove(nombre) { d.cambios.insert(format!("no-valida.{nombre}"), t); }
    }
    fn ahora(&self) -> Duration { Duration::from_millis(self.0.lock().unwrap().ms) }
}

static JUEGO: OnceLock<(Juego, Arc<Mutex<Dentro>>)> = OnceLock::new();

/// Sitio para que la página escriba `n` bytes.
#[no_mangle]
pub extern "C" fn reservar(n: usize) -> *mut u8 { Box::into_raw(vec![0u8; n].into_boxed_slice()) as *mut u8 }

/// # Safety
/// `p` y `n` deben venir de `reservar`; el bloque queda consumido.
#[no_mangle]
pub unsafe extern "C" fn soltar(p: *mut u8, n: usize) { drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n))) }

/// Entra `{nombre, args, ms}` (la primera vez, también `datos`: la partida guardada). Sale `{bien | mal, cambios}`,
/// como longitud en 4 bytes y texto; la página lo libera con `soltar`.
/// # Safety
/// `p` y `n` deben venir de `reservar`; el bloque queda consumido.
#[no_mangle]
pub unsafe extern "C" fn orden(p: *mut u8, n: usize) -> *mut u8 {
    let entra = Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n));
    let sale = atender(&entra).to_string();
    let mut b = (sale.len() as u32).to_le_bytes().to_vec();
    b.extend(sale.as_bytes());
    Box::into_raw(b.into_boxed_slice()) as *mut u8
}

fn atender(entra: &[u8]) -> Value {
    let v: Value = match serde_json::from_slice(entra) { Ok(v) => v, Err(e) => return json!({ "mal": e.to_string() }) };
    let (juego, dentro) = JUEGO.get_or_init(|| {
        let datos = serde_json::from_value(v["datos"].clone()).unwrap_or_default();
        let d = Arc::new(Mutex::new(Dentro { datos, ..Default::default() }));
        (Juego::nuevo(Box::new(Memoria(d.clone()))), d)
    });
    dentro.lock().unwrap().ms = v["ms"].as_u64().unwrap_or(0);
    let r = juego.orden(v["nombre"].as_str().unwrap_or(""), &v["args"]);
    let cambios = std::mem::take(&mut dentro.lock().unwrap().cambios);
    match r { Ok(bien) => json!({ "bien": bien, "cambios": cambios }), Err(mal) => json!({ "mal": mal, "cambios": cambios }) }
}
