//! Abrir, cerrar y mover la ficha, cambiar de pestaña y de estado, y sus capas.

use super::*;

impl PantallaBiblioteca {
    pub(crate) fn abrir_ficha(&mut self, id: &str, ids: Rc<[String]>, window: &mut Window, cx: &mut Context<Self>) {
        self.ficha = Some(Ficha::nueva(id, ids, &self.datos.read(cx).espacio));
        window.focus(&self.foco_ficha, cx);
        cx.notify();
    }

    pub(crate) fn cerrar_ficha(&mut self, cx: &mut Context<Self>) {
        self.ficha = None;
        cx.notify();
    }

    pub(crate) fn mover_ficha(&mut self, delta: isize, ciclico: bool, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        if let Some(f) = &mut self.ficha {
            f.mover(delta, ciclico, &datos.read(cx).espacio);
        }
        cx.notify();
    }

    pub(crate) fn con_ficha(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Ficha)) {
        if let Some(f) = &mut self.ficha {
            cambio(f);
        }
        cx.notify();
    }

    pub(crate) fn poner_pestana_ficha(&mut self, pestana: usize, cx: &mut Context<Self>) {
        self.con_ficha(cx, |f| {
            if f.pestana != pestana {
                f.vista_estadisticas = 0;
            }
            f.pestana = pestana;
        });
    }

    pub(crate) fn ver_notas_ficha(&mut self, ver: bool, cx: &mut Context<Self>) {
        self.con_ficha(cx, |f| f.notas = ver);
    }

    pub(crate) fn abrir_menu_estado(&mut self, ancla: Ancla, cx: &mut Context<Self>) {
        self.con_ficha(cx, |f| f.menu_estado = Some(ancla));
    }

    /// Cambia el estado de una obra; al completarla avisa con «Deshacer»
    /// (`_completeLibraryItem`).
    pub(crate) fn cambiar_estado(&mut self, id: &str, estado: EstadoBiblioteca, window: &mut Window, cx: &mut Context<Self>) {
        let mut anterior = None;
        self.cambiar(cx, |e| anterior = e.poner_estado_obra(id, estado, None));
        if let (Some(anterior), EstadoBiblioteca::Completado) = (anterior, estado) {
            let titulo = self.datos.read(cx).espacio.obra(id).map(|e| e.titulo.clone()).unwrap_or_default();
            let obra = id.to_owned();
            let deshacer = Rc::new(move |e: &mut Espacio| {
                e.poner_estado_obra(&obra, anterior, None);
            });
            self.avisar_con_deshacer(format!("“{titulo}” marcado como completado."), deshacer, cx);
            self.valorar_si_falta(id, window, cx);
        }
        self.con_ficha(cx, |f| f.menu_estado = None);
    }
}

/// Menú de estados bajo la pastilla y el diálogo de las notas completas.
pub fn capas(p: &PantallaBiblioteca, window: &mut Window, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let Some(f) = p.ficha.as_ref() else { return Vec::new() };
    let Some(e) = p.datos.read(cx).espacio.obra(f.id()) else { return Vec::new() };
    let mut capas: Vec<AnyElement> = dialogo(p, window, cx).into_iter().collect();
    let yo = cx.weak_entity();
    capas.extend(f.menu_estado.map(|ancla| menu_estado(e, ancla, cx)));
    capas.extend(super::super::ficha_citas::capas(&f.citas, window, cx));
    capas.extend(super::super::ficha_logros::capas(&f.logros, window, cx));
    if f.notas {
        let tema = Tema::actual(cx);
        let nota = e.ficha.note.clone().unwrap_or_default();
        let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
            let _ = yo.update(cx, |p, cx| p.ver_notas_ficha(false, cx));
        };
        let cerrar = Rc::new(cerrar);
        let boton = {
            let cerrar = cerrar.clone();
            todo_ui_kit::boton::contorno("cerrar-notas", &tema)
                .child(todo_ui_kit::boton::etiqueta("Cerrar", tema.texto_fuerte))
                .on_click(move |_, w, cx| cerrar(w, cx))
        };
        let texto = div().w(px(560.0)).child(dialogo::texto(nota, &tema).seleccionable("notas-completas"));
        capas.push(Dialogo::new("Notas", texto, move |w, cx| cerrar(w, cx)).accion(boton).prioridad(PRIORIDAD + 2).into_any_element());
    }
    capas
}

/// Pendiente, En curso y Completado, con la marca en el actual.
pub(super) fn menu_estado(e: &ElementoBiblioteca, ancla: Ancla, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let yo = cx.weak_entity();
    let opciones = [EstadoBiblioteca::Pendiente, EstadoBiblioteca::EnCurso, EstadoBiblioteca::Completado].map(|s| {
        let (yo, id) = (yo.clone(), e.id.clone());
        Opcion::new(textos::estado_singular(Some(s)), move |window, cx| {
            let _ = yo.update(cx, |p, cx| p.cambiar_estado(&id, s, window, cx));
        })
        .marcada(s == e.estado)
    });
    let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
        let _ = yo.update(cx, |p, cx| p.con_ficha(cx, |f| f.menu_estado = None));
    };
    let alto = match ancla {
        Ancla::Boton(b) => f32::from(b.size.height),
        Ancla::Raton(_) => 0.0,
    };
    Menu::new(opciones.into(), ancla, cerrar).desplazado(alto + 2.0, None).sobre(PRIORIDAD + 2).into_any_element()
}
