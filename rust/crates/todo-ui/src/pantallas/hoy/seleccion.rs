//! Barra de selección del tablero y sus acciones en grupo.

use gpui_kit::{div, prelude::*, px, AnyElement, Context};
use todo_dominio::enumerados::EstadoTarea;
use todo_dominio::tarea::Tarea;
use todo_ui_kit::boton;
use todo_ui_kit::iconos as i;
use todo_ui_kit::texto::Texto;

use super::dialogos::DialogoHoy;
use super::{PantallaHoy, Vista};

impl PantallaHoy {
    /// Ids elegidos de tareas que existen y cumplen `pasa` (`_selectedTasks`).
    fn elegidas_que(&self, cx: &Context<Self>, pasa: impl Fn(&Tarea) -> bool) -> Vec<String> {
        let estado = &self.datos.read(cx).espacio.estado;
        self.elegidas.iter().filter(|id| estado.tarea(id).is_some_and(&pasa)).cloned().collect()
    }

    fn salir_de_seleccion(&mut self, cx: &mut Context<Self>) {
        self.seleccionando = false;
        self.elegidas.clear();
        cx.notify();
    }

    /// `_toggleVisibleSelection`: elige todas las visibles o, si ya lo están, ninguna.
    fn alternar_visibles(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        if ids.is_empty() {
            return;
        }
        self.seleccionando = true;
        if ids.iter().all(|id| self.elegidas.contains(id)) {
            for id in &ids {
                self.elegidas.remove(id);
            }
        } else {
            self.elegidas.extend(ids);
        }
        if self.elegidas.is_empty() {
            self.seleccionando = false;
        }
        cx.notify();
    }

    fn mover_elegidas_a_manana(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.elegidas.iter().cloned().collect();
        if ids.is_empty() {
            return;
        }
        let manana = self.dia + chrono::Days::new(1);
        self.cambiar(cx, |e| e.mover_a_dia(&ids, manana));
        self.salir_de_seleccion(cx);
    }

    fn completar_elegidas(&mut self, cx: &mut Context<Self>) {
        let ids = self.elegidas_que(cx, |t| t.estado != EstadoTarea::Completada);
        if !ids.is_empty() {
            self.cambiar(cx, |e| e.completar_varias(&ids));
            self.salir_de_seleccion(cx);
        }
    }

    fn reabrir_elegidas(&mut self, cx: &mut Context<Self>) {
        let ids = self.elegidas_que(cx, |t| t.estado == EstadoTarea::Completada);
        if !ids.is_empty() {
            self.cambiar(cx, |e| e.reabrir_varias(&ids));
            self.salir_de_seleccion(cx);
        }
    }

    fn pedir_borrar_elegidas(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.elegidas.iter().cloned().collect();
        if !ids.is_empty() {
            self.abrir_dialogo(DialogoHoy::Borrar { ids, seleccion: true }, cx);
        }
    }
}

/// Ids de lo que se ve: tareas del tablero y, si están abiertas, completadas.
fn visibles(v: &Vista) -> Vec<String> {
    let mut ids: Vec<String> = v.tareas().iter().map(|t| t.id.clone()).collect();
    if v.pantalla.ver_completadas {
        ids.extend(v.espacio.completadas_del_dia(v.pantalla.dia).into_iter().map(|c| c.id));
    }
    ids
}

pub fn barra(v: &Vista, cx: &Context<PantallaHoy>) -> AnyElement {
    let elegidas: Vec<&Tarea> = v.pantalla.elegidas.iter().filter_map(|id| v.espacio.estado.tarea(id)).collect();
    let con_activas = elegidas.iter().any(|t| t.estado != EstadoTarea::Completada);
    let con_completadas = elegidas.iter().any(|t| t.estado == EstadoTarea::Completada);
    let ids_visibles = visibles(v);
    let tema = &v.tema;
    div()
        .w_full()
        .px(px(18.0))
        .py(px(14.0))
        .bg(tema.panel_alt)
        .border_b_1()
        .border_color(tema.borde_panel)
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .child(Texto::titulo_medio(format!("{} seleccionadas", elegidas.len()), tema.texto_fuerte))
        .child(
            boton::contorno("seleccionar-visibles", tema)
                .child(boton::etiqueta("Seleccionar visibles", tema.texto_fuerte))
                .on_click(cx.listener(move |p, _, _, cx| p.alternar_visibles(ids_visibles.clone(), cx))),
        )
        .when(con_activas, |d| {
            d.child(
                boton::relleno_con_icono("elegidas-manana", i::EAST_ROUNDED, "Mañana", tema).on_click(cx.listener(|p, _, _, cx| p.mover_elegidas_a_manana(cx))),
            )
            .child(
                boton::relleno_con_icono("elegidas-completar", i::CHECK_ROUNDED, "Completar", tema)
                    .on_click(cx.listener(|p, _, _, cx| p.completar_elegidas(cx))),
            )
        })
        .when(con_completadas, |d| {
            d.child(boton::relleno_con_icono("elegidas-reabrir", i::UNDO_ROUNDED, "Reabrir", tema).on_click(cx.listener(|p, _, _, cx| p.reabrir_elegidas(cx))))
        })
        .child(
            boton::relleno_con_icono("elegidas-borrar", i::DELETE_OUTLINE_ROUNDED, "Borrar", tema)
                .on_click(cx.listener(|p, _, _, cx| p.pedir_borrar_elegidas(cx))),
        )
        .into_any_element()
}
