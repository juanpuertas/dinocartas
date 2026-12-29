//! Puente entre el motor y la interfaz. Vale para el PC (main.rs) y para el móvil.
use remiendos_ai::{decidir, Dificultad};
use remiendos_campana::{sala_retales, salas, Encuentro, Mejora, Progreso, Retal, Sala as SalaCampana, Suceso, NIVELES, RETALES};
use std::borrow::Cow;
use remiendos_core::*;
use remiendos_sim::{combate, equipo_aleatorio, lote, montar, Equipo, Repeticion, Resumen};
use remiendos_granja::{Accion, Estado, Granja, Hecho, Modo};
use remiendos_net::{Aviso, Emitir, Invitado, Sala, SalaVista};
use serde::Serialize;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};

/// `campana`: si es de campaña (`Some(false)`) o del Modo Retales (`Some(true)`).
struct Partida { campana: Option<bool>, combate: Combate, bot: Option<Dificultad>, rng: Rng }
enum Enlace { Anfitrion(Sala), Invitado(Invitado) }
struct Juego { salas: Vec<SalaCampana>, /// El de la campaña y el del Modo Retales.
    progreso: [Mutex<Option<Progreso>>; 2], granja: Mutex<Option<Granja>>, cat: Arc<Catalogo>, partida: Mutex<Option<Partida>>, enlace: Mutex<Option<Enlace>> }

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

#[tauri::command]
fn catalogo(j: State<Juego>) -> CatalogoVista {
    let tipos = Material::TODOS.map(|m| Tipo {
        nombre: m, atributos: m.atributos(),
        fuerte: Material::TODOS.into_iter().filter(|&o| m.fuerte_contra(o)).collect(),
        debil: Material::TODOS.into_iter().filter(|&o| o.fuerte_contra(m)).collect(),
    });
    CatalogoVista { piezas: (*j.cat).clone(), tipos, barras: (0..150).map(barras_por_moral).collect(), estados: remiendos_core::Estado::TODOS.map(|e| EstadoVista { nombre: e, explica: e.explica(), negativo: e.es_negativo() }).into() }
}

#[tauri::command]
fn equipo_al_azar(j: State<Juego>, semilla: u32) -> Equipo {
    equipo_aleatorio(&j.cat, &mut Rng::new(semilla as u64))
}

#[tauri::command]
fn nueva_partida(j: State<Juego>, equipo: Equipo, rival: Equipo, dificultad: Option<Dificultad>, semilla: u32) -> Result<Vista, String> {
    let combate = Combate::new([montar(&j.cat, &equipo)?, montar(&j.cat, &rival)?], semilla as u64);
    let vista = combate.vista(0);
    *j.partida.lock().unwrap() = Some(Partida { campana: None, combate, bot: dificultad, rng: Rng::new(semilla as u64 ^ 0xB07) });
    Ok(vista)
}

#[tauri::command(async)]
fn jugar(app: AppHandle, j: State<Juego>, plan: Vec<u32>) -> Result<Ronda, String> {
    let mut p = j.partida.lock().unwrap();
    let p = p.as_mut().ok_or("No hay ninguna partida en curso")?;
    // Se valida antes para que un plan erróneo no haga pensar (ni avanzar) al bot.
    p.combate.validar(0, &plan).map_err(|e| format!("{e:?}"))?;
    let nivel = p.bot.ok_or("Esta partida no es contra un bot")?;
    let bot = decidir(&p.combate, 1, nivel, &mut p.rng);
    let eventos = p.combate.resolver([&plan, &bot]).map_err(|e| format!("{e:?}"))?;
    if let Some(r) = p.combate.resultado { premiar(&app, &j, if p.campana.is_some() { Modo::Campana } else { Modo::Bot(nivel as u32) }, r == Resultado::Gana(0)) }
    Ok(Ronda { eventos, vista: p.combate.vista(0) })
}

/// Mismo PC: lo que ve cada jugador cuando le toca planificar.
#[tauri::command]
fn turno_de(j: State<Juego>, lado: usize) -> Result<Vista, String> {
    let p = j.partida.lock().unwrap();
    Ok(p.as_ref().ok_or("No hay ninguna partida en curso")?.combate.vista(lado.min(1)))
}

#[tauri::command]
fn jugar_local(app: AppHandle, j: State<Juego>, planes: [Vec<u32>; 2]) -> Result<Ronda, String> {
    let mut p = j.partida.lock().unwrap();
    let c = &mut p.as_mut().ok_or("No hay ninguna partida en curso")?.combate;
    let eventos = c.resolver([&planes[0], &planes[1]]).map_err(|e| format!("{e:?}"))?;
    if c.resultado.is_some() { premiar(&app, &j, Modo::Local, true) }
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

fn fichero(app: &AppHandle, nombre: &str) -> Result<std::path::PathBuf, String> {
    // REMIENDOS_DATOS permite probar sin tocar la partida de verdad.
    let d = match std::env::var_os("REMIENDOS_DATOS") {
        Some(d) => d.into(),
        None => app.path().app_data_dir().map_err(|e| e.to_string())?,
    };
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join(nombre))
}
fn nombre_de(retales: bool) -> &'static str { if retales { "retales.json" } else { "campana.json" } }

/// Escribe en un fichero aparte y lo cambia de golpe: un corte de luz no estropea la partida.
fn guardar(app: &AppHandle, nombre: &str, p: &impl Serialize) -> Result<(), String> {
    let f = fichero(app, nombre)?;
    let nuevo = f.with_extension("nuevo");
    let datos = serde_json::to_vec(p).map_err(|e| e.to_string())?;
    std::fs::write(&nuevo, datos).and_then(|_| std::fs::rename(&nuevo, &f)).map_err(|e| format!("No se pudo guardar la partida: {e}"))
}

/// Cambia el progreso y lo guarda. Si algo falla, no queda a medias.
fn avanzar<T>(app: &AppHandle, j: &Juego, retales: bool, f: impl FnOnce(&mut Progreso) -> Result<T, String>) -> Result<(T, EstadoCampana), String> {
    let mut g = j.progreso[retales as usize].lock().unwrap();
    let mut p = g.clone().ok_or("No hay ninguna campaña empezada")?;
    let r = f(&mut p)?;
    guardar(app, nombre_de(retales), &p)?;
    let e = EstadoCampana::de(j, &p);
    *g = Some(p);
    Ok((r, e))
}

#[derive(Serialize)]
struct Ayuda { niveles: [&'static str; 10], retales: [Retal; 10] }

#[tauri::command]
fn campana_ayuda() -> Ayuda { Ayuda { niveles: NIVELES, retales: RETALES } }

#[tauri::command]
fn campana_estado(app: AppHandle, j: State<Juego>, retales: bool) -> Result<Option<EstadoCampana>, String> {
    let mut g = j.progreso[retales as usize].lock().unwrap();
    if g.is_none() {
        let f = fichero(&app, nombre_de(retales))?;
        if let Ok(b) = std::fs::read(&f) {
            match serde_json::from_slice::<Progreso>(&b) {
                Ok(mut p) if p.retales.is_some() == retales && sala_de(&j, &p).is_some_and(|s| p.valido(&j.cat, &s)) => { p.cobrar_premios(); *g = Some(p) }
                // No se borra: se aparta por si se puede recuperar.
                _ => { let _ = std::fs::rename(&f, f.with_extension("no-valida.json")); }
            }
        }
    }
    Ok(g.as_ref().map(|p| EstadoCampana::de(&j, p)))
}

#[tauri::command]
fn campana_nueva(app: AppHandle, j: State<Juego>, retales: bool, propios: bool, nivel: u32, semilla: u32) -> Result<EstadoCampana, String> {
    let mut p = if retales { Progreso::nuevo_retales(&j.cat, &j.salas, semilla as u64) } else { Progreso::nuevo(&j.salas[0], semilla as u64) };
    if propios {
        p.con_propios();
        let (equipo, _) = en_granja(&app, &j, |g| g.equipo())?;
        for (i, d) in equipo.into_iter().enumerate() { p.traer(&j.cat, i, d)?; }
    }
    // En Retales las derrotas cuentan: los niveles altos lo harían imposible.
    p.nivel = if retales { 0 } else { nivel.min(NIVELES.len() as u32) };
    if let Some(antes) = j.progreso[retales as usize].lock().unwrap().as_ref() { p.finales = antes.finales.clone(); p.premios = antes.premios.clone(); }
    guardar(&app, nombre_de(retales), &p)?;
    let e = EstadoCampana::de(&j, &p);
    *j.progreso[retales as usize].lock().unwrap() = Some(p);
    Ok(e)
}

#[tauri::command]
fn campana_entrar(app: AppHandle, j: State<Juego>, retales: bool, columna: usize) -> Result<EstadoCampana, String> {
    avanzar(&app, &j, retales, |p| p.entrar(columna)).map(|r| r.1)
}

#[tauri::command]
fn campana_combatir(j: State<Juego>, retales: bool, semilla: u32) -> Result<Vista, String> {
    let g = j.progreso[retales as usize].lock().unwrap();
    let p = g.as_ref().ok_or("No hay ninguna campaña empezada")?;
    let (combate, bot) = p.combate(&j.cat, &*sala_de(&j, p).ok_or("Sala desconocida")?, semilla as u64)?;
    let vista = combate.vista(0);
    *j.partida.lock().unwrap() = Some(Partida { campana: Some(retales), combate, bot: Some(bot), rng: Rng::new(semilla as u64 ^ 0xB07) });
    Ok(vista)
}

#[tauri::command]
fn campana_terminar(app: AppHandle, j: State<Juego>, semilla: u32) -> Result<(bool, EstadoCampana), String> {
    let mut g = j.partida.lock().unwrap();
    let p = g.as_ref().filter(|p| p.campana.is_some()).ok_or("No hay ningún combate de campaña")?;
    let r = avanzar(&app, &j, p.campana == Some(true), |x| x.terminar(&j.cat, &p.combate, semilla as u64))?;
    *g = None; // un combate solo se cobra una vez
    Ok(r)
}

#[tauri::command]
fn campana_premio(app: AppHandle, j: State<Juego>, retales: bool, indice: usize) -> Result<EstadoCampana, String> {
    avanzar(&app, &j, retales, |p| p.premio(indice)).map(|r| r.1)
}

#[tauri::command]
fn campana_mejorar(app: AppHandle, j: State<Juego>, retales: bool, mejora: Mejora) -> Result<EstadoCampana, String> {
    avanzar(&app, &j, retales, |p| p.mejorar(mejora)).map(|r| r.1)
}

#[tauri::command]
fn campana_decidir(app: AppHandle, j: State<Juego>, retales: bool, indice: usize, semilla: u32) -> Result<(String, EstadoCampana), String> {
    avanzar(&app, &j, retales, |p| { let s = sala_de(&j, p).ok_or("Sala desconocida")?; p.decidir(&j.cat, &s, indice, semilla as u64) })
}

#[tauri::command]
fn campana_bajar(app: AppHandle, j: State<Juego>, semilla: u32) -> Result<EstadoCampana, String> {
    avanzar(&app, &j, false, |p| p.bajar(&j.salas, semilla as u64)).map(|r| r.1)
}

#[tauri::command]
fn campana_equipar(app: AppHandle, j: State<Juego>, retales: bool, equipo: Equipo) -> Result<EstadoCampana, String> {
    avanzar(&app, &j, retales, |p| p.equipar(&j.cat, equipo)).map(|r| r.1)
}

const GRANJA: &str = "granja.json";

fn ahora() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

/// Carga la granja (o la crea), la cambia y la guarda. Si algo falla, no queda a medias.
fn en_granja<T>(app: &AppHandle, j: &Juego, f: impl FnOnce(&mut Granja) -> Result<T, String>) -> Result<(T, Granja), String> {
    let mut g = j.granja.lock().unwrap();
    let mut n = match &*g {
        Some(n) => n.clone(),
        None => {
            let ruta = fichero(app, GRANJA)?;
            let leida = std::fs::read(&ruta).ok().map(|b| serde_json::from_slice::<Granja>(&b).ok().filter(|n| n.valida(&j.cat)));
            // Una granja que no se entiende no se borra: se aparta por si se puede recuperar.
            if let Some(None) = leida { let _ = std::fs::rename(&ruta, ruta.with_extension("no-valida.json")); }
            let mut n = leida.flatten().unwrap_or_else(|| Granja::nueva(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64)));
            n.completar();
            n
        }
    };
    let r = f(&mut n)?;
    guardar(app, GRANJA, &n)?;
    *g = Some(n.clone());
    Ok((r, n))
}

/// Un fallo al guardar no debe estropear el combate.
fn premiar(app: &AppHandle, j: &Juego, modo: Modo, ganada: bool) {
    if let Err(e) = en_granja(app, j, |g| { g.avanzar(ahora()); g.pelea(modo, ganada); Ok(()) }) { eprintln!("{e}") }
}

#[derive(Serialize)]
struct Respuesta { estado: Estado, hecho: Hecho }

/// Única puerta a la granja: aplica una acción y devuelve cómo queda.
#[tauri::command]
fn granja(app: AppHandle, j: State<Juego>, accion: Accion) -> Result<Respuesta, String> {
    let premios: Vec<String> = j.progreso.iter().flat_map(|p| p.lock().unwrap().as_ref().map_or(vec![], |p| p.premios.clone())).collect();
    let (hecho, g) = en_granja(&app, &j, |g| g.hacer(&j.cat, &premios, ahora(), accion))?;
    Ok(Respuesta { estado: g.estado(), hecho })
}

/// Por qué no puede criar una pareja, o nada si puede.
#[tauri::command]
fn granja_pareja(j: State<Juego>, padre: u32, madre: u32) -> Option<String> {
    j.granja.lock().unwrap().as_ref()?.puede_criar(padre, madre).err()
}

/// Cambia un dinosaurio de la aventura por otro de la granja.
#[tauri::command]
fn campana_traer(app: AppHandle, j: State<Juego>, retales: bool, hueco: usize, id: u32) -> Result<EstadoCampana, String> {
    let (d, _) = en_granja(&app, &j, |g| g.dinos.iter().find(|d| d.id == id && d.adulto()).map(|d| d.diseno()).ok_or("Ese dinosaurio no puede ir.".into()))?;
    avanzar(&app, &j, retales, |p| p.traer(&j.cat, hueco, d)).map(|r| r.1)
}

fn emisor(app: AppHandle) -> Emitir {
    Arc::new(move |a: Aviso| {
        if let Aviso::Ronda { vista: Vista { resultado: Some(r), .. }, .. } = &a { premiar(&app, &app.state::<Juego>(), Modo::Red, *r == Resultado::Gana(0)) }
        let _ = app.emit("red", a);
    })
}

/// Devuelve la dirección que hay que dar al otro jugador.
#[tauri::command(async)]
fn crear_sala(app: AppHandle, j: State<Juego>, nombre: String, equipo: Equipo, limite: u32) -> Result<String, String> {
    let mut e = j.enlace.lock().unwrap();
    *e = None; // cierra antes la sala anterior para liberar el puerto
    let sala = Sala::abrir(j.cat.clone(), &nombre, &equipo, limite, emisor(app))?;
    let direccion = sala.direccion.clone();
    *e = Some(Enlace::Anfitrion(sala));
    Ok(direccion)
}

#[tauri::command(async)]
fn buscar_salas() -> Result<Vec<SalaVista>, String> {
    remiendos_net::buscar().map_err(|e| format!("No se pudo buscar en la red: {e}"))
}

#[tauri::command(async)]
fn unirse(app: AppHandle, j: State<Juego>, direccion: String, nombre: String, equipo: Equipo) -> Result<(), String> {
    let mut e = j.enlace.lock().unwrap();
    *e = None;
    *e = Some(Enlace::Invitado(Invitado::unirse(j.cat.clone(), &direccion, &nombre, &equipo, emisor(app))?));
    Ok(())
}

#[tauri::command(async)]
fn red_plan(j: State<Juego>, plan: Vec<u32>) -> Result<(), String> {
    match &*j.enlace.lock().unwrap() {
        Some(Enlace::Anfitrion(s)) => s.plan(plan),
        Some(Enlace::Invitado(i)) => i.plan(plan),
        None => Err("No hay ninguna partida en red".into()),
    }
}

#[tauri::command(async)]
fn red_revancha(j: State<Juego>) -> Result<(), String> {
    match &*j.enlace.lock().unwrap() {
        Some(Enlace::Anfitrion(s)) => { s.revancha(); Ok(()) }
        Some(Enlace::Invitado(i)) => i.revancha(),
        None => Err("No hay ninguna partida en red".into()),
    }
}

#[tauri::command(async)]
fn red_salir(j: State<Juego>) { *j.enlace.lock().unwrap() = None; }

#[tauri::command(async)]
fn simular(j: State<Juego>, equipos: [Equipo; 2], bots: [Dificultad; 2], semilla: u32) -> Result<Repeticion, String> {
    combate(&j.cat, [&equipos[0], &equipos[1]], bots, semilla as u64)
}

#[tauri::command(async)]
fn simular_lote(j: State<Juego>, equipos: [Equipo; 2], bots: [Dificultad; 2], partidas: u32, semilla: u32) -> Result<Resumen, String> {
    lote(&j.cat, [Some(&equipos[0]), Some(&equipos[1])], bots, partidas.clamp(1, 1000), semilla as u64)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let cat = remiendos_content::catalogo().expect("contenido de data/ no válido");
    tauri::Builder::default()
        .manage(Juego { salas: salas(&cat).expect("campaña no válida"), progreso: Default::default(), granja: Mutex::default(), cat: Arc::new(cat), partida: Mutex::default(), enlace: Mutex::default() })
        .invoke_handler(tauri::generate_handler![catalogo, equipo_al_azar, nueva_partida, jugar, simular, simular_lote,
            turno_de, jugar_local, crear_sala, buscar_salas, unirse, red_plan, red_revancha, red_salir,
            campana_ayuda, campana_estado, campana_nueva, campana_entrar, campana_combatir, campana_terminar,
            campana_premio, campana_mejorar, campana_decidir, campana_bajar, campana_equipar,
            granja, granja_pareja, campana_traer])
        .run(tauri::generate_context!())
        .expect("no se pudo abrir la ventana");
}
