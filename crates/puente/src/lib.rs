//! Todo lo que la interfaz puede pedirle al juego. Vale para la app (src-tauri) y para el navegador (crates/web).
use remiendos_ai::{decidir, Dificultad};
use remiendos_campana::{sala_retales, salas, Encuentro, Mejora, Progreso, Retal, Sala as SalaCampana, Suceso, NIVELES, RETALES};
use remiendos_core::*;
use remiendos_granja::{Accion, Estado, Granja, Hecho, Modo};
use remiendos_sim::{combate, equipo_aleatorio, lote, montar, Equipo, Repeticion, Resumen};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use std::borrow::Cow;
use std::sync::{Arc, Mutex};
use std::time::Duration;

impl Juego {
    pub fn nuevo(disco: Box<dyn Disco>) -> Self {
        let cat = remiendos_content::catalogo().expect("contenido de data/ no válido");
        Self { salas: salas(&cat).expect("campaña no válida"), progreso: Default::default(), granja: Mutex::default(), cat: Arc::new(cat), partida: Mutex::default(), disco }
    }
    /// Recompensa por una pelea en red, que se juega fuera de aquí.
    pub fn premiar_red(&self, ganada: bool) { premiar(self, Modo::Red, ganada) }
    /// Única puerta: el nombre de la orden y sus datos.
    pub fn orden(&self, nombre: &str, args: &Value) -> Result<Value, String> {
        let j = self;
        match nombre {
            "catalogo" => json(catalogo(j)),
            "equipo_al_azar" => json(equipo_al_azar(j, a(args, "semilla")?)),
            "nueva_partida" => json(nueva_partida(j, a(args, "equipo")?, a(args, "rival")?, a(args, "dificultad")?, a(args, "semilla")?)?),
            "jugar" => json(jugar(j, a(args, "plan")?)?),
            "simular" => json(simular(j, a(args, "equipos")?, a(args, "bots")?, a(args, "semilla")?)?),
            "simular_lote" => json(simular_lote(j, a(args, "equipos")?, a(args, "bots")?, a(args, "partidas")?, a(args, "semilla")?)?),
            "turno_de" => json(turno_de(j, a(args, "lado")?)?),
            "jugar_local" => json(jugar_local(j, a(args, "planes")?)?),
            "campana_ayuda" => json(campana_ayuda()),
            "campana_estado" => json(campana_estado(j, a(args, "retales")?)?),
            "campana_nueva" => json(campana_nueva(j, a(args, "retales")?, a(args, "propios")?, a(args, "nivel")?, a(args, "semilla")?)?),
            "campana_entrar" => json(campana_entrar(j, a(args, "retales")?, a(args, "columna")?)?),
            "campana_combatir" => json(campana_combatir(j, a(args, "retales")?, a(args, "semilla")?)?),
            "campana_terminar" => json(campana_terminar(j, a(args, "semilla")?)?),
            "campana_premio" => json(campana_premio(j, a(args, "retales")?, a(args, "indice")?)?),
            "campana_mejorar" => json(campana_mejorar(j, a(args, "retales")?, a(args, "mejora")?)?),
            "campana_decidir" => json(campana_decidir(j, a(args, "retales")?, a(args, "indice")?, a(args, "semilla")?)?),
            "campana_bajar" => json(campana_bajar(j, a(args, "semilla")?)?),
            "campana_equipar" => json(campana_equipar(j, a(args, "retales")?, a(args, "equipo")?)?),
            "granja" => json(granja(j, a(args, "accion")?)?),
            "granja_pareja" => json(granja_pareja(j, a(args, "padre")?, a(args, "madre")?)),
            "campana_traer" => json(campana_traer(j, a(args, "retales")?, a(args, "hueco")?, a(args, "id")?)?),
            _ => Err(format!("Orden desconocida: {nombre}")),
        }
    }
}
fn a<T: DeserializeOwned>(args: &Value, clave: &str) -> Result<T, String> {
    serde_json::from_value(args.get(clave).cloned().unwrap_or(Value::Null)).map_err(|e| format!("{clave}: {e}"))
}
fn json(x: impl Serialize) -> Result<Value, String> { serde_json::to_value(x).map_err(|e| e.to_string()) }

/// `campana`: si es de campaña (`Some(false)`) o del Modo Retales (`Some(true)`).
struct Partida { campana: Option<bool>, combate: Combate, bot: Option<Dificultad>, rng: Rng }
/// Dónde se guarda la partida y qué hora es: un fichero en la app, el almacén del navegador en la web.
pub trait Disco: Send + Sync {
    fn leer(&self, nombre: &str) -> Option<Vec<u8>>;
    /// O se guarda entero o no se guarda.
    fn escribir(&self, nombre: &str, datos: &[u8]) -> Result<(), String>;
    /// Quita de en medio una partida que no se entiende, sin borrarla.
    fn apartar(&self, nombre: &str);
    /// Tiempo desde 1970.
    fn ahora(&self) -> Duration;
}

pub struct Juego { salas: Vec<SalaCampana>, /// El de la campaña y el del Modo Retales.
    progreso: [Mutex<Option<Progreso>>; 2], granja: Mutex<Option<Granja>>, pub cat: Arc<Catalogo>, partida: Mutex<Option<Partida>>, disco: Box<dyn Disco> }

#[derive(Serialize)]
struct Ronda { eventos: Vec<Evento>, vista: Vista }

/// Un tipo de dinosaurio, con lo que la interfaz enseña de él.
#[derive(Serialize)]
struct Tipo { nombre: Material, atributos: Atributos, fuerte: Vec<Material>, debil: Vec<Material> }
#[derive(Serialize)]
struct CatalogoVista { #[serde(flatten)] piezas: Catalogo, tipos: [Tipo; 6], barras: Vec<u32>, estados: Vec<EstadoVista> }
/// Un estado de combate, en el orden del motor.
#[derive(Serialize)]
struct EstadoVista { nombre: remiendos_core::Estado, explica: &'static str, negativo: bool }

fn catalogo(j: &Juego) -> CatalogoVista {
    let tipos = Material::TODOS.map(|m| Tipo {
        nombre: m, atributos: m.atributos(),
        fuerte: Material::TODOS.into_iter().filter(|&o| m.fuerte_contra(o)).collect(),
        debil: Material::TODOS.into_iter().filter(|&o| o.fuerte_contra(m)).collect(),
    });
    CatalogoVista { piezas: (*j.cat).clone(), tipos, barras: (0..150).map(barras_por_moral).collect(), estados: remiendos_core::Estado::TODOS.map(|e| EstadoVista { nombre: e, explica: e.explica(), negativo: e.es_negativo() }).into() }
}

fn equipo_al_azar(j: &Juego, semilla: u32) -> Equipo {
    equipo_aleatorio(&j.cat, &mut Rng::new(semilla as u64))
}

fn nueva_partida(j: &Juego, equipo: Equipo, rival: Equipo, dificultad: Option<Dificultad>, semilla: u32) -> Result<Vista, String> {
    let combate = Combate::new([montar(&j.cat, &equipo)?, montar(&j.cat, &rival)?], semilla as u64);
    let vista = combate.vista(0);
    *j.partida.lock().unwrap() = Some(Partida { campana: None, combate, bot: dificultad, rng: Rng::new(semilla as u64 ^ 0xB07) });
    Ok(vista)
}

fn jugar(j: &Juego, plan: Vec<u32>) -> Result<Ronda, String> {
    let mut p = j.partida.lock().unwrap();
    let p = p.as_mut().ok_or("No hay ninguna partida en curso")?;
    // Se valida antes para que un plan erróneo no haga pensar (ni avanzar) al bot.
    p.combate.validar(0, &plan).map_err(|e| format!("{e:?}"))?;
    let nivel = p.bot.ok_or("Esta partida no es contra un bot")?;
    let bot = decidir(&p.combate, 1, nivel, &mut p.rng);
    let eventos = p.combate.resolver([&plan, &bot]).map_err(|e| format!("{e:?}"))?;
    if let Some(r) = p.combate.resultado { premiar(j, if p.campana.is_some() { Modo::Campana } else { Modo::Bot(nivel as u32) }, r == Resultado::Gana(0)) }
    Ok(Ronda { eventos, vista: p.combate.vista(0) })
}

/// Mismo PC: lo que ve cada jugador cuando le toca planificar.
fn turno_de(j: &Juego, lado: usize) -> Result<Vista, String> {
    let p = j.partida.lock().unwrap();
    Ok(p.as_ref().ok_or("No hay ninguna partida en curso")?.combate.vista(lado.min(1)))
}

fn jugar_local(j: &Juego, planes: [Vec<u32>; 2]) -> Result<Ronda, String> {
    let mut p = j.partida.lock().unwrap();
    let c = &mut p.as_mut().ok_or("No hay ninguna partida en curso")?.combate;
    let eventos = c.resolver([&planes[0], &planes[1]]).map_err(|e| format!("{e:?}"))?;
    if c.resultado.is_some() { premiar(j, Modo::Local, true) }
    Ok(Ronda { eventos, vista: c.vista(0) })
}

#[derive(Serialize)]
struct EstadoCampana { sala: String, numero: usize, material: Material, cierre: String, siguiente: Option<String>, intro: Vec<String>, progreso: Progreso, opciones: Vec<usize>, encuentro: Option<Encuentro>, suceso: Option<Suceso> }

/// La sala en la que está un progreso: escrita, o generada en el Modo Retales.
fn sala_de<'a>(j: &'a Juego, p: &Progreso) -> Option<Cow<'a, SalaCampana>> {
    if p.retales.is_some() { return Some(Cow::Owned(sala_retales(&j.salas, p.semilla))) }
    j.salas.get(p.sala).map(Cow::Borrowed)
}

impl EstadoCampana {
    fn de(j: &Juego, p: &Progreso) -> Self {
        let s = &*sala_de(j, p).expect("el progreso ya está comprobado");
        let siguiente = j.salas.get(p.sala + 1).filter(|_| p.retales.is_none()).map(|x| x.nombre.clone());
        Self { sala: s.nombre.clone(), numero: p.sala + 1, material: s.material, cierre: s.cierre.clone(), siguiente, intro: p.intro(s), progreso: p.clone(), opciones: p.opciones(), encuentro: p.encuentro(s).cloned(), suceso: p.suceso(s).cloned() }
    }
}

fn nombre_de(retales: bool) -> &'static str { if retales { "retales.json" } else { "campana.json" } }

fn guardar(j: &Juego, nombre: &str, p: &impl Serialize) -> Result<(), String> {
    j.disco.escribir(nombre, &serde_json::to_vec(p).map_err(|e| e.to_string())?)
}

/// Cambia el progreso y lo guarda. Si algo falla, no queda a medias.
fn avanzar<T>(j: &Juego, retales: bool, f: impl FnOnce(&mut Progreso) -> Result<T, String>) -> Result<(T, EstadoCampana), String> {
    let mut g = j.progreso[retales as usize].lock().unwrap();
    let mut p = g.clone().ok_or("No hay ninguna campaña empezada")?;
    let r = f(&mut p)?;
    guardar(j, nombre_de(retales), &p)?;
    let e = EstadoCampana::de(j, &p);
    *g = Some(p);
    Ok((r, e))
}

#[derive(Serialize)]
struct Ayuda { niveles: [&'static str; 10], retales: [Retal; 10] }

fn campana_ayuda() -> Ayuda { Ayuda { niveles: NIVELES, retales: RETALES } }

fn campana_estado(j: &Juego, retales: bool) -> Result<Option<EstadoCampana>, String> {
    let mut g = j.progreso[retales as usize].lock().unwrap();
    if g.is_none() {
        if let Some(b) = j.disco.leer(nombre_de(retales)) {
            match serde_json::from_slice::<Progreso>(&b) {
                Ok(mut p) if p.retales.is_some() == retales && sala_de(j, &p).is_some_and(|s| p.valido(&j.cat, &s)) => { p.cobrar_premios(); *g = Some(p) }
                // No se borra: se aparta por si se puede recuperar.
                _ => j.disco.apartar(nombre_de(retales)),
            }
        }
    }
    Ok(g.as_ref().map(|p| EstadoCampana::de(j, p)))
}

fn campana_nueva(j: &Juego, retales: bool, propios: bool, nivel: u32, semilla: u32) -> Result<EstadoCampana, String> {
    let mut p = if retales { Progreso::nuevo_retales(&j.cat, &j.salas, semilla as u64) } else { Progreso::nuevo(&j.salas[0], semilla as u64) };
    if propios {
        p.con_propios();
        let (equipo, _) = en_granja(j, |g| g.equipo())?;
        for (i, d) in equipo.into_iter().enumerate() { p.traer(&j.cat, i, d)?; }
    }
    // En Retales las derrotas cuentan: los niveles altos lo harían imposible.
    p.nivel = if retales { 0 } else { nivel.min(NIVELES.len() as u32) };
    if let Some(antes) = j.progreso[retales as usize].lock().unwrap().as_ref() { p.finales = antes.finales.clone(); p.premios = antes.premios.clone(); }
    guardar(j, nombre_de(retales), &p)?;
    let e = EstadoCampana::de(j, &p);
    *j.progreso[retales as usize].lock().unwrap() = Some(p);
    Ok(e)
}

fn campana_entrar(j: &Juego, retales: bool, columna: usize) -> Result<EstadoCampana, String> {
    avanzar(j, retales, |p| p.entrar(columna)).map(|r| r.1)
}

fn campana_combatir(j: &Juego, retales: bool, semilla: u32) -> Result<Vista, String> {
    // Se suelta el progreso antes de coger la partida: `campana_terminar` los coge al revés.
    let p = j.progreso[retales as usize].lock().unwrap().clone().ok_or("No hay ninguna campaña empezada")?;
    let (combate, bot) = p.combate(&j.cat, &*sala_de(j, &p).ok_or("Sala desconocida")?, semilla as u64)?;
    let vista = combate.vista(0);
    *j.partida.lock().unwrap() = Some(Partida { campana: Some(retales), combate, bot: Some(bot), rng: Rng::new(semilla as u64 ^ 0xB07) });
    Ok(vista)
}

fn campana_terminar(j: &Juego, semilla: u32) -> Result<(bool, EstadoCampana), String> {
    let mut g = j.partida.lock().unwrap();
    let p = g.as_ref().filter(|p| p.campana.is_some()).ok_or("No hay ningún combate de campaña")?;
    let r = avanzar(j, p.campana == Some(true), |x| x.terminar(&j.cat, &p.combate, semilla as u64))?;
    *g = None; // un combate solo se cobra una vez
    Ok(r)
}

fn campana_premio(j: &Juego, retales: bool, indice: usize) -> Result<EstadoCampana, String> {
    avanzar(j, retales, |p| p.premio(indice)).map(|r| r.1)
}

fn campana_mejorar(j: &Juego, retales: bool, mejora: Mejora) -> Result<EstadoCampana, String> {
    avanzar(j, retales, |p| p.mejorar(mejora)).map(|r| r.1)
}

fn campana_decidir(j: &Juego, retales: bool, indice: usize, semilla: u32) -> Result<(String, EstadoCampana), String> {
    avanzar(j, retales, |p| { let s = sala_de(j, p).ok_or("Sala desconocida")?; p.decidir(&j.cat, &s, indice, semilla as u64) })
}

fn campana_bajar(j: &Juego, semilla: u32) -> Result<EstadoCampana, String> {
    avanzar(j, false, |p| p.bajar(&j.salas, semilla as u64)).map(|r| r.1)
}

fn campana_equipar(j: &Juego, retales: bool, equipo: Equipo) -> Result<EstadoCampana, String> {
    avanzar(j, retales, |p| p.equipar(&j.cat, equipo)).map(|r| r.1)
}

const GRANJA: &str = "granja.json";

/// Carga la granja (o la crea), la cambia y la guarda. Si algo falla, no queda a medias.
fn en_granja<T>(j: &Juego, f: impl FnOnce(&mut Granja) -> Result<T, String>) -> Result<(T, Granja), String> {
    let mut g = j.granja.lock().unwrap();
    let mut n = match &*g {
        Some(n) => n.clone(),
        None => {
            let leida = j.disco.leer(GRANJA).map(|b| serde_json::from_slice::<Granja>(&b).ok().filter(|n| n.valida(&j.cat)));
            // Una granja que no se entiende no se borra: se aparta por si se puede recuperar.
            if let Some(None) = leida { j.disco.apartar(GRANJA) }
            let mut n = leida.flatten().unwrap_or_else(|| Granja::nueva(j.disco.ahora().as_nanos() as u64));
            n.completar();
            n
        }
    };
    let r = f(&mut n)?;
    guardar(j, GRANJA, &n)?;
    *g = Some(n.clone());
    Ok((r, n))
}

/// Un fallo al guardar no debe estropear el combate.
fn premiar(j: &Juego, modo: Modo, ganada: bool) {
    if let Err(e) = en_granja(j, |g| { g.avanzar(j.disco.ahora().as_secs()); g.pelea(modo, ganada); Ok(()) }) { eprintln!("{e}") }
}

#[derive(Serialize)]
struct Respuesta { estado: Estado, hecho: Hecho }

/// Única puerta a la granja: aplica una acción y devuelve cómo queda.
fn granja(j: &Juego, accion: Accion) -> Result<Respuesta, String> {
    let premios: Vec<String> = j.progreso.iter().flat_map(|p| p.lock().unwrap().as_ref().map_or(vec![], |p| p.premios.clone())).collect();
    let (hecho, g) = en_granja(j, |g| g.hacer(&j.cat, &premios, j.disco.ahora().as_secs(), accion))?;
    Ok(Respuesta { estado: g.estado(), hecho })
}

/// Por qué no puede criar una pareja, o nada si puede.
fn granja_pareja(j: &Juego, padre: u32, madre: u32) -> Option<String> {
    j.granja.lock().unwrap().as_ref()?.puede_criar(padre, madre).err()
}

/// Cambia un dinosaurio de la aventura por otro de la granja.
fn campana_traer(j: &Juego, retales: bool, hueco: usize, id: u32) -> Result<EstadoCampana, String> {
    let (d, _) = en_granja(j, |g| g.dinos.iter().find(|d| d.id == id && d.adulto()).map(|d| d.diseno()).ok_or("Ese dinosaurio no puede ir.".into()))?;
    avanzar(j, retales, |p| p.traer(&j.cat, hueco, d)).map(|r| r.1)
}

fn simular(j: &Juego, equipos: [Equipo; 2], bots: [Dificultad; 2], semilla: u32) -> Result<Repeticion, String> {
    combate(&j.cat, [&equipos[0], &equipos[1]], bots, semilla as u64)
}

fn simular_lote(j: &Juego, equipos: [Equipo; 2], bots: [Dificultad; 2], partidas: u32, semilla: u32) -> Result<Resumen, String> {
    lote(&j.cat, [Some(&equipos[0]), Some(&equipos[1])], bots, partidas.clamp(1, 1000), semilla as u64)
}
