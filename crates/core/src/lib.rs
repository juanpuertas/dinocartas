//! Reglas de Remiendos. Sin interfaz ni red: entran planes, salen eventos.
mod combate;
mod rng;
mod tipos;
pub use combate::*;
pub use rng::Rng;
pub use tipos::*;

/// Cambia con cada ajuste de reglas: en red solo se juntan partidas con las mismas.
pub const REGLAS: &str = "3-132-cartas";
