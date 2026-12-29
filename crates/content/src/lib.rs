//! Carga y valida el contenido de `data/`, incluido en el ejecutable.
use remiendos_core::*;
use std::sync::Arc;

pub fn catalogo() -> Result<Catalogo, String> {
    let mut cartas: Vec<Carta> = ron::from_str(include_str!("../../../data/piezas.ron")).map_err(|e| format!("piezas.ron: {e}"))?;
    let mut nucleos: Vec<Nucleo> = ron::from_str(include_str!("../../../data/nucleos.ron")).map_err(|e| format!("nucleos.ron: {e}"))?;
    let mut ids: Vec<_> = cartas.iter().map(|c| &c.id).chain(nucleos.iter().map(|n| &n.id)).cloned().collect();
    let total = ids.len();
    ids.sort();
    ids.dedup();
    if ids.len() != total {
        return Err("Hay ids repetidos en data/".into());
    }
    for c in &mut cartas {
        c.texto = c.describir();
    }
    for n in &mut nucleos {
        n.texto = n.describir();
    }
    Ok(Catalogo {
        cartas: cartas.into_iter().map(Arc::new).collect(),
        nucleos: nucleos.into_iter().map(Arc::new).collect(),
    })
}

/// Identifica el contenido: dos jugadores solo pueden enfrentarse si coincide.
pub fn huella() -> u64 {
    let textos = [include_str!("../../../data/piezas.ron"), include_str!("../../../data/nucleos.ron"), REGLAS];
    textos.iter().flat_map(|t| t.bytes()).filter(|b| *b != b'\r').fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn estan_las_132_cartas() {
        let c = catalogo().unwrap();
        assert_eq!((c.cartas.len(), c.nucleos.len()), (132, 24));
        for m in Material::TODOS {
            assert_eq!(c.nucleos.iter().filter(|n| n.material == m).count(), 4);
            for h in Hueco::TODOS {
                assert_eq!(c.cartas.iter().filter(|k| k.material == m && k.hueco == h).count(), if h == Hueco::Manos { 4 } else { 6 });
            }
        }
        // Una familia de una sola carta sigue valiendo: el mazo lleva dos copias. Un texto larguísimo no cabe en la carta.
        for k in &c.cartas { assert!(k.texto.chars().count() <= 150, "{}: {}", k.nombre, k.texto) }
    }
    #[test]
    fn casi_ninguna_carta_repite_a_otra() {
        let c = catalogo().unwrap();
        let mut textos: Vec<_> = c.cartas.iter().map(|k| &k.texto).collect();
        textos.sort();
        textos.dedup();
        assert!(textos.len() >= 105, "{} textos distintos", textos.len());
    }
}
