//! Navegación: sección actual, orden del menú y modo oscuro.

use todo_dominio::enumerados::Seccion;

use crate::Espacio;

/// Secciones que ya existen en la app en Rust (el resto sigue en Flutter).
pub const MIGRADAS: [Seccion; 17] = [
    Seccion::Hoy,
    Seccion::Enfoque,
    Seccion::Notas,
    Seccion::Proyectos,
    Seccion::Categorias,
    Seccion::Gastos,
    Seccion::Calendario,
    Seccion::Biblioteca,
    Seccion::Hogar,
    Seccion::Miniaturas,
    Seccion::Ropa,
    Seccion::Completadas,
    Seccion::Diario,
    Seccion::Viajes,
    Seccion::Plantas,
    Seccion::Recetas,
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

    /// `reorderNavigation`: mueve la entrada `desde` del menú al hueco
    /// `hasta` (contado con la entrada aún en su sitio). Las secciones que
    /// no salen en el menú conservan su posición.
    pub fn ordenar_menu(&mut self, desde: usize, hasta: usize) {
        let mut menu = self.menu();
        if desde >= menu.len() || hasta > menu.len() {
            return;
        }
        let hasta = if hasta > desde { hasta - 1 } else { hasta };
        let seccion = menu.remove(desde);
        menu.insert(hasta.min(menu.len()), seccion);
        let mut siguiente = menu.into_iter();
        let completo = self.estado.orden_menu_completo();
        let visibles = self.menu();
        self.estado.orden_menu = completo.into_iter().map(|s| if visibles.contains(&s) { siguiente.next().unwrap_or(s) } else { s }).collect();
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
        // Lo que falta va detrás de su anterior en el orden por defecto:
        // Diario, Viajes y Enfoque tras Recetas (que va tras Hoy) y Proyectos
        // tras Notas.
        assert_eq!(&menu[..6], &[Seccion::Hoy, Seccion::Recetas, Seccion::Diario, Seccion::Viajes, Seccion::Enfoque, Seccion::Proyectos]);
        assert_eq!(menu.last(), Some(&Seccion::Ajustes));
        assert!(!menu.contains(&Seccion::Notas));
        assert!(!menu.contains(&Seccion::Completadas));
    }

    #[test]
    fn ordenar_mueve_la_entrada_como_dart() {
        let mut e = espacio(r#"{"navOrder":["today","inbox","projects"]}"#);
        e.ordenar_menu(2, 0);
        assert_eq!(&e.estado.orden_menu[..3], &[Seccion::Proyectos, Seccion::Hoy, Seccion::Notas]);
        // Hacia abajo el hueco cuenta la entrada que se mueve.
        e.ordenar_menu(0, 2);
        assert_eq!(&e.estado.orden_menu[..3], &[Seccion::Hoy, Seccion::Proyectos, Seccion::Notas]);
    }

    #[test]
    fn lo_oculto_no_se_mueve() {
        // Enfoque está oculto: no sale en el menú y conserva su sitio.
        let mut e = espacio(r#"{"navOrder":["today","focus","inbox","completed","settings"],"visibilitySettings":{"hiddenSections":["focus"]}}"#);
        e.ordenar_menu(1, 0);
        assert_eq!(&e.estado.orden_menu[..3], &[Seccion::Notas, Seccion::Enfoque, Seccion::Hoy]);
    }

    #[test]
    fn las_que_faltan_van_tras_su_anterior() {
        let e = espacio(r#"{"navOrder":["settings","today"]}"#);
        let orden = e.estado.orden_menu_completo();
        assert_eq!(&orden[..3], &[Seccion::Ajustes, Seccion::Hoy, Seccion::Notas]);
    }
}
