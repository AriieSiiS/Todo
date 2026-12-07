//! Cambios desde la colección abierta: selección, quitar obras y su estado.

use super::*;

impl PantallaBiblioteca {
    pub(crate) fn con_detalle(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Detalle)) {
        if let Some(d) = &mut self.colecciones.detalle {
            cambio(d);
        }
        cx.notify();
    }

    pub(crate) fn terminar_seleccion(&mut self, cx: &mut Context<Self>) {
        self.con_detalle(cx, |d| {
            d.seleccionando = false;
            d.seleccion.clear();
        });
    }

    /// Quita una obra de la saga o la recupera; con menos de dos obras la
    /// colección desaparece, también de las fichas.
    pub(crate) fn alternar_obra(&mut self, obra: &ElementoBiblioteca, cx: &mut Context<Self>) {
        let Some(detalle) = &self.colecciones.detalle else { return };
        let Some(c) = detalle.catalogo().por_id(&detalle.id).cloned() else { return };
        let fija = detalle.temporadas.is_none();
        let clave = clave_obra(&c, obra);
        let mut cerrar = false;
        self.cambiar(cx, |e| {
            let quitada = e.coleccion_oculta(&clave);
            e.poner_coleccion_oculta(&clave, !quitada);
            if fija && !catalogo().vigente(e, &c) {
                catalogo().disolver_sin_obras(e);
                cerrar = true;
            }
        });
        if cerrar {
            self.con_colecciones(cx, |c| c.detalle = None);
        }
    }

    /// `_estado`: añade o cambia el estado y, al completar algo que no era
    /// un tomo, pide la nota.
    pub(crate) fn estado_obra_coleccion(
        &mut self,
        obra: &ElementoBiblioteca,
        (estado, valorar): (EstadoBiblioteca, bool),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let antes = obra_en_biblioteca(&self.datos.read(cx).espacio, obra).map(|i| i.estado);
        self.poner_estado_obras(std::slice::from_ref(obra), estado, cx);
        let preguntar = valorar && estado == EstadoBiblioteca::Completado && !es_tomo(obra) && antes != Some(EstadoBiblioteca::Completado);
        if preguntar {
            if let Some(id) = obra_en_biblioteca(&self.datos.read(cx).espacio, obra).map(|i| i.id.clone()) {
                self.valorar_si_falta(&id, window, cx);
            }
        }
    }
}
