//! Lo que rodea a los dinosaurios: trabajos, monedas, nivel, misiones, tienda, buzón y récords.
//! El tiempo entra siempre como `ahora` (segundos desde 1970): aquí no se mira el reloj.
use super::*;

pub const ENERGIA_MAX: u32 = 20;
/// Lo que puede llegar a guardarse con la Dinamo o la tienda.
const ENERGIA_TOPE: u32 = 60;
const ENERGIA_CADA: u64 = 360;
pub const PLAZAS: usize = 4;
/// Un puesto deja de acumular al llegar a tantas horas de trabajo sin recoger.
const LLENO: u64 = 8 * 3600;
const NIVEL_MAX: u32 = 30;
const PURO_PROPIO: u64 = 15;
const NORMAL: u64 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Botin { pub conchas: u32, pub ambar: u32, pub xp: u32, pub energia: u32, pub comida: [u32; 6], pub huevos: u32, /** Calor para los huevos, en peleas. */ pub calor: u32 }

const NADA: Botin = Botin { conchas: 0, ambar: 0, xp: 0, energia: 0, comida: [0; 6], huevos: 0, calor: 0 };

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Oficio { pub nombre: &'static str, pub elemento: Material, pub da: &'static str, /** Segundos por unidad con un trabajador normal. */ pub segundos: u64 }

pub const OFICIOS: [Oficio; 6] = [
    Oficio { nombre: "Mina de ámbar", elemento: Material::Tierra, da: "ámbar", segundos: 6000 },
    Oficio { nombre: "Dinamo", elemento: Material::Rayo, da: "energía", segundos: 1200 },
    Oficio { nombre: "Playa de conchas", elemento: Material::Agua, da: "conchas", segundos: 120 },
    Oficio { nombre: "Nido templado", elemento: Material::Aire, da: "calor para los huevos", segundos: 1200 },
    Oficio { nombre: "Colmena", elemento: Material::Insecto, da: "experiencia", segundos: 300 },
    Oficio { nombre: "Huerto", elemento: Material::Planta, da: "comida", segundos: 1200 },
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Puesto { pub trabajadores: Vec<u32>, pub acumulado: u64 }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Hoy { pub dia: i64, pub hechos: [u32; 7], pub cobradas: [bool; 3] }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Nota { pub id: u32, pub titulo: String, pub texto: String, pub regalo: Botin }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Modo { Bot(u32), Campana, Red, Local }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Marcas { /** [jugadas, ganadas] contra bots, en campaña, en red y en este PC. */ pub modos: [[u32; 2]; 4], pub racha: u32, pub mejor_racha: u32, pub crias: u32, pub mutantes: u32, pub generacion: u32, pub misiones: u32 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tarea { Pelear, Ganar, Comer, Cobrar, Criar, Abrir, Campana }
const MISIONES: [(Tarea, &str, u32, Botin); 7] = [
    (Tarea::Pelear, "Termina 3 peleas", 3, Botin { conchas: 80, xp: 30, ..NADA }),
    (Tarea::Ganar, "Gana 2 peleas", 2, Botin { ambar: 3, xp: 40, ..NADA }),
    (Tarea::Comer, "Da de comer 5 veces", 5, Botin { conchas: 60, xp: 25, ..NADA }),
    (Tarea::Cobrar, "Recoge 3 veces en la granja", 3, Botin { conchas: 50, energia: 3, ..NADA }),
    (Tarea::Criar, "Junta a una pareja", 1, Botin { ambar: 2, xp: 30, ..NADA }),
    (Tarea::Abrir, "Abre un huevo", 1, Botin { conchas: 70, xp: 30, ..NADA }),
    (Tarea::Campana, "Gana un combate de campaña", 1, Botin { ambar: 3, conchas: 40, ..NADA }),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Articulo { Racion(Material), Saco, Energia, Huevo(Material), Calor }

impl Articulo {
    /// [conchas, ámbar]
    pub fn precio(self) -> [u32; 2] {
        match self { Self::Racion(_) => [60, 0], Self::Saco => [130, 0], Self::Energia => [0, 5], Self::Huevo(_) => [0, 25], Self::Calor => [0, 6] }
    }
}

/// Todo lo que la interfaz puede pedir a la granja.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "que")]
pub enum Accion {
    Estado { desfase: i64 },
    Comer { id: u32, comida: Material },
    Criar { padre: u32, madre: u32 },
    Abrir { indice: usize },
    Nombrar { id: u32, nombre: String },
    Despedir { id: u32 },
    Vestir { id: u32, skin: String },
    Equipo { hueco: usize, id: u32 },
    Trabajo { id: u32, puesto: Option<usize> },
    Llenar { puesto: usize },
    Cobrar { puesto: usize },
    Comprar { articulo: Articulo },
    Mision { indice: usize },
    Pase,
    Carta { id: u32 },
    Jugador { nombre: String },
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Hecho { pub botin: Option<Botin>, pub nacido: Option<u32> }

#[derive(Serialize)]
pub struct MisionVista { texto: &'static str, meta: u32, llevas: u32, regalo: Botin, cobrada: bool }
#[derive(Serialize)]
pub struct PuestoVista { #[serde(flatten)] oficio: Oficio, trabajadores: Vec<u32>, listo: u64, tope: u64, por_hora: f32 }
#[derive(Serialize)]
pub struct PaseVista { nivel: u32, regalo: Botin }

#[derive(Serialize)]
pub struct Estado {
    pub granja: Granja, nivel: u32, /** Experiencia dentro del nivel y la que pide. */ xp: [u32; 2], evento: Material,
    misiones: Vec<MisionVista>, puestos: Vec<PuestoVista>, pase: Vec<PaseVista>, energia_en: u64,
}

fn dia(ahora: u64, desfase: i64) -> i64 { (ahora as i64 - desfase * 60).div_euclid(86400) }

/// [nivel, experiencia dentro del nivel, la que pide].
pub fn nivel(xp: u32) -> [u32; 3] {
    let (mut n, mut resto) = (1, xp);
    loop {
        let pide = 60 + 40 * (n - 1);
        if resto < pide || n >= NIVEL_MAX { return [n, resto.min(pide), pide] }
        resto -= pide;
        n += 1;
    }
}

fn premio_pase(n: u32) -> Botin {
    if n % 5 == 0 { Botin { huevos: 1, ambar: 5 + n, ..NADA } } else if n % 2 == 0 { Botin { conchas: 80 + 10 * n, ..NADA } } else { Botin { comida: [2; 6], ambar: 3, ..NADA } }
}

impl Granja {
    fn evento(&self) -> Material { Material::TODOS[self.hoy.dia.rem_euclid(6) as usize] }

    fn misiones_de_hoy(&self) -> [usize; 3] {
        let mut v: Vec<usize> = (0..MISIONES.len()).collect();
        Rng::new(self.hoy.dia as u64 ^ 0x1D1A).barajar(&mut v);
        [v[0], v[1], v[2]]
    }
    fn anota(&mut self, t: Tarea) { let n = &mut self.hoy.hechos[t as usize]; *n = n.saturating_add(1) }

    fn fuerza(&self, puesto: usize) -> u64 {
        let m = OFICIOS[puesto].elemento;
        let f: u64 = self.puestos[puesto].trabajadores.iter().filter_map(|id| self.dinos.iter().find(|d| d.id == *id)).map(|d| if d.genes.cuerpo[0] == m { PURO_PROPIO } else { NORMAL }).sum();
        if self.evento() == m { f * 2 } else { f }
    }

    /// Pone la granja al día. Si el reloj va hacia atrás, no se pierde ni se gana nada.
    pub fn avanzar(&mut self, ahora: u64) {
        let dt = if self.visto == 0 { 0 } else { ahora.saturating_sub(self.visto) };
        for i in 0..6 {
            let f = self.fuerza(i);
            let p = &mut self.puestos[i];
            p.acumulado = (p.acumulado + dt.min(LLENO) * f).min(p.acumulado.max(LLENO * f));
        }
        if self.energia < ENERGIA_MAX {
            self.descanso += dt;
            self.energia = (self.energia + (self.descanso / ENERGIA_CADA).min(99) as u32).min(ENERGIA_MAX);
            self.descanso %= ENERGIA_CADA;
        } else { self.descanso = 0 }
        self.visto = ahora;
        let hoy = dia(ahora, self.desfase);
        if hoy > self.hoy.dia {
            self.hoy = Hoy { dia: hoy, ..Default::default() };
            let m = self.evento();
            let mut regalo = Botin { conchas: 60, ..NADA };
            regalo.comida[m as usize] = 4;
            self.buzon.retain(|n| n.titulo != REGALO);
            self.escribir(REGALO, format!("Hoy es el día de {m:?}: su puesto en la granja rinde el doble."), regalo);
        }
    }

    pub(crate) fn escribir(&mut self, titulo: &str, texto: String, regalo: Botin) {
        self.buzon.insert(0, Nota { id: self.siguiente, titulo: titulo.into(), texto, regalo });
        self.siguiente += 1;
        self.buzon.truncate(30);
    }

    fn cabe(&self, b: &Botin) -> Result<(), String> {
        if self.huevos.len() + b.huevos as usize > MAX_HUEVOS { return Err("El nido está lleno. Abre antes un huevo.".into()) }
        if self.dinos.len() + self.huevos.len() + b.huevos as usize > MAX_DINOS { return Err("La granja está llena.".into()) }
        Ok(())
    }
    fn recibe(&mut self, b: Botin) {
        self.conchas = self.conchas.saturating_add(b.conchas);
        self.ambar = self.ambar.saturating_add(b.ambar);
        self.xp = self.xp.saturating_add(b.xp);
        self.energia = (self.energia + b.energia).min(ENERGIA_TOPE.max(self.energia));
        for i in 0..6 { self.comida[i] = (self.comida[i] + b.comida[i]).min(COMIDA_MAX) }
        for _ in 0..b.huevos { let m = Material::TODOS[self.rng.hasta(6)]; self.huevo_puro(m) }
        self.calentar(b.calor);
    }
    fn huevo_puro(&mut self, m: Material) {
        let genes = Genes::al_azar(m, &mut self.rng);
        let sexo = self.sexo();
        let dino = self.crear(sexo, genes);
        self.huevos.push(Huevo { dino, faltan: INCUBAR });
    }
    fn calentar(&mut self, n: u32) { self.huevos.iter_mut().for_each(|h| h.faltan = h.faltan.saturating_sub(n)) }
    fn surtido(&mut self, n: u32) -> [u32; 6] {
        let mut c = [0; 6];
        for _ in 0..n { c[self.rng.hasta(6)] += 1 }
        c
    }

    /// Cada pelea terminada da recompensa y calienta los huevos. Con energía, la recompensa es completa.
    pub fn pelea(&mut self, modo: Modo, ganada: bool) {
        let llena = self.energia > 0;
        self.energia = self.energia.saturating_sub(1);
        let extra = match modo { Modo::Bot(n) => 8 * n.min(3), Modo::Campana => 15, Modo::Red => 15, Modo::Local => 0 };
        let mitad = |n: u32| if llena { n } else { n.div_ceil(2) };
        let comida = self.surtido(mitad(if ganada { 4 } else { 2 }));
        let b = Botin {
            conchas: mitad(if ganada { 40 + extra } else { 15 }), xp: mitad(if ganada { 30 } else { 12 }), comida,
            ambar: if llena && ganada { 1 + (modo == Modo::Campana) as u32 } else { 0 }, ..NADA
        };
        self.recibe(b);
        self.calentar(1);
        self.ultima = Some(b);
        let i = match modo { Modo::Bot(_) => 0, Modo::Campana => 1, Modo::Red => 2, Modo::Local => 3 };
        self.marcas.modos[i][0] += 1;
        self.anota(Tarea::Pelear);
        // En el mismo PC juegan dos personas: no cuenta como victoria de nadie.
        if modo == Modo::Local { return }
        if ganada {
            self.marcas.modos[i][1] += 1;
            self.marcas.racha += 1;
            self.marcas.mejor_racha = self.marcas.mejor_racha.max(self.marcas.racha);
            self.anota(Tarea::Ganar);
            if modo == Modo::Campana { self.anota(Tarea::Campana) }
        } else { self.marcas.racha = 0 }
    }

    pub(crate) fn puesto_de(&self, id: u32) -> Option<usize> { self.puestos.iter().position(|p| p.trabajadores.contains(&id)) }

    fn libre(&self, id: u32) -> Result<(), String> {
        let d = &self.dinos[self.buscar(id)?];
        if !d.adulto() { return Err(format!("{} todavía es una cría. Dale de comer para que crezca.", d.nombre)) }
        Ok(())
    }

    fn al_equipo(&mut self, hueco: usize, id: u32) -> Result<(), String> {
        self.libre(id)?;
        if hueco > 2 { return Err("Ese puesto no existe".into()) }
        for p in &mut self.puestos { p.trabajadores.retain(|x| *x != id) }
        // Si ya estaba en el equipo, se intercambian.
        if let Some(antes) = self.equipo.iter().position(|x| *x == id) { self.equipo[antes] = self.equipo[hueco] }
        self.equipo[hueco] = id;
        Ok(())
    }

    fn trabajar(&mut self, id: u32, puesto: Option<usize>) -> Result<(), String> {
        self.libre(id)?;
        if self.equipo.contains(&id) { return Err("Está en tu equipo de pelea. Cámbialo antes en Mazos.".into()) }
        if let Some(p) = puesto {
            if self.puestos.get(p).ok_or("Ese puesto no existe")?.trabajadores.len() >= PLAZAS { return Err("Ese puesto está completo.".into()) }
        }
        for p in &mut self.puestos { p.trabajadores.retain(|x| *x != id) }
        if let Some(p) = puesto { self.puestos[p].trabajadores.push(id) }
        Ok(())
    }

    /// Completa un puesto con adultos libres, primero los de su elemento.
    fn llenar(&mut self, puesto: usize) -> Result<(), String> {
        let m = OFICIOS.get(puesto).ok_or("Ese puesto no existe")?.elemento;
        let mut v: Vec<_> = self.dinos.iter().filter(|d| d.adulto() && !self.equipo.contains(&d.id) && self.puesto_de(d.id).is_none()).map(|d| (d.genes.cuerpo[0] != m, d.id)).collect();
        v.sort();
        let faltan = PLAZAS.saturating_sub(self.puestos[puesto].trabajadores.len());
        if faltan == 0 || v.is_empty() { return Err("No hay sitio o no quedan dinosaurios libres.".into()) }
        self.puestos[puesto].trabajadores.extend(v.into_iter().take(faltan).map(|x| x.1));
        Ok(())
    }

    fn cobrar(&mut self, puesto: usize) -> Result<Botin, String> {
        let unidad = OFICIOS.get(puesto).ok_or("Ese puesto no existe")?.segundos * NORMAL;
        let n = (self.puestos[puesto].acumulado / unidad) as u32;
        if n == 0 { return Err("Todavía no hay nada que recoger.".into()) }
        let b = match OFICIOS[puesto].elemento {
            Material::Tierra => Botin { ambar: n, ..NADA },
            Material::Rayo => Botin { energia: n, ..NADA },
            Material::Agua => Botin { conchas: n, ..NADA },
            Material::Aire if self.huevos.iter().all(|h| h.faltan == 0) => return Err("No hay huevos que calentar.".into()),
            Material::Aire => Botin { calor: n, ..NADA },
            Material::Insecto => Botin { xp: n, ..NADA },
            Material::Planta => Botin { comida: self.surtido(n), ..NADA },
        };
        self.puestos[puesto].acumulado %= unidad;
        self.recibe(b);
        self.anota(Tarea::Cobrar);
        Ok(b)
    }

    fn comprar(&mut self, a: Articulo) -> Result<Option<Botin>, String> {
        let [conchas, ambar] = a.precio();
        if self.conchas < conchas { return Err("No tienes bastantes conchas.".into()) }
        if self.ambar < ambar { return Err("No tienes bastante ámbar.".into()) }
        let mut b = NADA;
        match a {
            Articulo::Racion(m) => b.comida[m as usize] = 5,
            Articulo::Saco => b.comida = self.surtido(14),
            Articulo::Energia => { if self.energia >= ENERGIA_TOPE { return Err("Ya tienes toda la energía que cabe.".into()) } b.energia = 10 }
            Articulo::Huevo(m) => { self.cabe(&Botin { huevos: 1, ..NADA })?; self.huevo_puro(m) }
            Articulo::Calor => { if self.huevos.iter().all(|h| h.faltan == 0) { return Err("No hay huevos que calentar.".into()) } b.calor = INCUBAR }
        }
        self.conchas -= conchas;
        self.ambar -= ambar;
        self.recibe(b);
        Ok(if let Articulo::Huevo(_) = a { Some(Botin { huevos: 1, ..NADA }) } else { Some(b) })
    }

    /// Aplica una acción. `premios` son los acabados ganados en la campaña.
    pub fn hacer(&mut self, cat: &Catalogo, premios: &[String], ahora: u64, a: Accion) -> Result<Hecho, String> {
        if let Accion::Estado { desfase } = a { self.desfase = desfase.clamp(-900, 900) }
        self.avanzar(ahora);
        let mut h = Hecho::default();
        match a {
            Accion::Estado { .. } => { self.recibir(premios); }
            Accion::Comer { id, comida } => { self.alimentar(id, comida)?; self.anota(Tarea::Comer) }
            Accion::Criar { padre, madre } => { self.criar(cat, padre, madre)?; self.anota(Tarea::Criar) }
            Accion::Abrir { indice } => {
                let id = self.abrir(indice)?;
                let d = self.dinos.last().unwrap();
                self.marcas.crias += d.padres.is_some() as u32;
                self.marcas.mutantes += !d.mutaciones.is_empty() as u32;
                self.marcas.generacion = self.marcas.generacion.max(d.generacion);
                self.anota(Tarea::Abrir);
                h.nacido = Some(id);
            }
            Accion::Nombrar { id, nombre } => self.nombrar(id, &nombre)?,
            Accion::Despedir { id } => self.despedir(id)?,
            Accion::Vestir { id, skin } => {
                if !skin.is_empty() && !premios.contains(&skin) { return Err("Ese acabado aún no es tuyo.".into()) }
                let i = self.buscar(id)?;
                self.dinos[i].skin = skin;
            }
            Accion::Equipo { hueco, id } => self.al_equipo(hueco, id)?,
            Accion::Trabajo { id, puesto } => self.trabajar(id, puesto)?,
            Accion::Llenar { puesto } => self.llenar(puesto)?,
            Accion::Cobrar { puesto } => h.botin = Some(self.cobrar(puesto)?),
            Accion::Comprar { articulo } => h.botin = self.comprar(articulo)?,
            Accion::Mision { indice } => {
                let (t, _, meta, regalo) = MISIONES[*self.misiones_de_hoy().get(indice).ok_or("Esa misión no existe")?];
                if self.hoy.cobradas[indice] || self.hoy.hechos[t as usize] < meta { return Err("Esa misión no está lista.".into()) }
                self.hoy.cobradas[indice] = true;
                self.marcas.misiones += 1;
                self.recibe(regalo);
                h.botin = Some(regalo);
            }
            Accion::Pase => {
                let n = self.pase + 2;
                if n > nivel(self.xp)[0] { return Err(format!("Llega al nivel {n}.")) }
                let b = premio_pase(n);
                self.cabe(&b)?;
                self.pase += 1;
                self.recibe(b);
                h.botin = Some(b);
            }
            Accion::Carta { id } => {
                let i = self.buzon.iter().position(|n| n.id == id).ok_or("Esa carta ya no está")?;
                self.cabe(&self.buzon[i].regalo)?;
                let b = self.buzon.remove(i).regalo;
                self.recibe(b);
                h.botin = Some(b).filter(|b| *b != NADA);
            }
            Accion::Jugador { nombre } => self.jugador = recorta(&nombre)?,
        }
        Ok(h)
    }

    pub fn estado(&self) -> Estado {
        let [n, xp, pide] = nivel(self.xp);
        let hoy = self.misiones_de_hoy();
        Estado {
            granja: self.clone(), nivel: n, xp: [xp, pide], evento: self.evento(),
            misiones: (0..3).map(|i| { let (t, texto, meta, regalo) = MISIONES[hoy[i]]; MisionVista { texto, meta, llevas: self.hoy.hechos[t as usize].min(meta), regalo, cobrada: self.hoy.cobradas[i] } }).collect(),
            puestos: (0..6).map(|i| { let (o, f) = (OFICIOS[i], self.fuerza(i)); let u = o.segundos * NORMAL; PuestoVista { oficio: o, trabajadores: self.puestos[i].trabajadores.clone(), listo: self.puestos[i].acumulado / u, tope: LLENO * f / u, por_hora: (3600 * f) as f32 / u as f32 } }).collect(),
            pase: (2..=NIVEL_MAX).map(|n| PaseVista { nivel: n, regalo: premio_pase(n) }).collect(),
            energia_en: if self.energia < ENERGIA_MAX { ENERGIA_CADA - self.descanso } else { 0 },
        }
    }
}

const REGALO: &str = "Regalo del día";
