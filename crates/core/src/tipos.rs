use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Material { Tierra, Rayo, Agua, Aire, Insecto, Planta }

/// `skill` potencia los combos y la ventaja de tipo; `moral`, los críticos y las barras de last stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Atributos { pub vida: u32, pub velocidad: u32, pub skill: u32, pub moral: u32, pub barras: u32 }

/// Barras de last stand que da una moral.
pub fn barras_por_moral(moral: u32) -> u32 { (moral / 10).saturating_sub(1).clamp(1, 6) }

impl Material {
    pub const TODOS: [Material; 6] = [Self::Tierra, Self::Rayo, Self::Agua, Self::Aire, Self::Insecto, Self::Planta];

    pub fn atributos(self) -> Atributos {
        let (vida, velocidad, skill, moral) = match self {
            Self::Tierra => (52, 31, 37, 40),
            Self::Rayo => (44, 38, 42, 36),
            Self::Agua => (40, 45, 37, 38),
            Self::Aire => (40, 55, 38, 27),
            Self::Insecto => (43, 42, 47, 28),
            Self::Planta => (49, 33, 41, 37),
        };
        Atributos { vida, velocidad, skill, moral, barras: barras_por_moral(moral) }
    }

    /// Fuerte contra los dos siguientes de la rueda.
    pub fn fuerte_contra(self, otro: Material) -> bool { matches!((otro as usize + 6 - self as usize) % 6, 1 | 2) }

    /// Porcentaje de daño de una carta de este tipo. El extra sale del skill de quien tiene la ventaja:
    /// el del atacante si pega más, el del defensor si aguanta mejor.
    pub fn ventaja(self, defensor: Material, skill_atacante: u32, skill_defensor: u32) -> u32 {
        let extra = |skill: u32| (8 + skill / 5).min(30);
        if self.fuerte_contra(defensor) { 100 + extra(skill_atacante) }
        else if defensor.fuerte_contra(self) { 100 - extra(skill_defensor) }
        else { 100 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hueco { Cabeza, Manos, Lomo, Cola }

impl Hueco {
    pub const TODOS: [Hueco; 4] = [Self::Cabeza, Self::Manos, Self::Lomo, Self::Cola];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Estado {
    Deshilachado, Agrietado, Empapado, Enredado, Oxidado, Pulido, Acolchado, Provocar, Oculto, Aturdido, Ligero, Animado,
    Asustado, Desanimado, Maldito, Envenenado, Apestado, Fortalecido, Helado, Dormido, Marcado, Quebradizo, Reseco, Mareado, Entumecido, Cegado,
}

impl Estado {
    pub const CUANTOS: usize = 26;
    pub fn es_negativo(self) -> bool {
        !matches!(self, Self::Pulido | Self::Acolchado | Self::Provocar | Self::Oculto | Self::Ligero | Self::Animado | Self::Fortalecido)
    }
    /// Se gastan al usarse (o se quedan hasta limpiarlos), no con el paso de las rondas.
    pub fn se_consume(self) -> bool {
        matches!(self, Self::Pulido | Self::Acolchado | Self::Aturdido | Self::Asustado | Self::Envenenado | Self::Fortalecido | Self::Dormido | Self::Marcado)
    }
    pub const TODOS: [Estado; Self::CUANTOS] = [
        Self::Deshilachado, Self::Agrietado, Self::Empapado, Self::Enredado, Self::Oxidado,
        Self::Pulido, Self::Acolchado, Self::Provocar, Self::Oculto, Self::Aturdido, Self::Ligero, Self::Animado,
        Self::Asustado, Self::Desanimado, Self::Maldito, Self::Envenenado, Self::Apestado, Self::Fortalecido, Self::Helado,
        Self::Dormido, Self::Marcado, Self::Quebradizo, Self::Reseco, Self::Mareado, Self::Entumecido, Self::Cegado,
    ];
    /// Lo que hace, en pocas palabras. Se usa en las cartas y en la guía.
    pub fn explica(self) -> &'static str {
        match self {
            Self::Deshilachado => "pierde 25 de vida por ronda",
            Self::Agrietado => "recibe +20% de daño",
            Self::Empapado => "−15 de velocidad",
            Self::Enredado => "no puede usar Manos la próxima ronda",
            Self::Oxidado => "−20% de ataque",
            Self::Pulido => "más crítico en su próximo ataque",
            Self::Acolchado => "el próximo golpe le hace la mitad",
            Self::Provocar => "atrae todos los golpes",
            Self::Oculto => "nadie le ataca si hay otro",
            Self::Aturdido => "falla su próximo ataque y su escudo no protege",
            Self::Ligero => "+20% de velocidad",
            Self::Animado => "+15 de moral",
            Self::Asustado => "falla su próximo ataque",
            Self::Desanimado => "−15 de moral",
            Self::Maldito => "no hace críticos",
            Self::Envenenado => "pierde 10 por ronda y acumulación",
            Self::Apestado => "los golpes van a otro, si lo hay",
            Self::Fortalecido => "+20% en su próximo ataque",
            Self::Helado => "no entra en last stand",
            Self::Dormido => "el próximo golpe ignora su escudo",
            Self::Marcado => "el próximo golpe será crítico",
            Self::Quebradizo => "su escudo se gasta el doble",
            Self::Reseco => "no puede curarse",
            Self::Mareado => "no puede usar Cabeza la próxima ronda",
            Self::Entumecido => "no puede usar cuerpo a cuerpo la próxima ronda",
            Self::Cegado => "no puede usar cartas a distancia la próxima ronda",
        }
    }
    /// "Helado 2 rondas", "Envenenado ×2", "Asustado". Las de velocidad cuentan rondas completas: la actual ya tiene orden.
    fn con_cantidad(self, n: u8) -> String {
        match self {
            Self::Enredado | Self::Mareado | Self::Entumecido | Self::Cegado => format!("{self:?}"),
            e if e.se_consume() => if n > 1 { format!("{e:?} ×{n}") } else { format!("{e:?}") },
            e => {
                let n = if matches!(e, Self::Ligero | Self::Empapado) { n.saturating_sub(1).max(1) } else { n };
                format!("{e:?} {n} ronda{}", if n == 1 { "" } else { "s" })
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quien { Propio, Blanco }

/// Cómo actúa una carta. Hay estados y reflejos que solo afectan a una de las dos primeras.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Accion { Cuerpo, Distancia, Apoyo }

/// Si no hay nadie que cumpla lo que se busca, se ataca al de delante.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Apunta {
    Frente, Retaguardia, MasRapido, MasHerido,
    /// Se salta al de delante si hay más de uno.
    Segundo,
    MenosEscudo,
    /// Quien no juega cartas en la ronda.
    Inactivo,
    /// Se salta a los que están en last stand.
    SinLastStand,
    De(Material),
}

impl Apunta {
    fn describir(self) -> String {
        match self {
            Self::Frente => "al de delante".into(),
            Self::Retaguardia => "al más lejano".into(),
            Self::MasRapido => "al más rápido".into(),
            Self::MasHerido => "al que menos vida tiene".into(),
            Self::Segundo => "al segundo de la fila".into(),
            Self::MenosEscudo => "al que menos escudo tiene".into(),
            Self::Inactivo => "a quien no juega cartas".into(),
            Self::SinLastStand => "a quien no está en last stand".into(),
            Self::De(m) => format!("a uno de {m:?}"),
        }
    }
}

/// Se miran antes de golpear. "Combo": cartas de la misma criatura. "Cadena": cartas de sus aliados.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Condicion {
    BlancoSinEscudo, BlancoConEscudo, BlancoMasRapido, BlancoConNegativo, BlancoConPositivo, BlancoInactivo, BlancoEnLastStand,
    BlancoEs(Vec<Material>),
    YoHerido, YoConNegativo, YoEnLastStand,
    /// Por debajo de ese porcentaje de vida.
    YoConVida(u32),
    /// Ya la han golpeado en la ronda.
    YoGolpeado,
    /// Le han roto el escudo en la ronda.
    EscudoRoto,
    /// Juega al menos tantas otras cartas en la ronda.
    Combo(usize),
    /// Juega otra carta de ese elemento.
    ComboDe(Material),
    /// Juega otra carta de la misma familia.
    ComboFamilia,
    /// Un aliado juega una carta del mismo elemento.
    Cadena,
    /// El equipo juega otra carta de la misma familia.
    CadenaFamilia,
    ActuaPrimero, ActuaUltimo,
    TrasRonda(u32),
}

fn lista(m: &[Material]) -> String { m.iter().map(|m| format!("{m:?}")).collect::<Vec<_>>().join(" o ") }

impl Condicion {
    fn describir(&self, familia: &str) -> String {
        match self {
            Self::BlancoSinEscudo => "el blanco no tiene escudo".into(),
            Self::BlancoConEscudo => "el blanco tiene escudo".into(),
            Self::BlancoMasRapido => "el blanco es más rápido".into(),
            Self::BlancoConNegativo => "el blanco tiene un estado negativo".into(),
            Self::BlancoConPositivo => "el blanco tiene un estado positivo".into(),
            Self::BlancoInactivo => "el blanco no juega cartas".into(),
            Self::BlancoEnLastStand => "el blanco está en last stand".into(),
            Self::BlancoEs(m) => format!("el blanco es {}", lista(m)),
            Self::YoHerido => "tiene menos de media vida".into(),
            Self::YoConNegativo => "tiene un estado negativo".into(),
            Self::YoEnLastStand => "está en last stand".into(),
            Self::YoConVida(p) => format!("tiene menos del {p}% de vida"),
            Self::YoGolpeado => "ya le han golpeado en esta ronda".into(),
            Self::EscudoRoto => "le han roto el escudo".into(),
            Self::Combo(1) => "juega otra carta".into(),
            Self::Combo(n) => format!("juega otras {n} cartas"),
            Self::ComboDe(m) => format!("juega otra carta de {m:?}"),
            Self::ComboFamilia => format!("juega otra carta {familia}"),
            Self::Cadena => "un aliado juega una carta de su elemento".into(),
            Self::CadenaFamilia => format!("tu equipo juega otra carta {familia}"),
            Self::ActuaPrimero => "actúa el primero".into(),
            Self::ActuaUltimo => "actúa el último".into(),
            Self::TrasRonda(n) => format!("ya ha pasado la ronda {n}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Efecto {
    /// Solo ocurre si se cumple la condición al jugar la carta.
    Si(Condicion, Box<Efecto>),

    // --- Al jugar la carta, después del golpe ---
    Estado(Estado, u8, Quien),
    EstadoEquipo(Estado, u8),
    Curar(u32),
    /// Cura a la criatura viva del equipo a la que más vida le falta.
    CurarAliado(u32),
    /// Cura al aliado que tiene justo delante, o a sí misma si va la primera.
    CurarDelante(u32),
    /// Se cura la vida que ha quitado.
    CurarPorDano,
    /// Se cura por cada pieza de la misma familia que lleva.
    CurarPorFamilia(u32),
    Robar(u32),
    /// El rival pierde cartas de la mano al azar.
    Descartar(u32),
    Energia(u32),
    QuitarEnergia(u32),
    /// Pasa energía del rival a tu equipo.
    RobarEnergia(u32),
    /// Quita los estados negativos propios.
    Limpiar,
    LimpiarVecinos,
    /// Pasa al blanco los estados negativos propios.
    PasarNegativos,
    Escudo(u32),
    /// Aumenta en un porcentaje el escudo que le queda.
    MasEscudo(u32),
    /// Escudo igual a la vida que ha quitado.
    EscudoPorDano,
    /// Pierde ese porcentaje de su vida máxima.
    DanoPropio(u32),
    /// Envenena al blanco una vez por cada carta que juega la criatura en la ronda.
    VenenoPorCarta,
    AcabarLastStand(Quien),

    // --- Cambian el golpe ---
    MasDanoSi(Condicion, u32),
    MasDanoPorAliado(Material, u32),
    MasCriticoSi(Condicion, u32),
    CriticoSeguro,
    /// Porcentaje de daño de los críticos, en lugar del 150.
    DanoCritico(u32),
    Golpes(u32),
    IgnoraEscudo,
    /// Si agota la vida del blanco, cae sin pasar por last stand.
    SinLastStand,
    ApuntaSi(Condicion, Apunta),
    /// Actúa antes que nadie si se cumple.
    PrimeroSi(Condicion),

    // --- Al revelar las cartas ---
    MasEscudoSi(Condicion, u32),
    MasEscudoPorNegativo(u32),
    /// Da a los vecinos de fila ese porcentaje del escudo de la carta.
    EscudoVecinos(u32),

    // --- Durante toda la ronda ---
    /// Una vez por ronda, cuando le rompen el escudo. "Blanco" es quien golpea.
    AlRomper(Box<Efecto>),
    /// Una vez por ronda, al recibir un golpe de esos elementos (vacío: de cualquiera).
    AlRecibir(Vec<Material>, Box<Efecto>),
    PorCadaGolpe(Box<Efecto>),
    /// Roba cartas al cerrar la ronda si no han roto el escudo de la criatura.
    RobarSiAguanta(u32),
    Reflejar(Accion, u32),
    Resguardo(u32),
    SinCriticos,
    /// El golpe que rompe el escudo no pasa de ahí.
    Contencion,
    EsquivaCartasDe(Material),
    EnergiaPorCritico(u32),
}

fn cartas(n: u32) -> String { if n == 1 { "1 carta".into() } else { format!("{n} cartas") } }
fn minuscula(t: String) -> String { let mut c = t.chars(); c.next().map_or(String::new(), |p| p.to_lowercase().chain(c).collect()) }

impl Efecto {
    /// Vale durante toda la ronda, desde que se revelan las cartas.
    pub fn dura_la_ronda(&self) -> bool {
        matches!(self, Self::AlRomper(_) | Self::AlRecibir(..) | Self::PorCadaGolpe(_) | Self::Reflejar(..) | Self::Resguardo(_) | Self::SinCriticos | Self::Contencion | Self::EsquivaCartasDe(_) | Self::EnergiaPorCritico(_))
    }

    pub fn describir(&self, familia: &str) -> String {
        let accion = |a: &Accion| if *a == Accion::Cuerpo { "cuerpo a cuerpo" } else { "a distancia" };
        // En las reacciones, "Blanco" es quien golpea.
        let reaccion = |e: &Efecto| match e {
            Self::Estado(e, n, Quien::Blanco) => format!("quien golpea queda {}: {}.", e.con_cantidad(*n), e.explica()),
            e => minuscula(e.describir(familia)),
        };
        match self {
            Self::Si(c, e) => format!("Si {}, {}", c.describir(familia), minuscula(e.describir(familia))),
            Self::Estado(e, n, q) => format!("{} {}: {}.", if *q == Quien::Propio { "Obtiene" } else { "Aplica" }, e.con_cantidad(*n), e.explica()),
            Self::EstadoEquipo(e, n) => format!("Todo tu equipo obtiene {}: {}.", e.con_cantidad(*n), e.explica()),
            Self::Curar(n) => format!("Se cura {n}."),
            Self::CurarAliado(n) => format!("Cura {n} al aliado más herido."),
            Self::CurarDelante(n) => format!("Cura {n} al aliado de delante, o a sí mismo si va el primero."),
            Self::CurarPorDano => "Se cura la vida que quita.".into(),
            Self::CurarPorFamilia(n) => format!("Se cura {n} por cada pieza {familia} que lleva."),
            Self::Robar(n) => format!("Roba {}.", cartas(*n)),
            Self::Descartar(n) => format!("El rival descarta {} al azar.", cartas(*n)),
            Self::Energia(n) => format!("Gana {n} de energía."),
            Self::QuitarEnergia(n) => format!("El rival pierde {n} de energía."),
            Self::RobarEnergia(n) => format!("Le roba {n} de energía al rival."),
            Self::Limpiar => "Se quita los estados negativos.".into(),
            Self::LimpiarVecinos => "Quita los estados negativos a los aliados de al lado.".into(),
            Self::PasarNegativos => "Pasa al blanco sus estados negativos.".into(),
            Self::Escudo(n) => format!("Gana {n} de escudo."),
            Self::MasEscudo(p) => format!("Al atacar, su escudo crece un {p}%."),
            Self::EscudoPorDano => "Gana tanto escudo como vida quita.".into(),
            Self::DanoPropio(p) => format!("Pierde el {p}% de su vida máxima."),
            Self::VenenoPorCarta => "Envenena por cada carta que juegue.".into(),
            Self::AcabarLastStand(Quien::Propio) => "Cae tras atacar.".into(),
            Self::AcabarLastStand(Quien::Blanco) => "Tumba al blanco si está en last stand.".into(),
            Self::MasDanoSi(c, p) => format!("+{p}% de daño si {}.", c.describir(familia)),
            Self::MasDanoPorAliado(m, p) => format!("+{p}% de daño por cada aliado de {m:?}."),
            Self::MasCriticoSi(c, p) => format!("+{p}% de crítico si {}.", c.describir(familia)),
            Self::CriticoSeguro => "Crítico seguro.".into(),
            Self::DanoCritico(p) => format!("Sus críticos hacen {p}% de daño."),
            Self::Golpes(n) => format!("Golpea {n} veces."),
            Self::IgnoraEscudo => "Ignora el escudo.".into(),
            Self::SinLastStand => "Si agota la vida del blanco, cae sin last stand.".into(),
            Self::ApuntaSi(c, a) => format!("Si {}, ataca {}.", c.describir(familia), a.describir()),
            Self::PrimeroSi(c) => format!("Si {}, actúa antes que nadie.", c.describir(familia)),
            Self::MasEscudoSi(c, p) => format!("+{p}% de escudo si {}.", c.describir(familia)),
            Self::MasEscudoPorNegativo(p) => format!("+{p}% de escudo por cada estado negativo propio."),
            Self::EscudoVecinos(p) => format!("Da el {p}% de este escudo a los aliados de al lado."),
            Self::AlRomper(e) => format!("Si le rompen el escudo, {}", reaccion(e)),
            Self::AlRecibir(m, e) if m.is_empty() => format!("Si le golpean, {}", reaccion(e)),
            Self::AlRecibir(m, e) => format!("Si le golpea una carta de {}, {}", lista(m), reaccion(e)),
            Self::PorCadaGolpe(e) if matches!(**e, Self::Estado(_, _, Quien::Blanco)) => reaccion(e).replacen("quien golpea", "Quien le golpea", 1),
            Self::PorCadaGolpe(e) => format!("Por cada golpe que reciba, {}", reaccion(e)),
            Self::RobarSiAguanta(n) => format!("Roba {} si no le rompen el escudo.", cartas(*n)),
            Self::Reflejar(a, p) => format!("Devuelve el {p}% del daño {} que reciba.", accion(a)),
            Self::Resguardo(p) => format!("Recibe −{p}% de daño en esta ronda."),
            Self::SinCriticos => "En esta ronda no recibe críticos.".into(),
            Self::Contencion => "El golpe que rompa su escudo no le quita vida.".into(),
            Self::EsquivaCartasDe(m) => format!("Las cartas de {m:?} no le apuntan si tiene aliados."),
            Self::EnergiaPorCritico(n) => format!("+{n} de energía por cada crítico de tu equipo en la ronda."),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Carta {
    pub id: String,
    pub nombre: String,
    pub material: Material,
    pub hueco: Hueco,
    pub accion: Accion,
    pub coste: u32,
    pub ataque: u32,
    pub escudo: u32,
    pub apunta: Apunta,
    /// Cartas que se buscan entre sí. Casi todas la tienen vacía.
    #[serde(default)]
    pub familia: String,
    pub efectos: Vec<Efecto>,
    /// Se genera a partir de los efectos para que nunca contradiga a las reglas.
    #[serde(default)]
    pub texto: String,
}

impl Carta {
    pub fn describir(&self) -> String {
        let blanco = match self.apunta {
            Apunta::Frente => None,
            Apunta::SinLastStand => Some("Se salta a los que están en last stand.".into()),
            Apunta::Segundo => Some("Se salta al de delante si hay más de uno.".into()),
            a => Some(format!("Ataca {}.", a.describir())),
        };
        let mut texto = blanco.into_iter().chain(self.efectos.iter().map(|e| e.describir(&self.familia))).collect::<Vec<_>>().join(" ");
        // Cada estado se explica solo la primera vez que sale en la carta.
        for e in Estado::TODOS {
            let explica = format!(": {}.", e.explica());
            if let Some(fin) = texto.find(&explica).map(|i| i + explica.len()) {
                let resto = texto.split_off(fin).replace(&explica, ".");
                texto.push_str(&resto);
            }
        }
        texto
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Pasiva {
    EscudoPorRonda(u32),
    /// +1 de energía cada tantas rondas.
    EnergiaCada(u32),
    Critico(u32),
    /// Más moral: más críticos y más barras de last stand.
    Moral(u32),
    /// +1 carta cada tantas rondas.
    CartaCada(u32),
    Puntada(u32),
    CuraPorRonda(u32),
    Costura(u32),
    Relevo(u32),
    /// Más daño con la vida intacta.
    PrimerGolpe(u32),
    /// Más daño por debajo de media vida.
    Furia(u32),
    /// Recibe menos daño por debajo de media vida.
    Firmeza(u32),
    Espinas(u32),
    Veloz(u32),
    /// Al caer, da energía al equipo.
    Herencia(u32),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Nucleo {
    pub id: String,
    pub nombre: String,
    pub material: Material,
    pub pasiva: Pasiva,
    /// Efectos al jugar las cuatro piezas en una ronda.
    pub obra: Vec<Efecto>,
    #[serde(default)]
    pub texto: String,
}

impl Nucleo {
    pub fn describir(&self) -> String {
        let p = match self.pasiva {
            Pasiva::EscudoPorRonda(n) => format!("Empieza cada ronda con {n} de escudo."),
            Pasiva::EnergiaCada(n) => format!("Cada {n} rondas, +1 de energía."),
            Pasiva::Critico(n) => format!("+{n}% de crítico."),
            Pasiva::Moral(n) => format!("+{n} de moral: más críticos y más barras de last stand."),
            Pasiva::CartaCada(n) => format!("Cada {n} rondas, roba 1 carta."),
            Pasiva::Puntada(n) => format!("Puntada hace +{n}% de daño."),
            Pasiva::CuraPorRonda(n) => format!("Se cura {n} al final de la ronda."),
            Pasiva::Costura(n) => format!("Costura le da {n} más de escudo."),
            Pasiva::Relevo(n) => format!("Relevo hace +{n}% de daño."),
            Pasiva::PrimerGolpe(n) => format!("+{n}% de daño con la vida intacta."),
            Pasiva::Furia(n) => format!("+{n}% de daño por debajo de media vida."),
            Pasiva::Firmeza(n) => format!("Recibe -{n}% de daño por debajo de media vida."),
            Pasiva::Espinas(n) => format!("Quien la golpea pierde {n}."),
            Pasiva::Veloz(n) => format!("+{n} de velocidad."),
            Pasiva::Herencia(n) => format!("Al caer, tu equipo gana {n} de energía."),
        };
        let obra: Vec<_> = self.obra.iter().map(|e| e.describir("")).collect();
        format!("{p} Obra maestra: {}", obra.join(" "))
    }
}

/// Receta de una criatura: lo que se guarda y se comparte.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diseno {
    pub nombre: String,
    pub cuerpo: Material,
    /// Ids en orden Cabeza, Manos, Lomo, Cola.
    pub piezas: [String; 4],
    pub nucleo: String,
    /// Acabado ganado en la campaña. Solo cambia el dibujo.
    #[serde(default)]
    pub skin: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Catalogo { pub cartas: Vec<Arc<Carta>>, pub nucleos: Vec<Arc<Nucleo>> }

impl Catalogo {
    pub fn construir(&self, d: &Diseno) -> Result<crate::Criatura, String> {
        let mut cartas = Vec::with_capacity(4);
        for (id, hueco) in d.piezas.iter().zip(Hueco::TODOS) {
            let c = self.cartas.iter().find(|c| &c.id == id).ok_or(format!("No existe la pieza {id}"))?;
            if c.hueco != hueco {
                return Err(format!("{id} no encaja en {hueco:?}"));
            }
            cartas.push(c.clone());
        }
        let nucleo = self.nucleos.iter().find(|n| n.id == d.nucleo).ok_or(format!("No existe el núcleo {}", d.nucleo))?;
        let mut c = crate::Criatura::new(d.nombre.clone(), d.cuerpo, cartas.try_into().unwrap(), nucleo.clone());
        c.skin = d.skin.clone();
        Ok(c)
    }
}
