use crate::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub const MAX_MANO: usize = 10;
pub const MAX_ENERGIA: u32 = 10;
pub const RONDA_DESGASTE: u32 = 10;
const ESCUDO_COSTURA: u32 = 15;
/// Porcentaje de la vida actual que tiene que hacer un golpe para tumbar sin pasar por last stand.
pub const MORTAL: u32 = 120;
const ANIMO: u32 = 15;
/// Vida que quita al cerrar la ronda cada acumulación de Envenenado.
const VENENO: u32 = 10;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Criatura {
    pub nombre: String,
    pub cuerpo: Material,
    pub cartas: [Arc<Carta>; 4],
    pub nucleo: Arc<Nucleo>,
    pub vida: u32,
    pub vida_max: u32,
    /// Barras de last stand que quedan. Solo las hay con la vida a cero.
    #[serde(default)]
    pub barras: u32,
    pub escudo: u32,
    pub estados: [u8; Estado::CUANTOS],
    /// Dibujo especial (jefes). Vacío: el dinosaurio de su material.
    #[serde(default)]
    pub aspecto: String,
    #[serde(default)]
    pub skin: String,
}

/// Reglas propias de un combate de campaña.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Regla {
    /// Cada tantas rondas caen rocas sobre la criatura más adelantada de cada equipo.
    Desprendimiento { cada: u32, dano: u32 },
    /// El jefe (rival 0) se agrieta al bajar de 2/3 y de 1/3 de vida: recompone a sus compañeros caídos a media vida.
    Grietas,
    /// El jefe (rival 0) gana presión cada ronda y al llegar al tope suelta vapor sobre todo tu equipo.
    /// Si al cerrar la ronda te queda energía para la válvula, se gasta y la presión no sube.
    Presion { tope: u32, dano: u32, valvula: u32 },
    /// El equipo que guarda más energía que el límite recibe una descarga en su criatura más adelantada.
    Sobrecarga { limite: u32, dano: u32 },
    /// Cada tantas rondas, los dos equipos pierden energía.
    Apagon { cada: u32, energia: u32 },
    /// La jefa (rival 0) se cura por cada criatura tuya con estados negativos al cerrar la ronda.
    /// Además, cada tantas rondas deshilacha a la que más vida tenga.
    Liquen { cada: u32, cura: u32 },
    /// Cada tantas rondas, todas las criaturas vivas se curan.
    Riego { cada: u32, cura: u32 },
    /// Cada tantas rondas, la criatura más adelantada de cada equipo recibe un estado.
    Polen { cada: u32, estado: Estado, rondas: u8 },
    /// Cada tantas rondas gira el viento. Con el viento en contra, los más lentos actúan primero.
    Viento { cada: u32 },
    /// La Veleta (rival 0) sopla al cerrar la ronda: a tu más lento con viento a favor, a tu más rápido en contra.
    Veleta { dano: u32 },
    /// Al cerrar la ronda, quien guarde más cartas que el límite pierde las más antiguas.
    Rafaga { limite: usize },
    /// Cada tantas rondas, la criatura más adelantada de cada equipo pasa al fondo.
    Marea { cada: u32 },
    /// Todos tienen más probabilidad de crítico.
    Cristalina { critico: u32 },
    /// El jefe (rival 0) empieza cada ronda con escudo, salvo que en la anterior recibiera un crítico.
    Calma { escudo: u32 },
    /// Cada combo distinto de un equipo daña a la criatura más adelantada del otro.
    Telar { dano: u32 },
    /// Si tu equipo no logra tantos combos distintos en la ronda, la jefa (rival 0) se cura y enreda a tu criatura más sana.
    Nudos { combos: usize, cura: u32 },
}

impl Criatura {
    pub fn new(nombre: String, cuerpo: Material, cartas: [Arc<Carta>; 4], nucleo: Arc<Nucleo>) -> Self {
        let v = cuerpo.atributos().vida * 10;
        Self { nombre, cuerpo, cartas, nucleo, vida: v, vida_max: v, barras: 0, escudo: 0, estados: [0; Estado::CUANTOS], aspecto: String::new(), skin: String::new() }
    }
    pub fn viva(&self) -> bool { self.vida > 0 || self.barras > 0 }
    pub fn last_stand(&self) -> bool { self.vida == 0 && self.barras > 0 }
    pub fn moral(&self) -> u32 {
        (self.cuerpo.atributos().moral
            + if let Pasiva::Moral(n) = self.nucleo.pasiva { n } else { 0 }
            + if self.tiene(Estado::Animado) { ANIMO } else { 0 })
            .saturating_sub(if self.tiene(Estado::Desanimado) { ANIMO } else { 0 })
    }
    /// Estadísticas de ahora mismo, con núcleo y estados.
    pub fn atributos(&self) -> Atributos {
        let moral = self.moral();
        Atributos { vida: self.vida_max, velocidad: self.velocidad(), skill: self.cuerpo.atributos().skill, moral, barras: barras_por_moral(moral) }
    }
    pub fn tiene(&self, e: Estado) -> bool { self.estados[e as usize] > 0 }
    pub fn velocidad(&self) -> u32 {
        let mut v = self.cuerpo.atributos().velocidad;
        if let Pasiva::Veloz(n) = self.nucleo.pasiva {
            v += n;
        }
        if self.tiene(Estado::Ligero) { v = v * 120 / 100 }
        if self.tiene(Estado::Empapado) { v - 15 } else { v }
    }
    pub fn herida(&self) -> bool { self.vida * 2 < self.vida_max }
    pub fn negativos(&self) -> u32 { Estado::TODOS.iter().filter(|e| e.es_negativo() && self.tiene(**e)).count() as u32 }
    /// Algún estado le impide elegir esa carta.
    pub fn bloqueada(&self, k: &Carta) -> bool {
        (k.hueco == Hueco::Manos && self.tiene(Estado::Enredado))
            || (k.hueco == Hueco::Cabeza && self.tiene(Estado::Mareado))
            || (k.accion == Accion::Cuerpo && self.tiene(Estado::Entumecido))
            || (k.accion == Accion::Distancia && self.tiene(Estado::Cegado))
    }
    fn limpiar(&mut self) -> bool {
        let hay = self.negativos() > 0;
        Estado::TODOS.into_iter().filter(|e| e.es_negativo()).for_each(|e| self.estados[e as usize] = 0);
        hay
    }
    fn gastar(&mut self, e: Estado) -> bool {
        let hay = self.tiene(e);
        self.estados[e as usize] = self.estados[e as usize].saturating_sub(1);
        hay
    }
}

/// Lo que pasa con una criatura durante la ronda.
#[derive(Clone, Debug, Default)]
struct Guardia {
    robo: u32,
    roto: bool,
    golpeada: bool,
    /// Efectos que duran toda la ronda, y si ya se han usado los que solo valen una vez.
    activos: Vec<(Efecto, bool)>,
    /// Copias que juega de cada hueco.
    juega: [u32; 4],
}

/// Copia concreta de una carta dentro del mazo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Copia { pub id: u32, pub criatura: usize, pub hueco: usize }

#[derive(Clone, Debug)]
pub struct Lado {
    pub criaturas: [Criatura; 3],
    pub energia: u32,
    pub mano: Vec<Copia>,
    mazo: Vec<Copia>,
    descarte: Vec<Copia>,
}

impl Lado {
    pub fn carta(&self, c: &Copia) -> &Carta { &self.criaturas[c.criatura].cartas[c.hueco] }
    pub fn vivas(&self) -> usize { self.criaturas.iter().filter(|c| c.viva()).count() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Resultado { Gana(usize), Empate }

impl Resultado {
    fn voltear(self) -> Self {
        match self {
            Self::Gana(l) => Self::Gana(l ^ 1),
            Self::Empate => Self::Empate,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Combo { Puntada, Costura, Contraste, Relevo, ObraMaestra }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo")]
pub enum Evento {
    Ronda { numero: u32 },
    Orden { turnos: Vec<(usize, usize)> },
    Escudo { lado: usize, criatura: usize, cantidad: u32 },
    Juega { lado: usize, criatura: usize, carta: String },
    Falla { lado: usize, criatura: usize, carta: String },
    /// `escudo` es el que le queda.
    Golpe { lado: usize, criatura: usize, bloqueado: u32, dano: u32, escudo: u32, critico: bool, ventaja: u32 },
    Combo { lado: usize, criatura: usize, combo: Combo },
    Estado { lado: usize, criatura: usize, estado: Estado, cantidad: u8 },
    Cura { lado: usize, criatura: usize, cantidad: u32 },
    Desgaste { lado: usize, criatura: usize, dano: u32 },
    Espinas { lado: usize, criatura: usize, dano: u32 },
    Limpia { lado: usize, criatura: usize },
    /// Vida que pierde por su propia carta.
    Esfuerzo { lado: usize, criatura: usize, dano: u32 },
    /// Cartas que un equipo pierde de la mano.
    Descarta { lado: usize, cantidad: usize },
    Rocas { lado: usize, criatura: usize, dano: u32 },
    Grieta { lado: usize, criatura: usize },
    Presion { nivel: u32, tope: u32 },
    Valvula { energia: u32 },
    Vapor { lado: usize, criatura: usize, dano: u32 },
    Descarga { lado: usize, criatura: usize, dano: u32 },
    Apagon,
    Recompone { lado: usize, criatura: usize, vida: u32 },
    Viento { contra: bool },
    Soplo { lado: usize, criatura: usize, dano: u32 },
    Vuela { lado: usize, cantidad: usize },
    /// Quién va ahora delante en cada equipo.
    Marea { frente: [usize; 2] },
    RompeCalma { lado: usize, criatura: usize },
    Hilos { lado: usize, criatura: usize, dano: u32 },
    Nudos { combos: usize, meta: usize },
    Energia { lado: usize, cambio: i32 },
    Roba { lado: usize, cantidad: usize },
    LastStand { lado: usize, criatura: usize, barras: u32 },
    Barras { lado: usize, criatura: usize, quedan: u32 },
    Caida { lado: usize, criatura: usize },
    Fin { resultado: Resultado },
}

impl Evento {
    /// El mismo suceso visto desde el otro lado de la mesa.
    pub fn voltear(mut self) -> Self {
        match &mut self {
            Self::Ronda { .. } | Self::Presion { .. } | Self::Valvula { .. } | Self::Apagon | Self::Viento { .. } | Self::Nudos { .. } => {}
            Self::Marea { frente } => frente.swap(0, 1),
            Self::Orden { turnos } => turnos.iter_mut().for_each(|t| t.0 ^= 1),
            Self::Fin { resultado } => *resultado = resultado.voltear(),
            Self::Escudo { lado, .. } | Self::Juega { lado, .. } | Self::Falla { lado, .. } | Self::Golpe { lado, .. }
            | Self::Combo { lado, .. } | Self::Estado { lado, .. } | Self::Cura { lado, .. } | Self::Desgaste { lado, .. } | Self::Espinas { lado, .. }
            | Self::Limpia { lado, .. } | Self::Esfuerzo { lado, .. } | Self::Descarta { lado, .. } | Self::Rocas { lado, .. } | Self::Grieta { lado, .. } | Self::Vapor { lado, .. } | Self::Descarga { lado, .. } | Self::Recompone { lado, .. } | Self::Soplo { lado, .. } | Self::Vuela { lado, .. }
            | Self::RompeCalma { lado, .. } | Self::Hilos { lado, .. } | Self::Energia { lado, .. } | Self::Roba { lado, .. } | Self::LastStand { lado, .. } | Self::Barras { lado, .. } | Self::Caida { lado, .. } => *lado ^= 1,
        }
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ErrorPlan { Terminado, CartaAjena, Repetida, SinEnergia, DemasiadasCartas, Bloqueada }

/// Lo único que un jugador puede saber. Es lo que se manda a la interfaz y, más adelante, por red.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Vista {
    pub ronda: u32,
    pub lado: usize,
    pub criaturas: [[Criatura; 3]; 2],
    pub energia: [u32; 2],
    pub mano: Vec<Copia>,
    /// Ids de la mano que algún estado impide usar en esta ronda.
    #[serde(default)]
    pub bloqueadas: Vec<u32>,
    pub cartas_rival: usize,
    pub resultado: Option<Resultado>,
    /// Presión del jefe: nivel y tope.
    #[serde(default)]
    pub presion: Option<[u32; 2]>,
    /// Si hay viento, si sopla en contra (los lentos primero).
    #[serde(default)]
    pub viento: Option<bool>,
    /// Quién va delante en cada equipo; los demás siguen en orden.
    #[serde(default)]
    pub frente: [usize; 2],
    /// Si hay calma, si sigue intacta.
    #[serde(default)]
    pub calma: Option<bool>,
    /// Combos distintos que hay que lograr cada ronda.
    #[serde(default)]
    pub nudos: Option<usize>,
    /// Estadísticas actuales de cada criatura.
    #[serde(default)]
    pub atributos: [[Atributos; 3]; 2],
    /// Turnos previstos si todas juegan. Las cartas pueden cambiarlos y los empates exactos se sortean.
    #[serde(default)]
    pub orden: Vec<(usize, usize)>,
}

impl Vista {
    /// Deja al jugador invitado como lado 0, para que siempre se vea a la izquierda.
    pub fn voltear(mut self) -> Self {
        self.lado ^= 1;
        self.criaturas.swap(0, 1);
        self.atributos.swap(0, 1);
        self.energia.swap(0, 1);
        self.frente.swap(0, 1);
        self.orden.iter_mut().for_each(|t| t.0 ^= 1);
        self.resultado = self.resultado.map(Resultado::voltear);
        self
    }
}

#[derive(Clone, Debug)]
pub struct Combate {
    pub lados: [Lado; 2],
    pub ronda: u32,
    pub resultado: Option<Resultado>,
    reglas: Vec<Regla>,
    /// Grietas que ya ha sufrido el jefe.
    grietas: u32,
    presion: u32,
    frente: [usize; 2],
    calma_rota: bool,
    /// Quién actúa el primero y el último en la ronda.
    extremos: [(usize, usize); 2],
    /// Lo que pasa con cada criatura durante la ronda en curso.
    guardia: [[Guardia; 3]; 2],
    rng: Rng,
}

/// Combos diferentes que ha hecho un equipo en la ronda.
fn combos_distintos(ev: &[Evento], de: usize) -> usize {
    let mut vistos: Vec<Combo> = vec![];
    for e in ev {
        if let Evento::Combo { lado, combo, .. } = e {
            if *lado == de && !vistos.contains(combo) { vistos.push(*combo) }
        }
    }
    vistos.len()
}

impl Combate {
    pub fn new(equipos: [[Criatura; 3]; 2], semilla: u64) -> Self {
        let mut rng = Rng::new(semilla);
        let lados = equipos.map(|criaturas| {
            let mut mazo: Vec<_> = (0..24)
                .map(|i| Copia { id: i as u32, criatura: i / 8, hueco: i % 4 })
                .collect();
            rng.barajar(&mut mazo);
            Lado { criaturas, energia: 3, mano: vec![], mazo, descarte: vec![] }
        });
        let mut c = Self { lados, ronda: 1, resultado: None, reglas: vec![], grietas: 0, presion: 0, frente: [0; 2], calma_rota: false, extremos: [(0, 0); 2], guardia: Default::default(), rng };
        c.robar(0, 6);
        c.robar(1, 6);
        c
    }

    pub fn con_reglas(mut self, reglas: Vec<Regla>) -> Self {
        self.reglas = reglas;
        self
    }

    pub fn vista(&self, lado: usize) -> Vista {
        Vista {
            ronda: self.ronda,
            lado,
            criaturas: [self.lados[0].criaturas.clone(), self.lados[1].criaturas.clone()],
            atributos: [0, 1].map(|l| [0, 1, 2].map(|i| self.lados[l].criaturas[i].atributos())),
            energia: [self.lados[0].energia, self.lados[1].energia],
            mano: self.lados[lado].mano.clone(),
            bloqueadas: { let l = &self.lados[lado]; l.mano.iter().filter(|k| l.criaturas[k.criatura].bloqueada(l.carta(k))).map(|k| k.id).collect() },
            cartas_rival: self.lados[1 - lado].mano.len(),
            resultado: self.resultado,
            presion: self.reglas.iter().find_map(|r| match r {
                Regla::Presion { tope, .. } => Some([self.presion, *tope]),
                _ => None,
            }),
            orden: self.orden_previsto(),
            viento: self.contraviento(self.ronda),
            frente: self.frente,
            calma: self.reglas.iter().any(|r| matches!(r, Regla::Calma { .. })).then_some(!self.calma_rota),
            nudos: self.reglas.iter().find_map(|r| if let Regla::Nudos { combos, .. } = r { Some(*combos) } else { None }),
        }
    }

    fn orden_previsto(&self) -> Vec<(usize, usize)> {
        let contra = self.contraviento(self.ronda) == Some(true);
        let mut orden: Vec<_> = (0..6).map(|n| (n / 3, n % 3)).filter(|&(l, i)| self.lados[l].criaturas[i].viva()).collect();
        orden.sort_by_key(|&(l, i)| {
            let c = &self.lados[l].criaturas[i];
            (if contra { c.velocidad() as i32 } else { -(c.velocidad() as i32) }, c.vida)
        });
        orden
    }

    fn contraviento(&self, ronda: u32) -> Option<bool> {
        self.reglas.iter().find_map(|r| if let Regla::Viento { cada } = r { Some((ronda - 1) / cada % 2 == 1) } else { None })
    }

    /// Criaturas vivas de un equipo, de la más adelantada a la más retrasada.
    fn fila(&self, lado: usize) -> impl Iterator<Item = usize> + '_ {
        (0..3).map(move |k| (self.frente[lado] + k) % 3).filter(move |&i| self.lados[lado].criaturas[i].viva())
    }

    /// Copia para que un bot "imagine" el futuro sin hacer trampas: rebaraja todo
    /// lo que `lado` no puede conocer (mano y mazo rival, mazo propio y azar).
    pub fn imaginar(&self, lado: usize, semilla: u64) -> Self {
        let mut c = self.clone();
        c.rng = Rng::new(semilla);
        let rival = &mut c.lados[1 - lado];
        let n = rival.mano.len();
        let mut ocultas: Vec<_> = rival.mano.drain(..).chain(rival.mazo.drain(..)).collect();
        c.rng.barajar(&mut ocultas);
        rival.mazo = ocultas.split_off(n);
        rival.mano = ocultas;
        c.rng.barajar(&mut c.lados[lado].mazo);
        c
    }

    pub fn validar(&self, lado: usize, plan: &[u32]) -> Result<(), ErrorPlan> {
        if self.resultado.is_some() {
            return Err(ErrorPlan::Terminado);
        }
        let l = &self.lados[lado];
        let (mut coste, mut por_criatura) = (0, [0; 3]);
        for (i, id) in plan.iter().enumerate() {
            if plan[..i].contains(id) {
                return Err(ErrorPlan::Repetida);
            }
            let c = l.mano.iter().find(|c| c.id == *id).ok_or(ErrorPlan::CartaAjena)?;
            if l.criaturas[c.criatura].bloqueada(l.carta(c)) {
                return Err(ErrorPlan::Bloqueada);
            }
            coste += l.carta(c).coste;
            por_criatura[c.criatura] += 1;
            if por_criatura[c.criatura] > 4 {
                return Err(ErrorPlan::DemasiadasCartas);
            }
        }
        if coste > l.energia { Err(ErrorPlan::SinEnergia) } else { Ok(()) }
    }

    /// Resuelve una ronda. Si algún plan no es válido, no cambia nada.
    pub fn resolver(&mut self, planes: [&[u32]; 2]) -> Result<Vec<Evento>, ErrorPlan> {
        self.validar(0, planes[0])?;
        self.validar(1, planes[1])?;
        let mut ev = vec![Evento::Ronda { numero: self.ronda }];
        let mut jugadas: [[Vec<usize>; 3]; 2] = Default::default();
        self.guardia = Default::default();
        for l in 0..2 {
            let lado = &mut self.lados[l];
            for id in planes[l] {
                let pos = lado.mano.iter().position(|c| c.id == *id).unwrap();
                let c = lado.mano.remove(pos);
                let k = lado.carta(&c);
                let coste = k.coste;
                let g = &mut self.guardia[l][c.criatura];
                g.activos.extend(k.efectos.iter().filter(|e| e.dura_la_ronda()).map(|e| (e.clone(), false)));
                g.juega[c.hueco] += 1;
                lado.energia -= coste;
                jugadas[l][c.criatura].push(c.hueco);
                lado.descarte.push(c);
            }
        }

        let contra = self.contraviento(self.ronda) == Some(true);
        let azar: [u64; 6] = std::array::from_fn(|_| self.rng.siguiente());
        let mut orden: Vec<_> = (0..6)
            .map(|n| (n / 3, n % 3))
            .filter(|&(l, i)| !jugadas[l][i].is_empty())
            .map(|(l, i)| {
                let c = &self.lados[l].criaturas[i];
                let antes = jugadas[l][i].iter().any(|&h| c.cartas[h].efectos.iter().any(|e| matches!(e, Efecto::PrimeroSi(x) if self.cumple(x, l, i, None, &c.cartas[h]))));
                (!antes, if contra { c.velocidad() as i32 } else { -(c.velocidad() as i32) }, c.vida, azar[l * 3 + i], l, i)
            })
            .collect();
        orden.sort();
        ev.push(Evento::Orden { turnos: orden.iter().map(|o| (o.4, o.5)).collect() });
        if let (Some(a), Some(b)) = (orden.first(), orden.last()) { self.extremos = [(a.4, a.5), (b.4, b.5)] }

        for l in 0..2 {
            self.preparar(l, &jugadas[l], &mut ev);
        }
        self.calma_rota = false;

        let mut ultimo_golpe: [Option<(usize, usize)>; 2] = [None; 2]; // (autor, blanco)
        'turnos: for (_, _, _, _, l, i) in orden {
            // Las cartas gratis no cuentan para los combos por cantidad: si no, siempre compensaría llevarlas.
            let de_pago = jugadas[l][i].iter().filter(|&&h| self.lados[l].criaturas[i].cartas[h].coste > 0).count();
            for &h in &jugadas[l][i] {
                if !self.lados[l].criaturas[i].viva() {
                    continue 'turnos;
                }
                let apurada = self.lados[l].criaturas[i].last_stand();
                self.jugar_carta(l, i, h, de_pago, &mut ultimo_golpe[l], &mut ev);
                if self.comprobar_fin(&mut ev) {
                    return Ok(ev);
                }
                // En last stand, cada carta cuesta una barra.
                if apurada && self.lados[l].criaturas[i].viva() {
                    self.gastar_barras(l, i, 1, &mut ev);
                    if self.comprobar_fin(&mut ev) {
                        return Ok(ev);
                    }
                }
            }
            if self.lados[l].criaturas[i].viva() && Hueco::TODOS.iter().all(|h| jugadas[l][i].contains(&(*h as usize))) {
                ev.push(Evento::Combo { lado: l, criatura: i, combo: Combo::ObraMaestra });
                let blanco = self.elegir_blanco(1 - l, Apunta::Frente);
                for e in self.lados[l].criaturas[i].nucleo.clone().obra.iter() {
                    self.efecto(l, i, blanco, e, &mut ev);
                }
            }
        }
        self.cerrar_ronda(&mut ev);
        Ok(ev)
    }

    /// Escudos y combos que dependen solo de lo revelado.
    fn preparar(&mut self, l: usize, jugadas: &[Vec<usize>; 3], ev: &mut Vec<Evento>) {
        let mats: Vec<Vec<Material>> = (0..3)
            .map(|i| jugadas[i].iter().map(|&h| self.lados[l].criaturas[i].cartas[h].material).collect())
            .collect();
        let mut escudos = [0u32; 3];
        for i in 0..3 {
            let c = &self.lados[l].criaturas[i];
            for k in jugadas[i].iter().map(|&h| &c.cartas[h]) {
                let mut n = if k.material == c.cuerpo { k.escudo * 110 / 100 } else { k.escudo };
                for e in &k.efectos {
                    match e {
                        Efecto::MasEscudoSi(x, p) if self.cumple(x, l, i, None, k) => n = n * (100 + p) / 100,
                        Efecto::MasEscudoPorNegativo(p) => n = n * (100 + p * c.negativos()) / 100,
                        Efecto::EscudoVecinos(p) => self.vecinos(l, i).into_iter().for_each(|v| escudos[v] += n * p / 100),
                        _ => {}
                    }
                }
                escudos[i] += n;
            }
        }
        for i in 0..3 {
            let c = &self.lados[l].criaturas[i];
            if !c.viva() {
                continue;
            }
            let mut escudo = escudos[i];
            if let Pasiva::EscudoPorRonda(n) = c.nucleo.pasiva {
                escudo += n;
            }
            if (l, i) == (1, 0) && !self.calma_rota {
                escudo += self.reglas.iter().map(|r| if let Regla::Calma { escudo } = r { *escudo } else { 0 }).sum::<u32>();
            }
            let costura = (0..3).any(|j| j != i && mats[i].iter().any(|m| mats[j].contains(m)));
            if costura {
                escudo += ESCUDO_COSTURA + if let Pasiva::Costura(n) = c.nucleo.pasiva { n } else { 0 };
                ev.push(Evento::Combo { lado: l, criatura: i, combo: Combo::Costura });
            }
            if escudo > 0 {
                self.lados[l].criaturas[i].escudo = escudo;
                ev.push(Evento::Escudo { lado: l, criatura: i, cantidad: escudo });
            }
            let distintos = Material::TODOS.iter().filter(|m| mats[i].contains(m)).count();
            if distintos >= 3 {
                ev.push(Evento::Combo { lado: l, criatura: i, combo: Combo::Contraste });
                let cantidad = self.robar(l, 1);
                ev.push(Evento::Roba { lado: l, cantidad });
            }
        }
    }

    /// Los que tiene al lado en la fila, sin contar a los caídos.
    fn vecinos(&self, lado: usize, i: usize) -> Vec<usize> {
        let fila: Vec<_> = self.fila(lado).collect();
        let Some(p) = fila.iter().position(|&k| k == i) else { return vec![] };
        [p.checked_sub(1), Some(p + 1)].into_iter().flatten().filter_map(|p| fila.get(p).copied()).collect()
    }

    pub fn elegir_blanco(&self, lado: usize, apunta: Apunta) -> Option<usize> { self.blanco(lado, apunta, None) }

    /// A quién atacaría la criatura con esa carta.
    pub fn blanco_de(&self, l: usize, i: usize, carta: &Carta) -> Option<usize> {
        let apunta = carta.efectos.iter().find_map(|e| match e {
            Efecto::ApuntaSi(c, a) if self.cumple(c, l, i, None, carta) => Some(*a),
            _ => None,
        });
        self.blanco(1 - l, apunta.unwrap_or(carta.apunta), (carta.ataque > 0).then_some(carta.material))
    }

    fn blanco(&self, lado: usize, apunta: Apunta, material: Option<Material>) -> Option<usize> {
        let cs = &self.lados[lado].criaturas;
        let mut posibles: Vec<usize> = self.fila(lado).collect();
        // Quien no cumple se aparta, salvo que no quede nadie más.
        let apartar = |v: &mut Vec<usize>, sirve: &dyn Fn(usize) -> bool| if v.iter().any(|&i| sirve(i)) { v.retain(|&i| sirve(i)) };
        if let Some(m) = material {
            apartar(&mut posibles, &|i| !self.guardia[lado][i].activos.iter().any(|(e, _)| *e == Efecto::EsquivaCartasDe(m)));
        }
        if let Some(&i) = posibles.iter().find(|&&i| cs[i].tiene(Estado::Provocar)) {
            return Some(i);
        }
        apartar(&mut posibles, &|i| !cs[i].tiene(Estado::Oculto) && !cs[i].tiene(Estado::Apestado));
        match apunta {
            Apunta::SinLastStand => apartar(&mut posibles, &|i| !cs[i].last_stand()),
            Apunta::Inactivo => apartar(&mut posibles, &|i| self.guardia[lado][i].juega == [0; 4]),
            Apunta::De(m) => apartar(&mut posibles, &|i| cs[i].cuerpo == m),
            _ => {}
        }
        match apunta {
            Apunta::Retaguardia => posibles.last().copied(),
            Apunta::Segundo => posibles.get(1).or(posibles.first()).copied(),
            Apunta::MasRapido => posibles.into_iter().min_by_key(|&i| std::cmp::Reverse(cs[i].velocidad())),
            Apunta::MasHerido => posibles.into_iter().min_by_key(|&i| cs[i].vida),
            Apunta::MenosEscudo => posibles.into_iter().min_by_key(|&i| cs[i].escudo),
            Apunta::Frente | Apunta::SinLastStand | Apunta::Inactivo | Apunta::De(_) => posibles.first().copied(),
        }
    }

    /// Si se da una condición para la carta que juega la criatura (l, i) contra el rival `b`.
    fn cumple(&self, c: &Condicion, l: usize, i: usize, b: Option<usize>, carta: &Carta) -> bool {
        let yo = &self.lados[l].criaturas[i];
        let el = b.map(|b| &self.lados[1 - l].criaturas[b]);
        // Otras cartas de la criatura `j` que cumplen algo; la que se está jugando no cuenta.
        let otras = |j: usize, sirve: &dyn Fn(&Carta) -> bool| -> usize {
            let n: u32 = self.lados[l].criaturas[j].cartas.iter().zip(self.guardia[l][j].juega).filter(|(k, _)| sirve(k)).map(|(_, n)| n).sum();
            (n as usize).saturating_sub((j == i && sirve(carta)) as usize)
        };
        let familia = |k: &Carta| k.familia == carta.familia;
        match c {
            Condicion::BlancoSinEscudo => el.is_some_and(|e| e.escudo == 0),
            Condicion::BlancoConEscudo => el.is_some_and(|e| e.escudo > 0),
            Condicion::BlancoMasRapido => el.is_some_and(|e| e.velocidad() > yo.velocidad()),
            Condicion::BlancoConNegativo => el.is_some_and(|e| e.negativos() > 0),
            Condicion::BlancoConPositivo => el.is_some_and(|e| Estado::TODOS.iter().any(|&x| !x.es_negativo() && e.tiene(x))),
            Condicion::BlancoInactivo => b.is_some_and(|b| self.guardia[1 - l][b].juega == [0; 4]),
            Condicion::BlancoEnLastStand => el.is_some_and(Criatura::last_stand),
            Condicion::BlancoEs(m) => el.is_some_and(|e| m.contains(&e.cuerpo)),
            Condicion::YoHerido => yo.herida(),
            Condicion::YoConNegativo => yo.negativos() > 0,
            Condicion::YoEnLastStand => yo.last_stand(),
            Condicion::YoConVida(p) => yo.vida * 100 < yo.vida_max * p,
            Condicion::YoGolpeado => self.guardia[l][i].golpeada,
            Condicion::EscudoRoto => self.guardia[l][i].roto,
            Condicion::Combo(n) => otras(i, &|_| true) >= *n,
            Condicion::ComboDe(m) => otras(i, &|k| k.material == *m) > 0,
            Condicion::ComboFamilia => otras(i, &familia) > 0,
            Condicion::Cadena => (0..3).any(|j| j != i && otras(j, &|k| k.material == carta.material) > 0),
            Condicion::CadenaFamilia => (0..3).any(|j| otras(j, &familia) > 0),
            Condicion::ActuaPrimero => self.extremos[0] == (l, i),
            Condicion::ActuaUltimo => self.extremos[1] == (l, i),
            Condicion::TrasRonda(n) => self.ronda > *n,
        }
    }

    fn jugar_carta(&mut self, l: usize, i: usize, h: usize, cuantas: usize, ultimo: &mut Option<(usize, usize)>, ev: &mut Vec<Evento>) {
        let carta = self.lados[l].criaturas[i].cartas[h].clone();
        let yo = &mut self.lados[l].criaturas[i];
        if carta.ataque > 0 && (yo.gastar(Estado::Aturdido) || yo.gastar(Estado::Asustado)) {
            ev.push(Evento::Falla { lado: l, criatura: i, carta: carta.nombre.clone() });
            return;
        }
        ev.push(Evento::Juega { lado: l, criatura: i, carta: carta.nombre.clone() });
        let Some(b) = self.blanco_de(l, i, &carta) else { return };
        // Las condiciones se miran antes de golpear: el golpe puede cambiarlo todo.
        let efectos: Vec<&Efecto> = carta.efectos.iter().filter_map(|e| match e {
            Efecto::Si(c, e) => self.cumple(c, l, i, Some(b), &carta).then_some(&**e),
            e => Some(e),
        }).collect();

        let quitada = if carta.ataque > 0 { self.golpear(l, i, b, &carta, &efectos, cuantas, ultimo, ev) } else { 0 };
        for e in efectos {
            match e {
                Efecto::CurarPorDano => self.curar(l, i, quitada, ev),
                Efecto::EscudoPorDano => self.efecto(l, i, Some(b), &Efecto::Escudo(quitada), ev),
                Efecto::CurarPorFamilia(n) => {
                    let piezas = self.lados[l].criaturas[i].cartas.iter().filter(|k| k.familia == carta.familia).count() as u32;
                    self.curar(l, i, n * piezas, ev);
                }
                Efecto::VenenoPorCarta => {
                    let n: u32 = self.guardia[l][i].juega.iter().sum();
                    self.efecto(l, i, Some(b), &Efecto::Estado(Estado::Envenenado, n as u8, Quien::Blanco), ev);
                }
                e => self.efecto(l, i, Some(b), e, ev),
            }
        }
    }

    /// El ataque de una carta, con todos sus golpes. Devuelve la vida que ha quitado.
    #[allow(clippy::too_many_arguments)]
    fn golpear(&mut self, l: usize, i: usize, b: usize, carta: &Carta, efectos: &[&Efecto], cuantas: usize, ultimo: &mut Option<(usize, usize)>, ev: &mut Vec<Evento>) -> u32 {
        let r = 1 - l;
        let pulido = self.lados[l].criaturas[i].gastar(Estado::Pulido);
        let fuerte = self.lados[l].criaturas[i].gastar(Estado::Fortalecido);
        let yo = &self.lados[l].criaturas[i];
        let el = &self.lados[r].criaturas[b];
        let at = yo.atributos();
        let ventaja = carta.material.ventaja(el.cuerpo, at.skill, el.atributos().skill);
        let mut base = carta.ataque;
        let mut por = |p: u32| base = base * p / 100;
        por(ventaja);
        if carta.material == yo.cuerpo { por(110) }
        if cuantas >= 2 {
            let extra = if let Pasiva::Puntada(n) = yo.nucleo.pasiva { n } else { 0 };
            por(100 + at.skill / 2 + extra);
            ev.push(Evento::Combo { lado: l, criatura: i, combo: Combo::Puntada });
        }
        if matches!(*ultimo, Some((autor, blanco)) if autor != i && blanco == b) {
            por(115 + if let Pasiva::Relevo(n) = yo.nucleo.pasiva { n } else { 0 });
            ev.push(Evento::Combo { lado: l, criatura: i, combo: Combo::Relevo });
        }
        *ultimo = Some((i, b));
        let (mut golpes, mut seguro, mut suerte, mut fuerza, mut atraviesa, mut remata) = (1, false, 0, 150, false, false);
        for e in efectos {
            match e {
                Efecto::MasDanoSi(c, p) if self.cumple(c, l, i, Some(b), carta) => por(100 + p),
                Efecto::MasCriticoSi(c, p) if self.cumple(c, l, i, Some(b), carta) => suerte += p,
                Efecto::MasDanoPorAliado(m, p) => {
                    let n = (0..3).filter(|&j| j != i && self.lados[l].criaturas[j].viva() && self.lados[l].criaturas[j].cuerpo == *m).count() as u32;
                    por(100 + p * n);
                }
                Efecto::CriticoSeguro => seguro = true,
                Efecto::DanoCritico(p) => fuerza = *p,
                Efecto::Golpes(n) => golpes = *n,
                Efecto::IgnoraEscudo => atraviesa = true,
                Efecto::SinLastStand => remata = true,
                _ => {}
            }
        }
        match yo.nucleo.pasiva {
            Pasiva::PrimerGolpe(n) if yo.vida == yo.vida_max => por(100 + n),
            Pasiva::Furia(n) if yo.herida() => por(100 + n),
            _ => {}
        }
        if yo.tiene(Estado::Oxidado) { por(80) }
        if fuerte { por(120) }
        let extra = if let Pasiva::Critico(n) = yo.nucleo.pasiva { n } else { 0 };
        let agua: u32 = self.reglas.iter().map(|r| if let Regla::Cristalina { critico } = r { *critico } else { 0 }).sum();
        let suerte = at.moral / 2 + suerte + extra + agua + if pulido { 25 } else { 0 };
        let maldito = yo.tiene(Estado::Maldito);

        let mut quitada = 0;
        for _ in 0..golpes {
            if !self.lados[r].criaturas[b].viva() || !self.lados[l].criaturas[i].viva() { break }
            quitada += self.un_golpe(l, i, b, carta, base, (suerte, seguro, maldito, fuerza), (atraviesa, remata, ventaja), ev);
        }
        quitada
    }

    #[allow(clippy::too_many_arguments)]
    fn un_golpe(&mut self, l: usize, i: usize, b: usize, carta: &Carta, mut dano: u32, (suerte, seguro, maldito, fuerza): (u32, bool, bool, u32), (atraviesa, remata, ventaja): (bool, bool, u32), ev: &mut Vec<Evento>) -> u32 {
        let r = 1 - l;
        // Se devuelve al final: mientras tanto nadie más la mira.
        let mut activos = std::mem::take(&mut self.guardia[r][b].activos);
        let azar = self.rng.por_ciento(suerte);
        let el = &mut self.lados[r].criaturas[b];
        let mut por = |p: u32| dano = dano * p / 100;
        if let Pasiva::Firmeza(n) = el.nucleo.pasiva {
            if el.herida() { por(100 - n) }
        }
        if el.tiene(Estado::Agrietado) { por(120) }
        let marcado = el.gastar(Estado::Marcado);
        let critico = (azar || seguro || marcado) && !maldito && !activos.iter().any(|(e, _)| *e == Efecto::SinCriticos);
        if critico { por(fuerza) }
        for (e, _) in &activos {
            if let Efecto::Resguardo(p) = e { por(100 - p) }
        }
        if el.gastar(Estado::Acolchado) { por(50) }

        let total = dano;
        let desnuda = el.gastar(Estado::Dormido) || el.tiene(Estado::Aturdido) || atraviesa;
        let doble = if el.tiene(Estado::Quebradizo) { 2 } else { 1 };
        // Con Quebradizo, cada punto de escudo para la mitad.
        let bloqueado = if desnuda { 0 } else { dano.min(el.escudo.div_ceil(doble)) };
        el.escudo = el.escudo.saturating_sub(bloqueado * doble);
        dano -= bloqueado;
        let roto = bloqueado > 0 && el.escudo == 0;
        if roto {
            if let Some((_, usado)) = activos.iter_mut().find(|(e, usado)| *e == Efecto::Contencion && !usado) {
                *usado = true;
                dano = 0;
            }
        }
        let quitada = dano.min(el.vida);
        ev.push(Evento::Golpe { lado: r, criatura: b, bloqueado, dano, escudo: el.escudo, critico, ventaja });
        let espinas = if let Pasiva::Espinas(n) = el.nucleo.pasiva { n } else { 0 };
        let g = &mut self.guardia[r][b];
        g.roto |= roto;
        g.golpeada = true;
        if critico {
            let n: u32 = self.guardia[l].iter().flat_map(|g| &g.activos).map(|(e, _)| if let Efecto::EnergiaPorCritico(n) = e { *n } else { 0 }).sum();
            if n > 0 { self.energia(l, n as i32, ev) }
            if (r, b) == (1, 0) && !self.calma_rota && self.reglas.iter().any(|r| matches!(r, Regla::Calma { .. })) {
                self.calma_rota = true;
                ev.push(Evento::RompeCalma { lado: r, criatura: b });
            }
        }
        let el = &self.lados[r].criaturas[b];
        if remata && !el.last_stand() && dano >= el.vida { self.caer(r, b, ev) } else { self.herir(r, b, dano, true, ev) }

        let mut reflejo = espinas;
        for (e, usado) in &mut activos {
            let ocurre = match e {
                Efecto::Reflejar(a, p) => { if *a == carta.accion { reflejo += total * *p / 100 } None }
                Efecto::PorCadaGolpe(e) => Some(&**e),
                Efecto::AlRecibir(m, e) if !*usado && (m.is_empty() || m.contains(&carta.material)) => { *usado = true; Some(&**e) }
                Efecto::AlRomper(e) if roto && !*usado => { *usado = true; Some(&**e) }
                _ => None,
            };
            if let Some(e) = ocurre.filter(|_| self.lados[r].criaturas[b].viva()) { self.efecto(r, b, Some(i), e, ev) }
        }
        self.guardia[r][b].activos = activos;
        if reflejo > 0 {
            ev.push(Evento::Espinas { lado: l, criatura: i, dano: reflejo });
            self.herir(l, i, reflejo, false, ev);
        }
        quitada
    }

    fn poner(&mut self, lado: usize, criatura: usize, estado: Estado, cantidad: u8, ev: &mut Vec<Evento>) {
        let c = &mut self.lados[lado].criaturas[criatura];
        if c.viva() && cantidad > 0 {
            let n = &mut c.estados[estado as usize];
            *n = (*n + cantidad).min(5);
            ev.push(Evento::Estado { lado, criatura, estado, cantidad });
        }
    }

    fn efecto(&mut self, l: usize, i: usize, blanco: Option<usize>, e: &Efecto, ev: &mut Vec<Evento>) {
        match *e {
            Efecto::Estado(estado, n, Quien::Propio) => self.poner(l, i, estado, n, ev),
            Efecto::Estado(estado, n, Quien::Blanco) => if let Some(b) = blanco { self.poner(1 - l, b, estado, n, ev) },
            Efecto::EstadoEquipo(estado, n) => (0..3).for_each(|j| self.poner(l, j, estado, n, ev)),
            Efecto::Curar(n) => self.curar(l, i, n, ev),
            Efecto::CurarAliado(n) => {
                let cs = &self.lados[l].criaturas;
                if let Some(a) = (0..3).filter(|&a| cs[a].vida > 0).max_by_key(|&a| (cs[a].vida_max - cs[a].vida, 3 - a)) {
                    self.curar(l, a, n, ev);
                }
            }
            Efecto::CurarDelante(n) => {
                let a = self.fila(l).take_while(|&j| j != i).last().unwrap_or(i);
                self.curar(l, a, n, ev);
            }
            Efecto::Robar(n) => {
                let cantidad = self.robar(l, n as usize);
                ev.push(Evento::Roba { lado: l, cantidad });
            }
            Efecto::Descartar(n) => {
                let rival = &mut self.lados[1 - l];
                let cantidad = rival.mano.len().min(n as usize);
                for _ in 0..cantidad {
                    let k = rival.mano.remove(self.rng.hasta(rival.mano.len()));
                    rival.descarte.push(k);
                }
                if cantidad > 0 { ev.push(Evento::Descarta { lado: 1 - l, cantidad }) }
            }
            Efecto::Energia(n) => self.energia(l, n as i32, ev),
            Efecto::QuitarEnergia(n) => self.energia(1 - l, -(n as i32), ev),
            Efecto::RobarEnergia(n) => {
                // Solo se gana lo que el rival tenía.
                let n = n.min(self.lados[1 - l].energia) as i32;
                self.energia(1 - l, -n, ev);
                self.energia(l, n, ev);
            }
            Efecto::Limpiar => if self.lados[l].criaturas[i].limpiar() { ev.push(Evento::Limpia { lado: l, criatura: i }) },
            Efecto::LimpiarVecinos => for v in self.vecinos(l, i) {
                if self.lados[l].criaturas[v].limpiar() { ev.push(Evento::Limpia { lado: l, criatura: v }) }
            },
            Efecto::PasarNegativos => {
                let Some(b) = blanco else { return };
                let estados = self.lados[l].criaturas[i].estados;
                if self.lados[l].criaturas[i].limpiar() {
                    ev.push(Evento::Limpia { lado: l, criatura: i });
                    for e in Estado::TODOS.into_iter().filter(|e| e.es_negativo()) { self.poner(1 - l, b, e, estados[e as usize], ev) }
                }
            }
            Efecto::Escudo(n) => {
                let c = &mut self.lados[l].criaturas[i];
                if c.viva() && n > 0 {
                    c.escudo += n;
                    ev.push(Evento::Escudo { lado: l, criatura: i, cantidad: c.escudo });
                }
            }
            Efecto::MasEscudo(p) => {
                let n = self.lados[l].criaturas[i].escudo * p / 100;
                self.efecto(l, i, blanco, &Efecto::Escudo(n), ev);
            }
            Efecto::DanoPropio(p) => {
                let dano = self.lados[l].criaturas[i].vida_max * p / 100;
                if self.lados[l].criaturas[i].viva() {
                    ev.push(Evento::Esfuerzo { lado: l, criatura: i, dano });
                    self.herir(l, i, dano, false, ev);
                }
            }
            Efecto::AcabarLastStand(q) => {
                let (lado, criatura) = match (q, blanco) { (Quien::Propio, _) => (l, i), (_, Some(b)) => (1 - l, b), _ => return };
                if self.lados[lado].criaturas[criatura].last_stand() { self.caer(lado, criatura, ev) }
            }
            Efecto::RobarSiAguanta(n) => self.guardia[l][i].robo += n,
            // El resto se mira al revelar, al golpear o al recibir golpes.
            _ => {}
        }
    }

    fn energia(&mut self, lado: usize, cambio: i32, ev: &mut Vec<Evento>) {
        let e = &mut self.lados[lado].energia;
        let antes = *e as i32;
        *e = (antes + cambio).clamp(0, MAX_ENERGIA as i32) as u32;
        ev.push(Evento::Energia { lado, cambio: *e as i32 - antes });
    }

    fn curar(&mut self, lado: usize, criatura: usize, n: u32, ev: &mut Vec<Evento>) {
        let c = &mut self.lados[lado].criaturas[criatura];
        let cantidad = n.min(c.vida_max - c.vida);
        // En last stand ya no hay cura que valga.
        if c.vida > 0 && cantidad > 0 && !c.tiene(Estado::Reseco) {
            c.vida += cantidad;
            ev.push(Evento::Cura { lado, criatura, cantidad });
        }
    }

    /// Daño a una criatura. Con vida: por debajo de su vida, la resta; si llega al 120 % de la vida actual, cae;
    /// en medio, entra en last stand. Ya en last stand: un golpe de otra criatura quita 2 barras y cualquier otro daño, 1.
    fn herir(&mut self, lado: usize, criatura: usize, dano: u32, golpe: bool, ev: &mut Vec<Evento>) {
        let c = &mut self.lados[lado].criaturas[criatura];
        if !c.viva() || dano == 0 {
            return;
        }
        if c.last_stand() {
            self.gastar_barras(lado, criatura, if golpe { 2 } else { 1 }, ev);
        } else if dano < c.vida {
            c.vida -= dano;
        } else if dano * 100 >= c.vida * MORTAL || c.tiene(Estado::Helado) {
            self.caer(lado, criatura, ev);
        } else {
            c.barras = c.atributos().barras;
            c.vida = 0;
            ev.push(Evento::LastStand { lado, criatura, barras: c.barras });
        }
    }

    fn gastar_barras(&mut self, lado: usize, criatura: usize, n: u32, ev: &mut Vec<Evento>) {
        let c = &mut self.lados[lado].criaturas[criatura];
        c.barras = c.barras.saturating_sub(n);
        ev.push(Evento::Barras { lado, criatura, quedan: c.barras });
        if c.barras == 0 { self.caer(lado, criatura, ev) }
    }

    fn caer(&mut self, lado: usize, criatura: usize, ev: &mut Vec<Evento>) {
        let l = &mut self.lados[lado];
        let c = &mut l.criaturas[criatura];
        (c.vida, c.barras, c.escudo) = (0, 0, 0);
        c.estados = [0; Estado::CUANTOS];
        for pila in [&mut l.mano, &mut l.mazo, &mut l.descarte] {
            pila.retain(|k| k.criatura != criatura);
        }
        ev.push(Evento::Caida { lado, criatura });
        if let Pasiva::Herencia(n) = self.lados[lado].criaturas[criatura].nucleo.pasiva {
            self.energia(lado, n as i32, ev);
        }
    }

    fn robar(&mut self, lado: usize, n: usize) -> usize {
        let l = &mut self.lados[lado];
        let mut robadas = 0;
        while robadas < n && l.mano.len() < MAX_MANO {
            if l.mazo.is_empty() {
                std::mem::swap(&mut l.mazo, &mut l.descarte);
                self.rng.barajar(&mut l.mazo);
            }
            let Some(c) = l.mazo.pop() else { break };
            l.mano.push(c);
            robadas += 1;
        }
        robadas
    }

    fn primera(&self, lado: usize) -> Option<usize> { self.fila(lado).next() }

    fn aplicar_regla(&mut self, r: Regla, ev: &mut Vec<Evento>) {
        match r {
            Regla::Desprendimiento { cada, dano } if self.ronda % cada == 0 => {
                for lado in 0..2 {
                    if let Some(criatura) = self.primera(lado) {
                        ev.push(Evento::Rocas { lado, criatura, dano });
                        self.herir(lado, criatura, dano, false, ev);
                    }
                }
            }
            Regla::Presion { tope, dano, valvula } if self.lados[1].criaturas[0].viva() => {
                if self.lados[0].energia >= valvula {
                    self.lados[0].energia -= valvula;
                    ev.push(Evento::Valvula { energia: valvula });
                    return;
                }
                self.presion += 1;
                ev.push(Evento::Presion { nivel: self.presion, tope });
                if self.presion >= tope {
                    self.presion = 0;
                    for criatura in 0..3 {
                        if self.lados[0].criaturas[criatura].viva() {
                            ev.push(Evento::Vapor { lado: 0, criatura, dano });
                            self.herir(0, criatura, dano, false, ev);
                        }
                    }
                }
            }
            Regla::Sobrecarga { limite, dano } => {
                for lado in 0..2 {
                    let primera = self.primera(lado);
                    if let Some(criatura) = primera.filter(|_| self.lados[lado].energia > limite) {
                        ev.push(Evento::Descarga { lado, criatura, dano });
                        self.herir(lado, criatura, dano, false, ev);
                    }
                }
            }
            Regla::Apagon { cada, energia } if self.ronda % cada == 0 => {
                ev.push(Evento::Apagon);
                self.energia(0, -(energia as i32), ev);
                self.energia(1, -(energia as i32), ev);
            }
            Regla::Liquen { cada, cura } if self.lados[1].criaturas[0].viva() => {
                let enfermas = self.lados[0].criaturas.iter().filter(|c| c.viva() && c.negativos() > 0).count();
                self.curar(1, 0, cura * enfermas as u32, ev);
                if self.ronda % cada == 0 {
                    let mias = &self.lados[0].criaturas;
                    if let Some(i) = (0..3).filter(|&i| mias[i].viva()).max_by_key(|&i| mias[i].vida) {
                        self.efecto(1, 0, Some(i), &Efecto::Estado(Estado::Deshilachado, 2, Quien::Blanco), ev);
                    }
                }
            }
            Regla::Riego { cada, cura } if self.ronda % cada == 0 => {
                for n in 0..6 {
                    self.curar(n / 3, n % 3, cura, ev);
                }
            }
            Regla::Polen { cada, estado, rondas } if self.ronda % cada == 0 => {
                for lado in 0..2 {
                    let primera = self.primera(lado);
                    self.efecto(1 - lado, 0, primera, &Efecto::Estado(estado, rondas, Quien::Blanco), ev);
                }
            }
            Regla::Viento { .. } => {
                let sigue = self.contraviento(self.ronda + 1);
                if let Some(contra) = sigue.filter(|_| sigue != self.contraviento(self.ronda)) {
                    ev.push(Evento::Viento { contra });
                }
            }
            Regla::Veleta { dano } if self.lados[1].criaturas[0].viva() => {
                let contra = self.contraviento(self.ronda) == Some(true);
                let velocidad = |i: &usize| self.lados[0].criaturas[*i].velocidad();
                let blanco = if contra { self.fila(0).max_by_key(velocidad) } else { self.fila(0).min_by_key(velocidad) };
                if let Some(criatura) = blanco {
                    ev.push(Evento::Soplo { lado: 0, criatura, dano });
                    self.herir(0, criatura, dano, false, ev);
                }
            }
            Regla::Rafaga { limite } => {
                for (lado, l) in self.lados.iter_mut().enumerate() {
                    let cantidad = l.mano.len().saturating_sub(limite);
                    if cantidad > 0 {
                        l.descarte.extend(l.mano.drain(..cantidad));
                        ev.push(Evento::Vuela { lado, cantidad });
                    }
                }
            }
            Regla::Marea { cada } if self.ronda % cada == 0 => {
                // Pasa delante la siguiente que siga en pie.
                self.frente = [0, 1].map(|l| self.fila(l).nth(1).or(self.primera(l)).unwrap_or(self.frente[l]));
                ev.push(Evento::Marea { frente: self.frente });
            }
            Regla::Telar { dano } => {
                // Se mira antes de herir a nadie: es simultáneo.
                let golpes = [0, 1].map(|l| (self.primera(l), dano * combos_distintos(ev, 1 - l) as u32));
                for (lado, (primera, dano)) in golpes.into_iter().enumerate() {
                    if let Some(criatura) = primera.filter(|_| dano > 0) {
                        ev.push(Evento::Hilos { lado, criatura, dano });
                        self.herir(lado, criatura, dano, false, ev);
                    }
                }
            }
            Regla::Nudos { combos: meta, cura } if self.lados[1].criaturas[0].viva() => {
                let combos = combos_distintos(ev, 0);
                ev.push(Evento::Nudos { combos, meta });
                if combos < meta {
                    self.curar(1, 0, cura, ev);
                    let sana = self.fila(0).max_by_key(|&i| self.lados[0].criaturas[i].vida);
                    self.efecto(1, 0, sana, &Efecto::Estado(Estado::Enredado, 1, Quien::Blanco), ev);
                }
            }
            Regla::Grietas => {
                let jefe = &self.lados[1].criaturas[0];
                if !jefe.viva() || self.grietas >= 2 || jefe.vida * 3 > jefe.vida_max * (2 - self.grietas) {
                    return;
                }
                self.grietas += 1;
                ev.push(Evento::Grieta { lado: 1, criatura: 0 });
                for i in 1..3 {
                    let l = &mut self.lados[1];
                    if !l.criaturas[i].viva() {
                        let vida = l.criaturas[i].vida_max / 2;
                        l.criaturas[i].vida = vida;
                        l.descarte.extend((i * 8..i * 8 + 8).map(|n| Copia { id: n as u32, criatura: i, hueco: n % 4 }));
                        ev.push(Evento::Recompone { lado: 1, criatura: i, vida });
                    }
                }
            }
            _ => {}
        }
    }

    fn comprobar_fin(&mut self, ev: &mut Vec<Evento>) -> bool {
        let r = match (self.lados[0].vivas(), self.lados[1].vivas()) {
            (0, 0) => Resultado::Empate,
            (_, 0) => Resultado::Gana(0),
            (0, _) => Resultado::Gana(1),
            _ => return false,
        };
        self.resultado = Some(r);
        ev.push(Evento::Fin { resultado: r });
        true
    }

    fn cerrar_ronda(&mut self, ev: &mut Vec<Evento>) {
        for l in 0..2 {
            let robo: u32 = (0..3).filter(|&i| self.lados[l].criaturas[i].viva() && !self.guardia[l][i].roto).map(|i| self.guardia[l][i].robo).sum();
            if robo > 0 {
                let cantidad = self.robar(l, robo as usize);
                ev.push(Evento::Roba { lado: l, cantidad });
            }
        }
        // Todo el daño de final de ronda es simultáneo: por eso puede haber empate.
        for l in 0..2 {
            for i in 0..3 {
                let c = &mut self.lados[l].criaturas[i];
                if !c.viva() {
                    continue;
                }
                c.escudo = 0;
                let mut dano = if c.tiene(Estado::Deshilachado) { 25 } else { 0 } + VENENO * c.estados[Estado::Envenenado as usize] as u32;
                if self.ronda >= RONDA_DESGASTE {
                    dano += 20 * (self.ronda - RONDA_DESGASTE + 1);
                }
                for e in Estado::TODOS {
                    if !e.se_consume() {
                        c.gastar(e);
                    }
                }
                if let Pasiva::CuraPorRonda(n) = c.nucleo.pasiva {
                    self.curar(l, i, n, ev);
                }
                if dano > 0 {
                    ev.push(Evento::Desgaste { lado: l, criatura: i, dano });
                    self.herir(l, i, dano, false, ev);
                }
            }
        }
        for r in self.reglas.clone() {
            self.aplicar_regla(r, ev);
        }
        if self.comprobar_fin(ev) {
            return;
        }
        self.ronda += 1;
        for l in 0..2 {
            let (mut energia, mut cartas) = (2, 3);
            for c in self.lados[l].criaturas.iter().filter(|c| c.viva()) {
                match c.nucleo.pasiva {
                    Pasiva::EnergiaCada(n) if self.ronda % n == 0 => energia += 1,
                    Pasiva::CartaCada(n) if self.ronda % n == 0 => cartas += 1,
                    _ => {}
                }
            }
            self.lados[l].energia = (self.lados[l].energia + energia).min(MAX_ENERGIA);
            self.robar(l, cartas);
        }
    }
}
