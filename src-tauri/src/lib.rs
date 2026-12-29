//! La app: ventana, ficheros y partidas en red. Las órdenes del juego están en crates/puente. Vale para el PC (main.rs) y para el móvil.
use remiendos_core::*;
use remiendos_net::{Aviso, Emitir, Invitado, Sala, SalaVista};
use remiendos_puente::{Disco, Juego};
use remiendos_sim::Equipo;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

enum Enlace { Anfitrion(Sala), Invitado(Invitado) }
#[derive(Default)]
struct Red(Mutex<Option<Enlace>>);

/// Carpeta de datos de la app.
struct Carpeta(PathBuf);
impl Disco for Carpeta {
    fn leer(&self, nombre: &str) -> Option<Vec<u8>> { std::fs::read(self.0.join(nombre)).ok() }
    /// Escribe en un fichero aparte y lo cambia de golpe: un corte de luz no estropea la partida.
    fn escribir(&self, nombre: &str, datos: &[u8]) -> Result<(), String> {
        let f = self.0.join(nombre);
        let nuevo = f.with_extension("nuevo");
        std::fs::create_dir_all(&self.0).and_then(|_| std::fs::write(&nuevo, datos)).and_then(|_| std::fs::rename(&nuevo, &f)).map_err(|e| format!("No se pudo guardar la partida: {e}"))
    }
    fn apartar(&self, nombre: &str) { let f = self.0.join(nombre); let _ = std::fs::rename(&f, f.with_extension("no-valida.json")); }
    fn ahora(&self) -> Duration { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default() }
}

#[tauri::command(async)]
fn orden(j: State<Juego>, nombre: String, args: Value) -> Result<Value, String> { j.orden(&nombre, &args) }

fn emisor(app: AppHandle) -> Emitir {
    Arc::new(move |a: Aviso| {
        if let Aviso::Ronda { vista: Vista { resultado: Some(r), .. }, .. } = &a { app.state::<Juego>().premiar_red(*r == Resultado::Gana(0)) }
        let _ = app.emit("red", a);
    })
}

/// Devuelve la dirección que hay que dar al otro jugador.
#[tauri::command(async)]
fn crear_sala(app: AppHandle, j: State<Juego>, r: State<Red>, nombre: String, equipo: Equipo, limite: u32) -> Result<String, String> {
    let mut e = r.0.lock().unwrap();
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
fn unirse(app: AppHandle, j: State<Juego>, r: State<Red>, direccion: String, nombre: String, equipo: Equipo) -> Result<(), String> {
    let mut e = r.0.lock().unwrap();
    *e = None;
    *e = Some(Enlace::Invitado(Invitado::unirse(j.cat.clone(), &direccion, &nombre, &equipo, emisor(app))?));
    Ok(())
}

#[tauri::command(async)]
fn red_plan(r: State<Red>, plan: Vec<u32>) -> Result<(), String> {
    match &*r.0.lock().unwrap() {
        Some(Enlace::Anfitrion(s)) => s.plan(plan),
        Some(Enlace::Invitado(i)) => i.plan(plan),
        None => Err("No hay ninguna partida en red".into()),
    }
}

#[tauri::command(async)]
fn red_revancha(r: State<Red>) -> Result<(), String> {
    match &*r.0.lock().unwrap() {
        Some(Enlace::Anfitrion(s)) => { s.revancha(); Ok(()) }
        Some(Enlace::Invitado(i)) => i.revancha(),
        None => Err("No hay ninguna partida en red".into()),
    }
}

#[tauri::command(async)]
fn red_salir(r: State<Red>) { *r.0.lock().unwrap() = None; }

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // REMIENDOS_DATOS permite probar sin tocar la partida de verdad.
            let datos = match std::env::var_os("REMIENDOS_DATOS") { Some(d) => d.into(), None => app.path().app_data_dir()? };
            app.manage(Juego::nuevo(Box::new(Carpeta(datos))));
            app.manage(Red::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![orden, crear_sala, buscar_salas, unirse, red_plan, red_revancha, red_salir])
        .run(tauri::generate_context!())
        .expect("no se pudo abrir la ventana");
}
