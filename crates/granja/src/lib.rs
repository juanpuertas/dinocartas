//! La granja: dinosaurios propios, comida, crías y genes. No conoce ni la interfaz ni los ficheros.
//!
//! Cada rasgo (cuerpo, cuatro piezas y núcleo) tiene dos genes: el visible y el oculto.
//! Una cría recibe un gen del padre y otro de la madre, y al azar se decide cuál se ve.
use remiendos_core::{Catalogo, Diseno, Hueco, Material, Rng};
use serde::{Deserialize, Serialize};

mod economia;
pub use economia::*;

pub const ADULTO: u8 = 3;
pub const CARINO_MAX: u8 = 5;
/// Cariño que gasta cada progenitor al criar.
pub const CARINO_CRIAR: u8 = 3;
pub const MAX_HUEVOS: usize = 6;
pub const MAX_DINOS: usize = 400;
/// Puros de cada elemento con los que se empieza.
pub const PUROS: usize = 20;
/// Las parejas que traen las variantes 5 y 6 a las granjas que empezaron sin ellas.
const NOVEDADES: usize = 12;
/// Peleas que tarda un huevo en estar listo.
pub const INCUBAR: u32 = 2;
const COMIDA_MAX: u32 = 999;
const VISIBLE: u32 = 60;
const ANTOJO: u32 = 80;
const MUTACION: u32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sexo { Macho, Hembra }

/// Dos genes de un rasgo: [visible, oculto].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Genes { pub cuerpo: [Material; 2], pub piezas: [[String; 2]; 4], pub nucleo: [String; 2] }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dino {
    pub id: u32,
    pub nombre: String,
    pub sexo: Sexo,
    pub genes: Genes,
    /// De 0 (recién nacido) a `ADULTO`.
    pub edad: u8,
    pub carino: u8,
    /// Lo último que comió: sus genes de ese elemento pasan con más facilidad.
    pub antojo: Option<Material>,
    /// [padre, madre]. Los puros no tienen.
    pub padres: Option<[u32; 2]>,
    pub generacion: u32,
    /// Rasgos que han mutado al nacer: cuerpo 0, piezas 1 a 4.
    #[serde(default)]
    pub mutaciones: Vec<u8>,
    /// Acabado de la campaña que lleva puesto.
    #[serde(default)]
    pub skin: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Huevo { pub dino: Dino, pub faltan: u32 }

/// Los campos que falten en una partida antigua toman su valor inicial.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Granja {
    pub dinos: Vec<Dino>,
    pub huevos: Vec<Huevo>,
    /// Raciones por elemento, en el orden de `Material::TODOS`.
    pub comida: [u32; 6],
    /// Premios de la campaña que ya han traído su dinosaurio.
    pub reclamados: Vec<String>,
    pub jugador: String,
    /// Ids del equipo de pelea: frente, medio y retaguardia.
    pub equipo: [u32; 3],
    pub conchas: u32,
    pub ambar: u32,
    pub xp: u32,
    pub energia: u32,
    /// Segundos hacia el próximo punto de energía.
    descanso: u64,
    /// Un puesto por elemento, en el orden de `OFICIOS`.
    pub puestos: [Puesto; 6],
    pub hoy: Hoy,
    pub buzon: Vec<Nota>,
    pub marcas: Marcas,
    /// Niveles del pase ya cobrados.
    pub pase: u32,
    /// Recompensa de la última pelea.
    pub ultima: Option<Botin>,
    /// Última vez que se puso al día, y minutos de diferencia con la hora universal.
    visto: u64,
    desfase: i64,
    siguiente: u32,
    rng: Rng,
}

/// Acabado ganado en la campaña → puro que llega a la granja: elemento, variante visible y oculta.
pub const LLEGADAS: [(&str, Material, u8, u8); 11] = [
    ("porcelana", Material::Tierra, 2, 4), ("laton", Material::Rayo, 2, 4), ("musgo", Material::Planta, 2, 4),
    ("origami", Material::Aire, 2, 4), ("vitral", Material::Agua, 2, 4), ("luciernaga", Material::Insecto, 2, 4),
    ("hilo_de_oro", Material::Insecto, 4, 3), ("jardin", Material::Planta, 4, 3), ("relojeria", Material::Rayo, 4, 3),
    ("retales", Material::Agua, 4, 3), ("medianoche", Material::Aire, 4, 3),
];

const NOMBRES: [&str; 40] = [
    "Pompón", "Croqueta", "Bruma", "Pepino", "Lenteja", "Trueno", "Miga", "Nube", "Kiwi", "Rocoso",
    "Chispita", "Botón", "Tofu", "Guisante", "Bolita", "Coral", "Musgui", "Zumbi", "Canela", "Tapón",
    "Burbuja", "Almendra", "Pelusa", "Mochi", "Dedal", "Gominola", "Brote", "Cometa", "Perla", "Tuercas",
    "Pistacho", "Arándano", "Volante", "Garbanzo", "Ámbar", "Polen", "Trébol", "Espuma", "Limón", "Festón",
];

fn minuscula(m: Material) -> String { format!("{m:?}").to_lowercase() }
fn variante(base: String, v: u8) -> String { if v <= 1 { base } else { format!("{base}_{v}") } }
fn pieza(m: Material, h: Hueco, v: u8) -> String { variante(format!("{}_{}", minuscula(m), format!("{h:?}").to_lowercase()), v) }
fn nucleo(m: Material, v: u8) -> String { variante(format!("nucleo_{}", minuscula(m)), v) }
/// Los ids empiezan por su elemento: `agua_lomo_3`, `nucleo_agua`.
fn es_de(id: &str, m: Material) -> bool { id.trim_start_matches("nucleo_").split('_').next() == Some(&minuscula(m)) }

impl Default for Granja {
    fn default() -> Self {
        Self {
            dinos: vec![], huevos: vec![], comida: [5; 6], reclamados: vec![], jugador: "Entrenador".into(), equipo: [0; 3], conchas: 300, ambar: 15, xp: 0, energia: ENERGIA_MAX, descanso: 0,
            puestos: Default::default(), hoy: Hoy::default(), buzon: vec![], marcas: Marcas::default(), pase: 0, ultima: None, visto: 0, desfase: 0, siguiente: 1, rng: Rng::new(0),
        }
    }
}

fn recorta(nombre: &str) -> Result<String, String> {
    let n: String = nombre.trim().chars().filter(|c| !c.is_control()).take(16).collect();
    if n.is_empty() { Err("Escribe un nombre.".into()) } else { Ok(n) }
}

impl Genes {
    /// Puro con las variantes de su elemento repartidas al azar.
    fn al_azar(m: Material, rng: &mut Rng) -> Self {
        let mut v = |n| rng.hasta(n) as u8 + 1;
        // Hay seis de cada pieza, salvo de Manos, que son cuatro.
        let cuantas = |h| if h == Hueco::Manos { 4 } else { 6 };
        Self { cuerpo: [m; 2], piezas: Hueco::TODOS.map(|h| [v(cuantas(h)), v(cuantas(h))].map(|x| pieza(m, h, x))), nucleo: [v(4), v(4)].map(|x| nucleo(m, x)) }
    }
    pub fn puro(m: Material, visible: u8, oculto: u8) -> Self {
        Self { cuerpo: [m; 2], piezas: Hueco::TODOS.map(|h| [visible, oculto].map(|v| pieza(m, h, v))), nucleo: [visible, oculto].map(|v| nucleo(m, v)) }
    }
    fn valido(&self, cat: &Catalogo) -> bool {
        self.piezas.iter().zip(Hueco::TODOS).all(|(g, h)| g.iter().all(|id| cat.cartas.iter().any(|c| c.id == *id && c.hueco == h)))
            && self.nucleo.iter().all(|id| cat.nucleos.iter().any(|n| n.id == *id))
    }
}

impl Dino {
    pub fn adulto(&self) -> bool { self.edad >= ADULTO }
    pub fn diseno(&self) -> Diseno {
        Diseno { nombre: self.nombre.clone(), cuerpo: self.genes.cuerpo[0], piezas: self.genes.piezas.clone().map(|g| g[0].clone()), nucleo: self.genes.nucleo[0].clone(), skin: self.skin.clone() }
    }
}

/// El gen que pasa un progenitor.
fn hereda<T: Clone>(g: &[T; 2], favorito: impl Fn(&T) -> bool, rng: &mut Rng) -> T {
    let p = match (favorito(&g[0]), favorito(&g[1])) { (true, false) => ANTOJO, (false, true) => 100 - ANTOJO, _ => VISIBLE };
    g[!rng.por_ciento(p) as usize].clone()
}
fn cruza<T: Clone>(p: &[T; 2], m: &[T; 2], fp: impl Fn(&T) -> bool, fm: impl Fn(&T) -> bool, rng: &mut Rng) -> [T; 2] {
    let mut g = [hereda(p, fp, rng), hereda(m, fm, rng)];
    if rng.por_ciento(50) { g.swap(0, 1) }
    g
}

impl Granja {
    /// Veinte puros de cada elemento, mitad machos y mitad hembras.
    pub fn nueva(semilla: u64) -> Self {
        let mut g = Self { rng: Rng::new(semilla), ..Default::default() };
        g.completar();
        g.escribir("¡Bienvenido a la granja!", "Tienes 20 dinosaurios puros de cada elemento. Ponlos a trabajar, críalos o llévalos a pelear.".into(), Botin { conchas: 200, ambar: 10, ..Default::default() });
        g
    }

    /// Trae los puros iniciales que falten y arma un equipo si no lo hay. Sirve también para granjas antiguas.
    pub fn completar(&mut self) {
        for m in Material::TODOS {
            let hay = |g: &Self, s| g.dinos.iter().filter(|d| d.padres.is_none() && d.genes.cuerpo[0] == m && d.sexo == s).count();
            for sexo in [Sexo::Macho, Sexo::Hembra] {
                for n in hay(self, sexo)..PUROS / 2 {
                    // La primera pareja lleva las piezas propias de su especie.
                    let genes = if n == 0 { Genes::puro(m, 1, if sexo == Sexo::Macho { 2 } else { 3 }) } else { Genes::al_azar(m, &mut self.rng) };
                    let d = self.crear(sexo, genes);
                    self.dinos.push(Dino { edad: ADULTO, carino: CARINO_CRIAR, ..d });
                }
            }
        }
        self.traer_novedades();
        for (i, m) in [Material::Planta, Material::Rayo, Material::Agua].into_iter().enumerate() {
            if !self.dinos.iter().any(|d| d.id == self.equipo[i]) {
                self.equipo[i] = self.dinos.iter().find(|d| d.adulto() && d.genes.cuerpo[0] == m && !self.equipo.contains(&d.id) && self.puesto_de(d.id).is_none()).map_or(0, |d| d.id);
            }
        }
    }

    /// Una pareja de cada elemento que no tenga ningún puro con las variantes 5 y 6. Los puros no se van, así que solo llegan una vez.
    fn traer_novedades(&mut self) {
        let nueva = |id: &String| id.ends_with("_5") || id.ends_with("_6");
        let mut llegan = false;
        for m in Material::TODOS {
            if self.dinos.iter().any(|d| d.padres.is_none() && d.genes.cuerpo[0] == m && d.genes.piezas.iter().flatten().any(nueva)) { continue }
            for (sexo, a, b) in [(Sexo::Macho, 5, 6), (Sexo::Hembra, 6, 5)] {
                // Manos y núcleos solo tienen cuatro.
                let genes = Genes { piezas: Hueco::TODOS.map(|h| [a, b].map(|v| pieza(m, h, if h == Hueco::Manos { v - 2 } else { v }))), ..Genes::puro(m, a - 2, b - 2) };
                let d = self.crear(sexo, genes);
                self.dinos.push(Dino { edad: ADULTO, carino: CARINO_CRIAR, ..d });
            }
            llegan = true;
        }
        if llegan {
            self.escribir("¡Cartas nuevas!", "Todas las cartas han cambiado y hay 36 piezas más. Ha llegado una pareja de cada elemento que las lleva: críala para repartirlas.".into(), Botin::default());
        }
    }

    pub fn equipo(&self) -> Result<[Diseno; 3], String> {
        let v = self.equipo.iter().map(|id| self.buscar(*id).map(|i| self.dinos[i].diseno())).collect::<Result<Vec<_>, _>>()?;
        Ok(v.try_into().expect("son tres"))
    }

    fn sexo(&mut self) -> Sexo { if self.rng.por_ciento(50) { Sexo::Macho } else { Sexo::Hembra } }

    fn nombre_nuevo(&mut self) -> String {
        const A: [&str; 14] = ["Bru", "Ki", "Mo", "Tru", "Pe", "Lu", "Za", "To", "Ni", "Ga", "Ro", "Fi", "Ta", "Bo"];
        const B: [&str; 11] = ["ma", "li", "ro", "ta", "ni", "bo", "ku", "za", "lo", "mi", "pe"];
        const C: [&str; 5] = ["", "n", "to", "ko", "s"];
        for _ in 0..60 {
            let n = if self.rng.por_ciento(35) { NOMBRES[self.rng.hasta(40)].to_string() } else { format!("{}{}{}", A[self.rng.hasta(14)], B[self.rng.hasta(11)], C[self.rng.hasta(5)]) };
            if n.starts_with("Peni") || n == "Moron" { continue }
            if !self.todos().any(|d| d.nombre == n) { return n }
        }
        format!("Dino {}", self.siguiente)
    }

    fn crear(&mut self, sexo: Sexo, genes: Genes) -> Dino {
        let nombre = self.nombre_nuevo();
        let id = self.siguiente;
        self.siguiente += 1;
        Dino { id, nombre, sexo, genes, edad: 0, carino: 0, antojo: None, padres: None, generacion: 0, mutaciones: vec![], skin: String::new() }
    }

    fn todos(&self) -> impl Iterator<Item = &Dino> { self.dinos.iter().chain(self.huevos.iter().map(|h| &h.dino)) }
    fn buscar(&self, id: u32) -> Result<usize, String> { self.dinos.iter().position(|d| d.id == id).ok_or_else(|| "Ese dinosaurio no está en la granja.".into()) }

    pub fn valida(&self, cat: &Catalogo) -> bool {
        !self.dinos.is_empty() && self.dinos.len() <= MAX_DINOS + LLEGADAS.len() + NOVEDADES && self.huevos.len() <= MAX_HUEVOS && self.todos().all(|d| d.genes.valido(cat) && d.id < self.siguiente)
    }

    /// Llegan los puros de los premios nuevos. Devuelve cuántos.
    pub fn recibir(&mut self, premios: &[String]) -> usize {
        let mut n = 0;
        for (premio, m, visible, oculto) in LLEGADAS {
            if premios.iter().any(|p| p == premio) && !self.reclamados.iter().any(|p| p == premio) {
                self.reclamados.push(premio.into());
                let sexo = self.sexo();
                let d = self.crear(sexo, Genes::puro(m, visible, oculto));
                self.escribir("Ha llegado alguien", format!("{} viene a vivir a tu granja: es el premio por lo que has conseguido en la aventura.", d.nombre), Botin { ambar: 5, ..Default::default() });
                self.dinos.push(Dino { edad: ADULTO, carino: CARINO_CRIAR, ..d });
                n += 1;
            }
        }
        n
    }

    pub fn alimentar(&mut self, id: u32, m: Material) -> Result<(), String> {
        let i = self.buscar(id)?;
        let d = &mut self.dinos[i];
        if self.comida[m as usize] == 0 { return Err("No te queda esa comida. Se consigue peleando.".into()) }
        if d.adulto() && d.carino >= CARINO_MAX && d.antojo == Some(m) { return Err(format!("{} ya está lleno.", d.nombre)) }
        self.comida[m as usize] -= 1;
        // Su propia comida le gusta el doble.
        d.carino = (d.carino + if m == d.genes.cuerpo[0] { 2 } else { 1 }).min(CARINO_MAX);
        d.edad = (d.edad + 1).min(ADULTO);
        d.antojo = Some(m);
        Ok(())
    }

    /// Por qué no pueden criar, si no pueden.
    pub fn puede_criar(&self, padre: u32, madre: u32) -> Result<(), String> {
        let (p, m) = (&self.dinos[self.buscar(padre)?], &self.dinos[self.buscar(madre)?]);
        if (p.sexo, m.sexo) != (Sexo::Macho, Sexo::Hembra) { return Err("Hacen falta un macho y una hembra.".into()) }
        for d in [p, m] {
            if !d.adulto() { return Err(format!("{} todavía es una cría. Dale de comer para que crezca.", d.nombre)) }
            if self.puesto_de(d.id).is_some() { return Err(format!("{} está trabajando.", d.nombre)) }
            if d.carino < CARINO_CRIAR { return Err(format!("{} necesita {} de cariño. Dale de comer.", d.nombre, CARINO_CRIAR)) }
        }
        let hijo = |a: &Dino, b: &Dino| a.padres.is_some_and(|x| x.contains(&b.id));
        let hermanos = p.padres.zip(m.padres).is_some_and(|(a, b)| a.iter().any(|x| b.contains(x)));
        if hijo(p, m) || hijo(m, p) || hermanos { return Err("Son familia cercana: busca otra pareja.".into()) }
        if self.huevos.len() >= MAX_HUEVOS { return Err("El nido está lleno. Abre antes un huevo.".into()) }
        if self.dinos.len() + self.huevos.len() >= MAX_DINOS { return Err("La granja está llena. Despide antes a alguno.".into()) }
        Ok(())
    }

    pub fn criar(&mut self, cat: &Catalogo, padre: u32, madre: u32) -> Result<(), String> {
        self.puede_criar(padre, madre)?;
        let (ip, im) = (self.buscar(padre)?, self.buscar(madre)?);
        let (p, m) = (self.dinos[ip].clone(), self.dinos[im].clone());
        let rng = &mut self.rng;
        let gusta = |d: &Dino| { let a = d.antojo; move |id: &String| a.is_some_and(|m| es_de(id, m)) };
        let mut genes = Genes {
            cuerpo: cruza(&p.genes.cuerpo, &m.genes.cuerpo, |x| p.antojo == Some(*x), |x| m.antojo == Some(*x), rng),
            piezas: std::array::from_fn(|i| cruza(&p.genes.piezas[i], &m.genes.piezas[i], gusta(&p), gusta(&m), rng)),
            nucleo: cruza(&p.genes.nucleo, &m.genes.nucleo, gusta(&p), gusta(&m), rng),
        };
        let mut mutaciones = vec![];
        for (i, h) in Hueco::TODOS.into_iter().enumerate() {
            if rng.por_ciento(MUTACION) {
                // Muta a otra pieza del mismo hueco, de cualquier elemento.
                let otras: Vec<_> = cat.cartas.iter().filter(|c| c.hueco == h && !genes.piezas[i].contains(&c.id)).collect();
                genes.piezas[i][0] = otras[rng.hasta(otras.len())].id.clone();
                mutaciones.push(i as u8 + 1);
            }
        }
        let sexo = if rng.por_ciento(50) { Sexo::Macho } else { Sexo::Hembra };
        let mut dino = self.crear(sexo, genes);
        dino.padres = Some([padre, madre]);
        dino.generacion = p.generacion.max(m.generacion) + 1;
        dino.mutaciones = mutaciones;
        self.huevos.push(Huevo { dino, faltan: INCUBAR });
        for i in [ip, im] { self.dinos[i].carino -= CARINO_CRIAR }
        Ok(())
    }

    /// Abre un huevo listo y devuelve el id de la cría.
    pub fn abrir(&mut self, indice: usize) -> Result<u32, String> {
        let h = self.huevos.get(indice).ok_or("Ese huevo no existe")?;
        if h.faltan > 0 { return Err("Todavía no está listo.".into()) }
        let d = self.huevos.remove(indice).dino;
        let id = d.id;
        self.dinos.push(d);
        Ok(id)
    }

    pub fn nombrar(&mut self, id: u32, nombre: &str) -> Result<(), String> {
        let n = recorta(nombre)?;
        let i = self.buscar(id)?;
        self.dinos[i].nombre = n;
        Ok(())
    }

    /// Se va de la granja. Los puros se quedan: sin ellos no se podría volver a empezar.
    pub fn despedir(&mut self, id: u32) -> Result<(), String> {
        let i = self.buscar(id)?;
        if self.dinos[i].padres.is_none() { return Err("Los puros no se pueden despedir.".into()) }
        if self.equipo.contains(&id) || self.puesto_de(id).is_some() { return Err("Está en tu equipo o trabajando.".into()) }
        self.dinos.remove(i);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cat() -> Catalogo { remiendos_content::catalogo().unwrap() }

    /// Cría, incuba y abre. Devuelve la cría.
    fn cria(g: &mut Granja, p: u32, m: u32) -> Dino {
        for id in [p, m] { let i = g.buscar(id).unwrap(); g.dinos[i].carino = CARINO_MAX; g.dinos[i].edad = ADULTO }
        g.criar(&cat(), p, m).unwrap();
        g.puestos = Default::default();
        for _ in 0..INCUBAR { assert!(g.abrir(0).is_err()); g.pelea(Modo::Bot(1), true) }
        let id = g.abrir(0).unwrap();
        g.dinos.iter().find(|d| d.id == id).unwrap().clone()
    }

    /// Un puro por elemento y sexo, elegido por posición.
    fn de(g: &Granja, m: Material, s: Sexo) -> u32 { g.dinos.iter().find(|d| d.genes.cuerpo[0] == m && d.sexo == s && d.padres.is_none()).unwrap().id }
    use Material::*;
    use Sexo::*;

    #[test]
    fn empieza_con_veinte_puros_de_cada_elemento() {
        let g = Granja::nueva(1);
        assert!(g.valida(&cat()));
        assert_eq!(g.dinos.len(), 120);
        for m in Material::TODOS {
            let v: Vec<_> = g.dinos.iter().filter(|d| d.genes.cuerpo == [m; 2]).collect();
            assert!(v.len() == 20 && v.iter().filter(|d| d.sexo == Macho).count() == 10);
            assert!(v.iter().all(|d| d.adulto() && d.genes.piezas.iter().flatten().all(|p| es_de(p, m))));
            let distintos: std::collections::HashSet<_> = v.iter().map(|d| format!("{:?}", d.diseno().piezas)).collect();
            assert!(distintos.len() >= 15, "solo {} distintos", distintos.len());
        }
        let nombres: std::collections::HashSet<_> = g.dinos.iter().map(|d| &d.nombre).collect();
        assert_eq!(nombres.len(), 120);
        for d in g.equipo().unwrap() { cat().construir(&d).unwrap(); }
    }

    #[test]
    fn a_una_granja_antigua_llegan_las_piezas_nuevas() {
        let mut g = Granja::nueva(4);
        for d in &mut g.dinos { d.genes = Genes::puro(d.genes.cuerpo[0], 1, 2) }
        g.completar();
        assert!(g.dinos.len() == 132 && g.valida(&cat()));
        for c in cat().cartas.iter().filter(|c| c.id.ends_with("_5") || c.id.ends_with("_6")) {
            assert!(g.dinos.iter().any(|d| d.genes.piezas.iter().any(|p| p[0] == c.id)), "nadie enseña {}", c.id);
        }
        let cartas = g.buzon.len();
        g.completar();
        assert_eq!((g.dinos.len(), g.buzon.len()), (132, cartas));
    }
    #[test]
    fn una_granja_antigua_se_completa() {
        let mut g = Granja::nueva(2);
        let (pa, ma) = (de(&g, Tierra, Macho), de(&g, Planta, Hembra));
        let hijo = cria(&mut g, pa, ma);
        g.dinos.retain(|d| d.id < 30 || d.id == hijo.id);
        let mut v = serde_json::to_value(&g).unwrap();
        for k in ["equipo", "conchas", "ambar", "xp", "energia", "descanso", "puestos", "hoy", "buzon", "marcas", "pase", "ultima", "visto", "desfase", "jugador"] { v.as_object_mut().unwrap().remove(k); }
        v["dinos"].as_array_mut().unwrap().iter_mut().for_each(|d| { d.as_object_mut().unwrap().remove("skin"); });
        let mut g: Granja = serde_json::from_value(v).unwrap();
        g.completar();
        assert!(g.valida(&cat()) && g.dinos.len() == 121 && g.dinos.contains(&hijo) && g.equipo().is_ok());
        g.completar();
        assert_eq!(g.dinos.len(), 121);
        assert!(!serde_json::from_str::<Granja>("{}").unwrap().valida(&cat()));
    }

    #[test]
    fn cada_gen_viene_de_un_progenitor() {
        let c = cat();
        let mut g = Granja::nueva(5);
        let (pa, ma) = (de(&g, Tierra, Macho), de(&g, Planta, Hembra));
        let gen = |g: &Granja, id| g.dinos[g.buscar(id).unwrap()].genes.clone();
        let mut mutadas = 0;
        for _ in 0..200 {
            let d = cria(&mut g, pa, ma);
            let (p, m) = (gen(&g, pa), gen(&g, ma));
            assert_eq!((d.padres, d.generacion, d.edad), (Some([pa, ma]), 1, 0));
            assert!(d.genes.cuerpo.contains(&Tierra) && d.genes.cuerpo.contains(&Planta));
            for i in 0..4 {
                if d.mutaciones.contains(&(i as u8 + 1)) { mutadas += 1; continue }
                let [a, b] = &d.genes.piezas[i];
                assert!((p.piezas[i].contains(a) && m.piezas[i].contains(b)) || (m.piezas[i].contains(a) && p.piezas[i].contains(b)));
            }
            c.construir(&d.diseno()).unwrap();
            g.despedir(d.id).unwrap();
        }
        assert!((30..90).contains(&mutadas), "{mutadas} mutaciones de 800");
    }

    #[test]
    fn la_comida_influye_en_los_genes() {
        let mut g = Granja::nueva(9);
        let (pa, ma) = (de(&g, Tierra, Macho), de(&g, Planta, Hembra));
        let hibrido = cria(&mut g, pa, ma);
        let i = g.buscar(hibrido.id).unwrap();
        g.dinos[i].sexo = Macho;
        let agua = de(&g, Agua, Hembra);
        let mut cuenta = |antojo| {
            let i = g.buscar(hibrido.id).unwrap();
            g.dinos[i].antojo = antojo;
            (0..300).filter(|_| {
                let d = cria(&mut g, hibrido.id, agua);
                g.despedir(d.id).unwrap();
                d.genes.cuerpo.contains(&Planta)
            }).count()
        };
        let (planta, tierra) = (cuenta(Some(Planta)), cuenta(Some(Tierra)));
        assert!(planta > 210 && tierra < 90, "{planta} {tierra}");
    }

    #[test]
    fn criar_tiene_condiciones() {
        let c = cat();
        let mut g = Granja::nueva(3);
        let (p, m, o) = (de(&g, Tierra, Macho), de(&g, Insecto, Hembra), de(&g, Aire, Hembra));
        assert!(g.criar(&c, p, de(&g, Rayo, Macho)).is_err(), "dos machos");
        g.hacer(&c, &[], 10, Accion::Trabajo { id: m, puesto: Some(0) }).unwrap();
        assert!(g.criar(&c, p, m).is_err(), "trabaja");
        g.hacer(&c, &[], 10, Accion::Trabajo { id: m, puesto: None }).unwrap();
        g.criar(&c, p, m).unwrap();
        assert!(g.criar(&c, p, o).is_err(), "sin cariño");
        g.huevos.clear();
        let a = cria(&mut g, p, m);
        let i = g.buscar(a.id).unwrap();
        g.dinos[i].sexo = Macho;
        assert!(g.puede_criar(a.id, o).is_err(), "todavía es una cría");
        g.dinos[i].edad = ADULTO; g.dinos[i].carino = 5;
        let j = g.buscar(m).unwrap();
        g.dinos[j].carino = 5;
        assert!(g.puede_criar(a.id, m).is_err(), "es su madre");
        g.puede_criar(a.id, o).unwrap();
        assert!(g.despedir(p).is_err());
    }

    #[test]
    fn comer_hace_crecer_y_gasta() {
        let mut g = Granja::nueva(4);
        let (pa, ma) = (de(&g, Tierra, Macho), de(&g, Rayo, Hembra));
        let d = cria(&mut g, pa, ma);
        g.comida = [2, 1, 0, 0, 0, 0];
        for m in [Tierra, Tierra, Rayo] { g.alimentar(d.id, m).unwrap() }
        let i = g.buscar(d.id).unwrap();
        assert!(g.dinos[i].adulto() && g.dinos[i].carino >= 4 && g.dinos[i].antojo == Some(Rayo));
        assert_eq!(g.comida, [0; 6]);
        assert!(g.alimentar(d.id, Agua).is_err());
    }

    #[test]
    fn la_campana_trae_puros_una_sola_vez() {
        let mut g = Granja::nueva(4);
        let premios = LLEGADAS.map(|l| l.0.to_string());
        assert_eq!([g.recibir(&premios[..1]), g.recibir(&premios), g.recibir(&premios)], [1, 10, 0]);
        assert!(g.dinos.len() == 131 && g.valida(&cat()));
        let copia: Granja = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(copia.dinos, g.dinos);
    }

    const DIA: u64 = 86400;

    #[test]
    fn trabajar_produce_con_el_tiempo() {
        let c = cat();
        let mut g = Granja::nueva(4);
        // Un día en que el evento no sea de Agua ni de Tierra.
        let t0 = DIA * (0..6).map(|i| 1000 + i).find(|d| ![0, 2].contains(&(d % 6))).unwrap() + 100;
        g.hacer(&c, &[], t0, Accion::Estado { desfase: 0 }).unwrap();
        assert!(g.hacer(&c, &[], t0, Accion::Cobrar { puesto: 2 }).is_err());
        g.hacer(&c, &[], t0, Accion::Llenar { puesto: 2 }).unwrap();
        assert_eq!(g.puestos[2].trabajadores.len(), PLAZAS);
        assert!(g.puestos[2].trabajadores.iter().all(|id| g.dinos[g.buscar(*id).unwrap()].genes.cuerpo[0] == Agua && !g.equipo.contains(id)));
        // Cuatro de Agua a 1,5 durante una hora: 4 × 1,5 × 3600 / 120.
        let antes = g.conchas;
        let b = g.hacer(&c, &[], t0 + 3600, Accion::Cobrar { puesto: 2 }).unwrap().botin.unwrap();
        assert_eq!((b.conchas, g.conchas - antes), (180, 180));
        // Se llena a las ocho horas, y atrasar el reloj no da nada.
        g.hacer(&c, &[], t0 + 3600 + 12 * 3600, Accion::Estado { desfase: 0 }).unwrap();
        assert_eq!(g.puestos[2].acumulado / 1200, 1440);
        let quieto = g.puestos[2].acumulado;
        g.hacer(&c, &[], t0, Accion::Estado { desfase: 0 }).unwrap();
        assert_eq!(g.puestos[2].acumulado, quieto);
    }

    #[test]
    fn el_equipo_no_trabaja_y_se_intercambia() {
        let c = cat();
        let mut g = Granja::nueva(4);
        let [a, b, x] = g.equipo;
        assert!(g.hacer(&c, &[], 5, Accion::Trabajo { id: a, puesto: Some(0) }).is_err());
        g.hacer(&c, &[], 5, Accion::Equipo { hueco: 0, id: b }).unwrap();
        assert_eq!(g.equipo, [b, a, x]);
        g.hacer(&c, &[], 5, Accion::Llenar { puesto: 0 }).unwrap();
        let obrero = g.puestos[0].trabajadores[0];
        g.hacer(&c, &[], 5, Accion::Equipo { hueco: 2, id: obrero }).unwrap();
        assert!(g.equipo[2] == obrero && g.puesto_de(obrero).is_none());
    }

    #[test]
    fn peleas_energia_misiones_nivel_y_tienda() {
        let c = cat();
        let mut g = Granja::nueva(4);
        let hacer = |g: &mut Granja, a| g.hacer(&c, &[], DIA * 2000, a);
        hacer(&mut g, Accion::Estado { desfase: 0 }).unwrap();
        assert_eq!(g.buzon.len(), 2);
        for id in g.buzon.iter().map(|n| n.id).collect::<Vec<_>>() { hacer(&mut g, Accion::Carta { id }).unwrap(); }
        g.pelea(Modo::Campana, true);
        assert!(g.energia == 19 && g.ultima.unwrap().conchas == 55 && g.ultima.unwrap().ambar == 2);
        g.energia = 0;
        g.pelea(Modo::Campana, true);
        assert!(g.ultima.unwrap().conchas == 28 && g.ultima.unwrap().ambar == 0);
        g.pelea(Modo::Bot(0), false);
        assert_eq!((g.marcas.modos[1], g.marcas.racha, g.marcas.mejor_racha), ([2, 2], 0, 2));
        // Con todo hecho, las tres misiones se cobran una vez cada una.
        g.hoy.hechos = [9; 7];
        for indice in 0..3 { hacer(&mut g, Accion::Mision { indice }).unwrap(); assert!(hacer(&mut g, Accion::Mision { indice }).is_err()); }
        // Al día siguiente vuelven a cero, y la energía se ha recuperado.
        g.hacer(&c, &[], DIA * 2001, Accion::Estado { desfase: 0 }).unwrap();
        assert!(g.hoy.hechos == [0; 7] && !g.hoy.cobradas[0] && g.energia >= ENERGIA_MAX);
        assert_eq!((nivel(0), nivel(60), nivel(159), nivel(160)), ([1, 0, 60], [2, 0, 100], [2, 99, 100], [3, 0, 140]));
        g.xp = 60;
        g.pase = 0;
        g.hacer(&c, &[], DIA * 2001, Accion::Pase).unwrap();
        assert!(g.hacer(&c, &[], DIA * 2001, Accion::Pase).is_err());
        g.ambar = 25;
        g.hacer(&c, &[], DIA * 2001, Accion::Comprar { articulo: Articulo::Huevo(Rayo) }).unwrap();
        assert!(g.ambar == 0 && g.huevos[0].dino.genes.cuerpo == [Rayo; 2]);
        assert!(g.hacer(&c, &[], DIA * 2001, Accion::Comprar { articulo: Articulo::Calor }).is_err());
        assert!(g.hacer(&c, &[], DIA * 2001, Accion::Vestir { id: 1, skin: "laton".into() }).is_err());
        g.hacer(&c, &["laton".into()], DIA * 2001, Accion::Vestir { id: 1, skin: "laton".into() }).unwrap();
        serde_json::to_string(&g.estado()).unwrap();
    }
}
