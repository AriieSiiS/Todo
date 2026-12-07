//! Juegos enlazados con Steam solo en la conexión de Flutter (`links`):
//! Flutter buscaba los logros por ese vínculo y Rust por el enlace a la
//! tienda, así que se copia el vínculo al enlace de la ficha si no tiene.

use todo_dominio::enumerados::TipoBiblioteca;
use todo_dominio::fecha::FechaHora;

use crate::Espacio;

/// Enlace a la tienda de Steam de una app.
pub fn enlace_tienda(app: u64) -> String {
    format!("https://store.steampowered.com/app/{app}/")
}

impl Espacio {
    /// Pone el enlace de la tienda a los juegos enlazados que no tienen
    /// enlace. Devuelve cuántos ha cambiado.
    pub fn completar_enlaces_steam(&mut self, enlaces: &[(String, u64)]) -> usize {
        let ahora = FechaHora::local(self.ahora());
        let mut cambiados = 0;
        for (ficha, app) in enlaces {
            let juego = self.estado.biblioteca.iter_mut().find(|e| &e.id == ficha && e.tipo == TipoBiblioteca::Juego);
            if let Some(juego) = juego.filter(|j| j.enlace.as_deref().is_none_or(|e| e.trim().is_empty())) {
                juego.enlace = Some(enlace_tienda(*app));
                juego.actualizado = Some(ahora.clone());
                cambiados += 1;
            }
        }
        if cambiados > 0 {
            self.marcar_cambio();
        }
        cambiados
    }
}

#[cfg(test)]
mod pruebas {
    use serde_json::json;

    use super::*;

    fn espacio_con_juegos(juegos: &[(&str, Option<&str>)]) -> Espacio {
        let lista: Vec<_> =
            juegos.iter().map(|(id, enlace)| json!({"id": id, "type": "game", "title": id, "status": "inProgress", "externalUrl": enlace})).collect();
        Espacio::new(serde_json::from_value(json!({"libraryItems": lista})).unwrap_or_else(|e| panic!("{e}")))
    }

    #[test]
    fn solo_completa_los_juegos_sin_enlace() {
        let mut espacio = espacio_con_juegos(&[("a", None), ("b", Some("https://store.steampowered.com/app/1/"))]);
        let enlaces = [("a".to_owned(), 250_900), ("b".to_owned(), 2), ("x".to_owned(), 3)];
        assert_eq!(espacio.completar_enlaces_steam(&enlaces), 1);
        let enlace = |id: &str| espacio.estado.biblioteca.iter().find(|e| e.id == id).and_then(|e| e.enlace.clone());
        assert_eq!(enlace("a").as_deref(), Some("https://store.steampowered.com/app/250900/"));
        assert_eq!(enlace("b").as_deref(), Some("https://store.steampowered.com/app/1/"));
    }
}
