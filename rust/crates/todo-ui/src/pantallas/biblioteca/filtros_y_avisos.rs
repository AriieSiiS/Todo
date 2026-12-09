//! Cambiar área, estado, tipo y año; menús y avisos (con deshacer).

use super::*;

impl PantallaBiblioteca {
    pub(crate) fn poner_area(&mut self, area: Area, cx: &mut Context<Self>) {
        self.area = area;
        self.menu = None;
        self.menu_contextual = None;
        self.guardar_vista("libraryAreaView", Some(area.id()), cx);
        cx.notify();
    }

    pub(crate) fn poner_estado(&mut self, estado: Option<EstadoBiblioteca>, cx: &mut Context<Self>) {
        let cual = self.cual();
        self.filtros[cual].estado = estado;
        if !self.propositos() {
            if let Some(s) = estado {
                self.guardar_vista("libraryStatusView", Some(s.texto()), cx);
            }
            let anios = self.datos.read(cx).espacio.biblioteca_anios(false);
            if estado == Some(EstadoBiblioteca::Completado) && !anios.contains(&self.filtros[0].anio) {
                self.filtros[0].anio = self.datos.read(cx).espacio.ahora().year();
            }
        }
        cx.notify();
    }

    pub(crate) fn poner_tipo(&mut self, tipo: Option<TipoBiblioteca>, cx: &mut Context<Self>) {
        let cual = self.cual();
        self.filtros[cual].tipo = tipo;
        if !self.propositos() {
            self.guardar_vista("libraryTypeView", tipo.map(TipoBiblioteca::texto), cx);
        }
        cx.notify();
    }

    pub(crate) fn poner_anio(&mut self, anio: i32, cx: &mut Context<Self>) {
        let cual = self.cual();
        self.filtros[cual].anio = anio;
        self.filtros[cual].explorado = None;
        cx.notify();
    }

    /// Fila de «Años»: en Biblioteca enseña todo lo de ese año (o todo).
    pub(crate) fn explorar_anio(&mut self, anio: Option<i32>, cx: &mut Context<Self>) {
        if self.propositos() {
            if let Some(anio) = anio {
                self.poner_anio(anio, cx);
            }
            return;
        }
        self.filtros[0].explorado = anio;
        self.filtros[0].estado = None;
        cx.notify();
    }

    pub(crate) fn abrir_menu(&mut self, menu: MenuBiblioteca, ancla: Ancla, cx: &mut Context<Self>) {
        self.menu = Some((menu, ancla));
        cx.notify();
    }

    pub(crate) fn cerrar_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        cx.notify();
    }

    /// `SnackBar` de 4 segundos.
    pub(crate) fn avisar(&mut self, texto: impl Into<String>, cx: &mut Context<Self>) {
        self.poner_aviso(texto.into(), None, cx);
    }

    /// Aviso con «Deshacer», que vuelve la obra a su estado anterior.
    pub(crate) fn avisar_con_deshacer(&mut self, texto: String, deshacer: Deshacer, cx: &mut Context<Self>) {
        self.poner_aviso(texto, Some(deshacer), cx);
    }

    pub(super) fn poner_aviso(&mut self, texto: String, deshacer: Option<Deshacer>, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |a| a.numero + 1);
        self.aviso = Some(AvisoBiblioteca { texto, numero, deshacer });
        cx.notify();
        cx.spawn(async move |pantalla, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = pantalla.update(cx, |p, cx| {
                if p.aviso.as_ref().is_some_and(|a| a.numero == numero) {
                    p.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn dibujar_aviso(&self, cx: &Context<Self>) -> Option<Aviso> {
        let a = self.aviso.as_ref()?;
        let aviso = Aviso::new(a.texto.clone());
        let Some(deshacer) = a.deshacer.clone() else { return Some(aviso) };
        let yo = cx.weak_entity();
        Some(aviso.accion("Deshacer", move |_, cx| {
            let _ = yo.update(cx, |p, cx| {
                p.aviso = None;
                p.cambiar(cx, |e| deshacer(e));
            });
        }))
    }
}
