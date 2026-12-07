//! Botones de Steam de Biblioteca: «Actualizar logros de esta vista»
//! (`_refreshVisibleGames`) y actualizar los logros de la ficha abierta.
//! Todo lo de red va en segundo plano.

use gpui_kit::{div, prelude::*, px, AnyElement, Context};
use todo_almacen::steam_red::{self, vista};
use todo_dominio::enumerados::TipoBiblioteca;
use todo_ui_kit::{boton, globo, iconos as i, Tema};

use super::PantallaBiblioteca;
use crate::pantallas::miniaturas::comun::girando;

/// Qué se está actualizando (para no lanzarlo dos veces y enseñarlo).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Actualizando {
    Vista,
    Ficha,
}

/// El botón de actualizar o, mientras dura, el círculo que gira.
pub fn boton_actualizar(id: &'static str, icono: char, ocupado: bool, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    if ocupado {
        return div().size(px(40.0)).flex_none().flex().items_center().justify_center().child(girando(20.0, 2.0, tema.m3_primario)).into_any_element();
    }
    let ficha = id == "actualizar-logros-ficha";
    let color = if ficha { tema.m3_variante } else { tema.m3_icono };
    boton::de_icono(id, icono, color)
        .tooltip(globo::de(if ficha { "Actualizar logros" } else { "Actualizar logros de esta vista" }))
        .on_click(cx.listener(move |p, _, _, cx| if ficha { p.actualizar_logros_ficha(cx) } else { p.actualizar_logros_vista(cx) }))
        .into_any_element()
}

pub const ICONO_VISTA: char = i::SYNC_ROUNDED;
pub const ICONO_FICHA: char = i::REFRESH_ROUNDED;

impl PantallaBiblioteca {
    /// Vuelve a leer los logros guardados (rejilla y ficha abierta).
    fn releer_logros(&mut self, cx: &mut Context<Self>) {
        let espacio = &self.datos.read(cx).espacio;
        self.logros = super::logros_guardados(espacio);
        if let Some(ficha) = &mut self.ficha {
            ficha.cargar(espacio);
        }
        cx.notify();
    }

    fn al_terminar(&mut self, resultado: Result<String, String>, cx: &mut Context<Self>) {
        self.actualizando = None;
        self.releer_logros(cx);
        match resultado {
            Ok(texto) | Err(texto) if !texto.is_empty() => self.avisar(texto, cx),
            _ => {}
        }
    }

    fn juegos_visibles(&self, cx: &Context<Self>) -> Vec<vista::Ficha> {
        let f = self.filtros(cx);
        let espacio = &self.datos.read(cx).espacio;
        let elementos = espacio.biblioteca_visible(&f, &|id| self.porcentaje_logros(id));
        elementos.iter().filter(|e| e.tipo == TipoBiblioteca::Juego).map(|e| vista::Ficha { id: e.id.clone(), titulo: e.titulo.clone() }).collect()
    }

    pub(super) fn actualizar_logros_vista(&mut self, cx: &mut Context<Self>) {
        if self.actualizando.is_some() {
            return;
        }
        let fichas = self.juegos_visibles(cx);
        if fichas.is_empty() {
            self.avisar("No hay juegos en esta vista.", cx);
            return;
        }
        self.actualizando = Some(Actualizando::Vista);
        cx.notify();
        cx.spawn(async move |p, cx| {
            let resultado = cx.background_executor().spawn(async move { vista::actualizar(&fichas).map(|r| r.texto()) }).await;
            let _ = p.update(cx, |p, cx| p.al_terminar(resultado, cx));
        })
        .detach();
    }

    /// Logros de la ficha abierta (el botón de la pestaña Logros).
    pub(super) fn actualizar_logros_ficha(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.ficha.as_ref().map(|f| f.id().to_owned()) else { return };
        let Some(obra) = self.datos.read(cx).espacio.obra(&id) else { return };
        let (titulo, enlace) = (obra.titulo.clone(), obra.enlace.clone());
        if self.actualizando.is_some() {
            return;
        }
        self.actualizando = Some(Actualizando::Ficha);
        if let Some(ficha) = &mut self.ficha {
            ficha.logros.actualizando = true;
        }
        cx.notify();
        cx.spawn(async move |p, cx| {
            let resultado = cx.background_executor().spawn(async move { logros_de_ficha(&id, &titulo, enlace.as_deref()) }).await;
            let _ = p.update(cx, |p, cx| p.al_terminar(resultado.map(|()| String::new()), cx));
        })
        .detach();
    }
}

/// El juego del enlace a la tienda o, si no hay, el enlazado en Steam.
fn logros_de_ficha(id: &str, titulo: &str, enlace: Option<&str>) -> Result<(), String> {
    let app = match enlace.and_then(todo_almacen::steam::app_de) {
        Some(app) => app,
        None => steam_red::app_enlazada(id, titulo, &steam_red::juegos(true)?)?.ok_or("Este juego no está enlazado con Steam.")?,
    };
    steam_red::logros(app, true).map(|_| ())
}
