//! Campaña: mapa ramificado, progreso y premios. No sabe nada de ventanas ni de ficheros.
use remiendos_ai::Dificultad;
use remiendos_core::*;
use remiendos_sim::{montar, Equipo};
use serde::{Deserialize, Serialize};

mod retales;
pub use retales::{sala_retales, Retal, HILOS, RETALES};

pub const VERSION: u32 = 1;

/// Cada nivel de dificultad añade su regla a las de los anteriores. El 0 es el normal.
pub const NIVELES: [&str; 10] = [
    "Los rivales tienen un 5% más de vida.",
    "Al ganar recuperas un 15% de vida en vez de un 25%.",
    "Todos los rivales anticipan tu respuesta.",
    "El banco de trabajo refuerza 40 de vida en vez de 60.",
    "Los rivales, salvo los jefes, empiezan con 1 más de energía.",
    "Solo eliges entre 2 premios.",
    "Los rivales tienen otro 5% más de vida.",
    "Los jefes tienen otro 5% más de vida.",
    "Después de perder, reintentas con el 70% de la vida.",
    "Las élites y los jefes anticipan mucho más.",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Encuentro {
    pub nombre: String,
    pub texto: String,
    pub bot: Dificultad,
    /// Porcentaje de vida de cada rival.
    pub vida: u32,
    pub aspecto: String,
    pub reglas: Vec<Regla>,
    pub equipo: Equipo,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Consecuencia { Curar(u32), Herir(u32), Vida(u32), Pieza, Decision(String) }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Opcion {
    pub texto: String,
    pub efectos: Vec<Consecuencia>,
    pub resultado: String,
    /// Basta con haber tomado una de estas decisiones. Vacío: siempre disponible.
    #[serde(default)]
    pub requiere: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Suceso { pub titulo: String, pub texto: String, pub opciones: Vec<Opcion> }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sala {
    pub id: String,
    pub nombre: String,
    /// Tiñe el mapa y elige el decorado.
    pub material: Material,
    pub pisos: Vec<Tipo>,
    pub intro: Vec<String>,
    /// Párrafos extra de la introducción según decisiones anteriores.
    pub ecos: Vec<(String, String)>,
    /// Texto al superar la sala.
    pub cierre: String,
    pub combates: Vec<Encuentro>,
    pub elites: Vec<Encuentro>,
    pub jefe: Encuentro,
    pub eventos: Vec<Suceso>,
    pub final_: Suceso,
}

/// Todas las salas, en orden de juego.
pub fn salas(cat: &Catalogo) -> Result<Vec<Sala>, String> {
    [include_str!("../../../data/cantera.ron"), include_str!("../../../data/maquinas.ron"), include_str!("../../../data/invernadero.ron"),
        include_str!("../../../data/altillo.ron"), include_str!("../../../data/cisterna.ron"), include_str!("../../../data/insectario.ron")]
        .into_iter()
        .enumerate()
        .map(|(i, t)| {
            let s: Sala = ron::from_str(t).map_err(|e| format!("sala {}: {e}", i + 1))?;
            for e in s.combates.iter().chain(&s.elites).chain([&s.jefe]) {
                montar(cat, &e.equipo).map_err(|x| format!("{}: {x}", e.nombre))?;
            }
            Ok(s)
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tipo { Combate, Elite, Evento, Taller, Jefe }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Nodo {
    pub tipo: Tipo,
    /// Qué combate o evento de la sala es.
    pub dato: usize,
    /// Columnas del piso siguiente a las que lleva.
    pub sigue: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pendiente { Perdido, Combate, Evento, Taller, Premio(Vec<String>), Final }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Progreso {
    pub version: u32,
    /// Las partidas anteriores a la segunda sala no lo traían.
    #[serde(default)]
    pub sala: usize,
    pub semilla: u64,
    pub mapa: Vec<Vec<Nodo>>,
    /// Columna elegida en cada piso ya pisado.
    pub camino: Vec<usize>,
    pub pendiente: Option<Pendiente>,
    pub equipo: Equipo,
    /// Porcentaje de vida actual.
    pub vida: [u32; 3],
    /// Vida máxima extra ganada.
    pub extra: [u32; 3],
    /// Ids de cartas y núcleos conseguidos.
    pub piezas: Vec<String>,
    pub decisiones: Vec<String>,
    pub derrotas: u32,
    pub superada: bool,
    /// Finales vistos. Se conservan al empezar otra vez.
    #[serde(default)]
    pub finales: Vec<String>,
    /// Acabados ganados. También se conservan.
    #[serde(default)]
    pub premios: Vec<String>,
    /// Dificultad de 0 a 10.
    #[serde(default)]
    pub nivel: u32,
    /// Mejoras del Modo Retales. `None` en la campaña.
    #[serde(default)]
    pub retales: Option<Vec<String>>,
    /// Si juega con los dinosaurios de su granja.
    #[serde(default)]
    pub propios: bool,
}

/// Acabado que da cada sala, en orden, y el de cada final.
pub const PREMIOS_SALA: [&str; 6] = ["porcelana", "laton", "musgo", "origami", "vitral", "luciernaga"];
pub const PREMIOS_FINAL: [(&str, &str); 3] = [("final_hilo", "hilo_de_oro"), ("final_raiz", "jardin"), ("final_cuerda", "relojeria")];

#[derive(Clone, Copy, Debug, Deserialize)]
pub enum Mejora { Curar, Reforzar(usize) }

fn mapa(sala: &Sala, rng: &mut Rng) -> Vec<Vec<Nodo>> {
    let mut eventos: Vec<usize> = (0..sala.eventos.len()).collect();
    rng.barajar(&mut eventos);
    let mut eventos = eventos.into_iter().cycle();
    let anchos: Vec<usize> = sala.pisos.iter().map(|t| match t { Tipo::Jefe => 1, Tipo::Taller => 2, _ => 2 + rng.hasta(2) }).collect();
    let mut combate = 0;
    sala.pisos.iter().enumerate().map(|(p, &tipo)| {
        let ancho = anchos[p];
        let fila: Vec<Nodo> = (0..ancho).map(|c| {
            // El piso de élite deja una salida más tranquila.
            let tipo = if tipo == Tipo::Elite && c > 0 { Tipo::Combate } else { tipo };
            let dato = match tipo {
                // Dificultad creciente, con algo de variación entre columnas.
                Tipo::Combate => (combate + c % 2).min(sala.combates.len() - 1),
                Tipo::Elite => rng.hasta(sala.elites.len()),
                Tipo::Evento => eventos.next().unwrap(),
                _ => 0,
            };
            let sigue = anchos.get(p + 1).map_or(vec![], |&n| {
                // Unión de "a quién llevo" y "quién me necesita": nadie queda aislado.
                (0..n).filter(|&j| j == c * n / ancho || j * ancho / n == c || (j.abs_diff(c) <= 1 && rng.por_ciento(25))).collect()
            });
            Nodo { tipo, dato, sigue }
        }).collect();
        if matches!(tipo, Tipo::Combate | Tipo::Elite) { combate += 1; }
        fila
    }).collect()
}

/// Vida que gana un equipo de la granja con cada derrota.
pub const APRENDE: u32 = 15;

impl Progreso {
    pub fn nuevo(sala: &Sala, semilla: u64) -> Self {
        let base = |nombre: &str, cuerpo: Material| {
            let m = format!("{cuerpo:?}").to_lowercase();
            Diseno { nombre: nombre.into(), cuerpo, piezas: ["cabeza", "manos", "lomo", "cola"].map(|h| format!("{m}_{h}")), nucleo: format!("nucleo_{m}"), skin: String::new() }
        };
        let equipo = [base("Terrón", Material::Tierra), base("Salpicón", Material::Agua), base("Hilván", Material::Insecto)];
        let piezas = equipo.iter().flat_map(|d| d.piezas.iter().chain([&d.nucleo]).cloned()).collect();
        Self {
            version: VERSION, sala: 0, semilla, mapa: mapa(sala, &mut Rng::new(semilla)), camino: vec![], pendiente: None,
            equipo, vida: [100; 3], extra: [0; 3], piezas, decisiones: vec![], derrotas: 0, superada: false, finales: vec![], premios: vec![], nivel: 0, retales: None, propios: false,
        }
    }

    /// Viaje del Modo Retales, con equipo al azar.
    pub fn nuevo_retales(cat: &Catalogo, salas: &[Sala], semilla: u64) -> Self {
        let mut p = Self::nuevo(&sala_retales(salas, semilla), semilla);
        p.equipo = remiendos_sim::equipo_aleatorio(cat, &mut Rng::new(semilla ^ 0xE0));
        p.piezas.clear();
        for id in p.equipo.iter().flat_map(|d| d.piezas.iter().chain([&d.nucleo])) {
            if !p.piezas.contains(id) { p.piezas.push(id.clone()) }
        }
        p.retales = Some(vec![]);
        p
    }

    /// Anota los acabados que correspondan a lo ya superado. Vale también para partidas anteriores a los premios.
    pub fn cobrar_premios(&mut self) {
        if self.retales.is_some() {
            if self.superada && !self.premios.iter().any(|x| x == "retales") { self.premios.push("retales".into()) }
            return;
        }
        if self.superada && self.sala + 1 == PREMIOS_SALA.len() && self.nivel >= 5 && !self.premios.iter().any(|x| x == "medianoche") {
            self.premios.push("medianoche".into());
        }
        let salas = PREMIOS_SALA.iter().take(self.sala + self.superada as usize).copied();
        let finales = PREMIOS_FINAL.iter().filter(|(f, _)| self.finales.iter().any(|x| x == f)).map(|(_, p)| *p);
        for p in salas.chain(finales).collect::<Vec<_>>() {
            if !self.premios.iter().any(|x| x == p) { self.premios.push(p.into()) }
        }
    }

    /// Pasa a la sala siguiente con las piezas, la vida ganada y las decisiones.
    pub fn bajar(&mut self, salas: &[Sala], semilla: u64) -> Result<(), String> {
        if !self.superada || self.retales.is_some() {
            return Err("Primero hay que superar esta sala".into());
        }
        let s = salas.get(self.sala + 1).ok_or("Todavía no hay más salas")?;
        self.sala += 1;
        self.semilla = semilla;
        self.mapa = mapa(s, &mut Rng::new(semilla));
        self.camino.clear();
        self.pendiente = None;
        self.vida = [100; 3];
        self.superada = false;
        Ok(())
    }

    /// Introducción de la sala, con los ecos de lo que se decidió antes.
    pub fn intro(&self, sala: &Sala) -> Vec<String> {
        let ecos = sala.ecos.iter().filter(|(d, _)| self.decisiones.contains(d)).map(|(_, t)| t);
        sala.intro.iter().chain(ecos).cloned().collect()
    }

    /// Comprueba una partida guardada antes de usarla.
    pub fn valido(&self, cat: &Catalogo, sala: &Sala) -> bool {
        self.version == VERSION
            && montar(cat, &self.equipo).is_ok()
            && self.mapa.len() == sala.pisos.len()
            && self.camino.len() <= self.mapa.len()
            && self.camino.iter().zip(&self.mapa).all(|(&c, f)| c < f.len())
            && (self.pendiente.is_none() || !self.camino.is_empty())
            && self.mapa.iter().flatten().all(|n| match n.tipo {
                Tipo::Combate => n.dato < sala.combates.len(),
                Tipo::Elite => n.dato < sala.elites.len(),
                Tipo::Evento => n.dato < sala.eventos.len(),
                _ => true,
            })
    }

    pub fn nodo(&self) -> Option<&Nodo> {
        let p = self.camino.len().checked_sub(1)?;
        self.mapa[p].get(self.camino[p])
    }

    /// Columnas del siguiente piso a las que se puede ir ahora.
    pub fn opciones(&self) -> Vec<usize> {
        match self.nodo() {
            _ if self.pendiente.is_some() || self.superada => vec![],
            None => (0..self.mapa[0].len()).collect(),
            Some(n) => n.sigue.clone(),
        }
    }

    pub fn entrar(&mut self, columna: usize) -> Result<(), String> {
        if !self.opciones().contains(&columna) {
            return Err("No se puede llegar ahí".into());
        }
        self.camino.push(columna);
        self.pendiente = Some(match self.nodo().unwrap().tipo {
            Tipo::Evento => Pendiente::Evento,
            Tipo::Taller => Pendiente::Taller,
            _ => Pendiente::Combate,
        });
        Ok(())
    }

    pub fn encuentro<'a>(&self, sala: &'a Sala) -> Option<&'a Encuentro> {
        let n = self.nodo()?;
        match n.tipo {
            Tipo::Combate => sala.combates.get(n.dato),
            Tipo::Elite => sala.elites.get(n.dato),
            Tipo::Jefe => Some(&sala.jefe),
            _ => None,
        }
    }

    pub fn combate(&self, cat: &Catalogo, sala: &Sala, semilla: u64) -> Result<(Combate, Dificultad), String> {
        if self.pendiente != Some(Pendiente::Combate) {
            return Err("No hay ningún combate pendiente".into());
        }
        let e = self.encuentro(sala).ok_or("No hay ningún combate pendiente")?;
        let mut mios = montar(cat, &self.equipo)?;
        for (i, c) in mios.iter_mut().enumerate() {
            c.vida_max += self.extra[i];
            c.vida = (c.vida_max * self.vida[i] / 100).max(1);
        }
        let mut suyos = montar(cat, &e.equipo)?;
        let tipo = self.nodo().map(|n| n.tipo);
        let mas = 100 + 5 * (self.nivel >= 1) as u32 + 5 * (self.nivel >= 7) as u32 + 5 * (self.nivel >= 8 && tipo == Some(Tipo::Jefe)) as u32;
        for c in &mut suyos {
            c.vida_max = c.vida_max * e.vida / 100 * mas / 100;
        }
        if !e.aspecto.is_empty() {
            suyos[0].aspecto = e.aspecto.clone();
            suyos[0].vida_max = suyos[0].vida_max * 17 / 10;
        }
        suyos.iter_mut().for_each(|c| c.vida = c.vida_max);
        let mut c = Combate::new([mios, suyos], semilla).con_reglas(e.reglas.clone());
        if let Some(r) = &self.retales {
            retales::coser(r, &mut c);
            for (k, v) in c.lados[0].criaturas.iter_mut().zip(self.vida) { k.vida = (k.vida_max * v / 100).max(1); }
        }
        if self.nivel >= 5 && tipo != Some(Tipo::Jefe) { c.lados[1].energia += 1 }
        let bot = match e.bot {
            _ if self.nivel >= 10 && matches!(tipo, Some(Tipo::Elite | Tipo::Jefe)) => Dificultad::Relojera,
            Dificultad::Oficial if self.nivel >= 3 => Dificultad::Maestra,
            b => b,
        };
        Ok((c, bot))
    }

    /// Aplica el final de un combate. Devuelve si se ganó.
    pub fn terminar(&mut self, cat: &Catalogo, c: &Combate, semilla: u64) -> Result<bool, String> {
        if self.pendiente != Some(Pendiente::Combate) {
            return Err("No hay ningún combate pendiente".into());
        }
        let r = c.resultado.ok_or("El combate no ha terminado")?;
        if r != Resultado::Gana(0) {
            // Se puede reintentar siempre, y descansados.
            self.derrotas += 1;
            // Un equipo de la granja puede encajar mal con un rival: aprende de cada golpe para no quedarse atascado.
            if self.propios && self.retales.is_none() { self.extra.iter_mut().for_each(|x| *x += APRENDE) }
            self.vida = [if self.nivel >= 9 { 70 } else { 100 }; 3];
            if self.retales.is_some() && self.derrotas >= HILOS { self.pendiente = Some(Pendiente::Perdido) }
            return Ok(false);
        }
        let vendas = self.retales.iter().flatten().filter(|r| *r == "vendas").count() as u32 * 15;
        let cura = vendas + if self.nivel >= 2 { 15 } else { 25 };
        for (v, k) in self.vida.iter_mut().zip(&c.lados[0].criaturas) {
            *v = if k.viva() { (k.vida * 100 / k.vida_max + cura).clamp(35, 100) } else { 35 };
        }
        let tipo = self.nodo().unwrap().tipo;
        if tipo == Tipo::Jefe {
            self.pendiente = Some(Pendiente::Final);
        } else {
            if tipo == Tipo::Elite {
                self.extra.iter_mut().for_each(|x| *x += 20);
            }
            self.ofrecer(cat, tipo == Tipo::Elite, semilla);
        }
        Ok(true)
    }

    fn ofrecer(&mut self, cat: &Catalogo, nucleos: bool, semilla: u64) {
        let cartas = cat.cartas.iter().map(|c| &c.id).filter(|_| !nucleos);
        let nuc = cat.nucleos.iter().map(|n| &n.id).filter(|_| nucleos);
        let mut libres: Vec<String> = cartas.chain(nuc).filter(|id| !self.piezas.contains(id)).cloned().collect();
        let mut rng = Rng::new(semilla);
        rng.barajar(&mut libres);
        let cuantos = if self.nivel >= 6 { 2 } else { 3 };
        if self.retales.is_some() {
            // Retales, y una pieza por si se prefiere cambiar el equipo. Tras la élite, solo retales.
            let mut r: Vec<String> = RETALES.iter().map(|r| format!("retal:{}", r.id)).collect();
            rng.barajar(&mut r);
            r.truncate(cuantos - !nucleos as usize);
            if !nucleos { r.extend(libres.into_iter().take(1)) }
            libres = r;
        }
        libres.truncate(cuantos);
        self.pendiente = (!libres.is_empty()).then_some(Pendiente::Premio(libres));
    }

    pub fn premio(&mut self, i: usize) -> Result<(), String> {
        let Some(Pendiente::Premio(p)) = &self.pendiente else { return Err("No hay ningún premio pendiente".into()) };
        let id = p.get(i).ok_or("Ese premio no existe")?.clone();
        match (id.strip_prefix("retal:"), &mut self.retales) {
            (Some(r), Some(rs)) => rs.push(r.into()),
            _ => self.piezas.push(id),
        }
        self.pendiente = None;
        Ok(())
    }

    pub fn mejorar(&mut self, m: Mejora) -> Result<(), String> {
        if self.pendiente != Some(Pendiente::Taller) {
            return Err("No estás en un banco de trabajo".into());
        }
        match m {
            Mejora::Curar => self.vida = [100; 3],
            Mejora::Reforzar(i) => *self.extra.get_mut(i).ok_or("Ese dinosaurio no existe")? += if self.nivel >= 4 { 40 } else { 60 },
        }
        self.pendiente = None;
        Ok(())
    }

    pub fn suceso<'a>(&self, sala: &'a Sala) -> Option<&'a Suceso> {
        match self.pendiente {
            Some(Pendiente::Evento) => sala.eventos.get(self.nodo()?.dato),
            Some(Pendiente::Final) => Some(&sala.final_),
            _ => None,
        }
    }

    /// Elige en un evento o en el final. Devuelve lo que ocurre.
    pub fn decidir(&mut self, cat: &Catalogo, sala: &Sala, i: usize, semilla: u64) -> Result<String, String> {
        let o = self.suceso(sala).ok_or("No hay nada que decidir")?.opciones.get(i).ok_or("Esa opción no existe")?;
        if !o.requiere.is_empty() && !o.requiere.iter().any(|d| self.decisiones.contains(d)) {
            return Err("Para eso tendríais que haber vivido otras cosas".into());
        }
        self.superada |= self.pendiente == Some(Pendiente::Final);
        self.pendiente = None;
        for e in &o.efectos {
            match e {
                Consecuencia::Curar(n) => self.vida.iter_mut().for_each(|v| *v = (*v + n).min(100)),
                Consecuencia::Herir(n) => self.vida.iter_mut().for_each(|v| *v = v.saturating_sub(*n).max(10)),
                Consecuencia::Vida(n) => self.extra.iter_mut().for_each(|x| *x += n),
                Consecuencia::Decision(d) => {
                    if d.starts_with("final_") && !self.finales.contains(d) { self.finales.push(d.clone()) }
                    self.decisiones.push(d.clone());
                }
                Consecuencia::Pieza => self.ofrecer(cat, false, semilla),
            }
        }
        self.cobrar_premios();
        Ok(o.resultado.clone())
    }

    /// Entre combates se puede rehacer el equipo con las piezas conseguidas.
    /// Se juega con los dinosaurios de la granja. No llevan un equipo tan pensado como el de la historia, así que salen con más vida.
    pub fn con_propios(&mut self) {
        self.propios = true;
        self.extra.iter_mut().for_each(|x| *x += 60);
    }

    /// Entra un dinosaurio de la granja en lugar del que ocupa el hueco. La vida y las mejoras son del hueco.
    pub fn traer(&mut self, cat: &Catalogo, hueco: usize, d: Diseno) -> Result<(), String> {
        if !self.propios { return Err("Esta aventura se juega con el equipo de la historia.".into()) }
        cat.construir(&d)?;
        for id in d.piezas.iter().chain([&d.nucleo]) {
            if !self.piezas.contains(id) { self.piezas.push(id.clone()) }
        }
        *self.equipo.get_mut(hueco).ok_or("Ese puesto no existe")? = d;
        Ok(())
    }

    pub fn equipar(&mut self, cat: &Catalogo, equipo: Equipo) -> Result<(), String> {
        montar(cat, &equipo)?;
        if let Some(id) = equipo.iter().flat_map(|d| d.piezas.iter().chain([&d.nucleo])).find(|id| !self.piezas.contains(id)) {
            return Err(format!("Todavía no tienes {id}"));
        }
        self.equipo = equipo;
        Ok(())
    }
}
