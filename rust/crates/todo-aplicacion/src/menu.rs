//! Navegación: sección actual, orden del menú y modo oscuro.

use todo_dominio::enumerados::Seccion;

use crate::Espacio;

/// Secciones que ya existen en la app en Rust (el resto sigue en Flutter).
pub const MIGRADAS: [Seccion; 11] = [
    Seccion::Hoy,
    Seccion::Notas,
    Seccion::Proyectos,
    Seccion::Categorias,
    Seccion::Calendario,
    Seccion::Biblioteca,
    Seccion::Hogar,
    Seccion::Miniaturas,
    Seccion::Ropa,
    Seccion::Completadas,
    Seccion::Ajustes,
];

impl Espacio {
    /// Entradas del menú lateral, en el orden que eligió el usuario.
    pub fn menu(&self) -> Vec<Seccion> {
        self.estado.menu_visible().into_iter().filter(|s| MIGRADAS.contains(s)).collect()
    }

    pub fn seccion(&self) -> Seccion {
        let actual = self.estado.seccion;
        if MIGRADAS.contains(&actual) {
            return actual;
        }
        self.menu().first().copied().unwrap_or(Seccion::Hoy)
    }

    pub fn poner_seccion(&mut self, seccion: Seccion) {
        self.estado.seccion = seccion;
        self.marcar_cambio();
    }

    pub fn poner_modo_oscuro(&mut self, oscuro: bool) {
        self.estado.modo_oscuro = oscuro;
        self.marcar_cambio();
    }

    /// Mueve una entrada visible del menú a otra posición visible.
    pub fn reordenar_menu(&mut self, desde: Seccion, hasta: Seccion) {
        let orden = &mut self.estado.orden_menu;
        let (Some(i), Some(j)) = (orden.iter().position(|s| *s == desde), orden.iter().position(|s| *s == hasta)) else {
            return;
        };
        let seccion = orden.remove(i);
        orden.insert(j, seccion);
        self.marcar_cambio();
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use todo_dominio::Estado;

    fn espacio(json: &str) -> Espacio {
        Espacio::new(serde_json::from_str::<Estado>(json).unwrap())
    }

    #[test]
    fn el_menu_oculta_lo_no_migrado_y_lo_oculto() {
        let e = espacio(r#"{"navOrder":["today","recipes","inbox","settings"],"visibilitySettings":{"hiddenSections":["inbox"]}}"#);
        let menu = e.menu();
        assert_eq!(&menu[..2], &[Seccion::Hoy, Seccion::Ajustes]);
        assert!(!menu.contains(&Seccion::Recetas));
        assert!(!menu.contains(&Seccion::Completadas));
    }

    #[test]
    fn reordenar_mueve_la_entrada() {
        let mut e = espacio(r#"{"navOrder":["today","inbox","projects"]}"#);
        e.reordenar_menu(Seccion::Proyectos, Seccion::Hoy);
        assert_eq!(&e.estado.orden_menu[..3], &[Seccion::Proyectos, Seccion::Hoy, Seccion::Notas]);
    }
}
