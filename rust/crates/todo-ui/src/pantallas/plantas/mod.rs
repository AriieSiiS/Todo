//! Pantalla Plantas (`plants_page.dart`): las plantas activas en una
//! rejilla, con su ficha, el historial de fotos y el editor.
//!
//! - `lista`: búsqueda, píldoras de ubicación y seguridad, y la rejilla.
//! - `ficha`: la planta abierta, con «Archivar», «Eliminar» y «Editar».
//! - `historial`: el historial visual, la comparación y «Guardar foto».
//! - `editor`: «Añadir planta» y «Editar planta», con sus rutinas.
//! - `imagen`: dónde están las imágenes y cómo se pintan.
//!
//! Las imágenes de Flutter se leen de `Documents\Todo\plants` sin tocarlas;
//! las nuevas se guardan en `Documents\Todo-rust\plants`.

mod editor;
mod ficha;
mod historial;
mod imagen;
mod lista;

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, App, AppContext, Context, Div, Entity, Rgba, UniformListScrollHandle, Window};
use todo_almacen::imagenes;
use todo_aplicacion::plantas_tareas::etiqueta_seguridad;
use todo_dominio::enumerados::{SeguridadGatos, TipoCuidado};
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::{self, Accion, Dialogo};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, pagina, Tema};

use crate::datos::Datos;
use crate::editores::Cerrar;
use editor::EditorPlanta;
use ficha::{EventoFicha, FichaPlanta};

pub const SECCION: &str = "plants";
/// «Todas» en las píldoras de ubicación.
const TODAS: &str = "Todas";

/// Dibujo: la ficha y el editor en 10 (sus menús en 12), el historial en
/// 14, lo que este abre en 16, las confirmaciones en 20 y los selectores
/// de fecha en 30.
const PRIORIDAD: usize = 10;
const PRIORIDAD_ENCIMA: usize = 14;
const PRIORIDAD_CONFIRMAR: usize = 20;

pub struct PantallaPlantas {
    datos: Entity<Datos>,
    busqueda: Entity<Campo>,
    ubicacion: String,
    seguridad: Option<SeguridadGatos>,
    rejilla: UniformListScrollHandle,
    medida: Medida,
    ficha: Option<Entity<FichaPlanta>>,
    editor: Option<Entity<EditorPlanta>>,
    /// Planta que se va a eliminar (falta confirmarlo).
    borrar: Option<String>,
    aviso: Option<(String, u32)>,
}

impl PantallaPlantas {
    pub fn new(datos: Entity<Datos>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let tema = Tema::actual(cx);
        let busqueda = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Buscar plantas").pista("Nombre, especie, ubicación o etiqueta…"));
        cx.subscribe(&busqueda, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        Self {
            datos,
            busqueda,
            ubicacion: TODAS.to_owned(),
            seguridad: None,
            rejilla: UniformListScrollHandle::new(),
            medida: Medida::default(),
            ficha: None,
            editor: None,
            borrar: None,
            aviso: None,
        }
    }

    /// `SnackBar` de cuatro segundos.
    fn avisar(&mut self, texto: String, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |(_, n)| n + 1);
        self.aviso = Some((texto, numero));
        cx.notify();
        cx.spawn(async move |pantalla, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = pantalla.update(cx, |p, cx| {
                if p.aviso.as_ref().is_some_and(|(_, n)| *n == numero) {
                    p.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// `_showPlantDetails`.
    fn abrir(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let ficha = cx.new(|_| FichaPlanta::new(datos, id.clone()));
        cx.subscribe_in(&ficha, window, move |p, _, evento: &EventoFicha, window, cx| {
            if !matches!(evento, EventoFicha::Aviso(_)) {
                p.ficha = None;
            }
            match evento {
                EventoFicha::Cerrar => {}
                EventoFicha::Editar => p.abrir_editor(Some(id.clone()), window, cx),
                EventoFicha::Archivar => p.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.archivar_planta(&id, true))),
                EventoFicha::Eliminar => p.borrar = Some(id.clone()),
                EventoFicha::Aviso(texto) => p.avisar(texto.clone(), cx),
            }
            cx.notify();
        })
        .detach();
        self.ficha = Some(ficha);
        cx.notify();
    }

    /// `_showPlantEditor`: nueva (`None`) o la que se edita.
    fn abrir_editor(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorPlanta::new(datos, id, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor = None;
            cx.notify();
        })
        .detach();
        self.editor = Some(editor);
        cx.notify();
    }

    fn eliminar(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.borrar.take() else { return };
        let mut sobran = Vec::new();
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| sobran = e.borrar_planta(&id)));
        sobran.iter().for_each(|r| imagenes::borrar(SECCION, r));
        cx.notify();
    }

    /// «Eliminar planta».
    fn confirmacion(&self, tema: &Tema, cx: &mut Context<Self>) -> Option<Dialogo> {
        self.borrar.as_ref()?;
        let yo = cx.weak_entity();
        let no: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |p, cx| {
                p.borrar = None;
                cx.notify();
            });
        });
        let texto = "Se eliminarán también su imagen, el historial de fotos y todas las tareas de cuidado enlazadas.";
        Some(confirmar("planta", ("Eliminar planta", texto), no, cx.listener(|p, _, _, cx| p.eliminar(cx)), tema))
    }
}

impl Render for PantallaPlantas {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let anadir = boton::accion_cabecera("plantas-anadir", i::ADD_ROUNDED, "Añadir planta")
            .on_click(cx.listener(|p, _, window, cx| p.abrir_editor(None, window, cx)));
        let confirmacion = self.confirmacion(&tema, cx);
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(pagina::cabecera("Plantas", anadir, &tema))
            .child(div().h(px(14.0)).flex_none())
            .child(div().flex_1().min_h_0().child(lista::vista(self, &tema, window, cx)))
            .children(self.ficha.clone())
            .children(self.editor.clone())
            .children(confirmacion)
            .children(self.aviso.as_ref().map(|(t, _)| Aviso::new(t.clone())))
    }
}

/// Confirmación de borrado: «Cancelar» y el «Eliminar» relleno.
fn confirmar(
    id: &str,
    (titulo, texto): (&'static str, &'static str),
    no: Accion,
    si: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut App) + 'static,
    tema: &Tema,
) -> Dialogo {
    let cancelar = {
        let no = no.clone();
        boton::texto(format!("{id}-cancelar-borrar"), "Cancelar", tema).on_click(move |_, w, cx| no(w, cx))
    };
    let eliminar = boton::relleno_de_color(format!("{id}-confirmar-borrar"), "Eliminar", tema.acento, boton::tinta_relleno(tema)).on_click(si);
    Dialogo::new(titulo, dialogo::texto(texto, tema), move |w, cx| no(w, cx)).accion(cancelar).accion(eliminar).prioridad(PRIORIDAD_CONFIRMAR)
}

/// `_PlantSafetyBadge`: la compacta va en las tarjetas.
fn insignia(seguridad: SeguridadGatos, compacta: bool) -> Div {
    let (fondo, tinta): (Rgba, Rgba) = match seguridad {
        SeguridadGatos::NoToxica => (argb(0xFFDC_EEDB), argb(0xFF31_5F35)),
        SeguridadGatos::Precaucion => (argb(0xFFFF_EDC4), argb(0xFF74_530B)),
        SeguridadGatos::Toxica => (argb(0xFFF8_D7D2), argb(0xFF8A_3028)),
        SeguridadGatos::SinVerificar => (argb(0xFFE9_E6E0), argb(0xFF62_5D55)),
    };
    let texto = if compacta && seguridad == SeguridadGatos::NoToxica { "Apta para gatos" } else { etiqueta_seguridad(seguridad) };
    let (h, v, tam) = if compacta { (8.0, 4.0, 10.0) } else { (11.0, 6.0, 12.0) };
    div().flex_none().px(px(h)).py(px(v)).rounded_full().bg(fondo).child(Texto::new(texto, tinta).tam(tam).peso(700).una_linea())
}

/// `_plantCareIcon`.
fn icono_cuidado(tipo: TipoCuidado) -> char {
    match tipo {
        TipoCuidado::Riego => i::WATER_DROP_OUTLINED,
        TipoCuidado::Abonado => i::SCIENCE_OUTLINED,
        TipoCuidado::Revision => i::SEARCH_ROUNDED,
        TipoCuidado::Trasplante => i::LOCAL_FLORIST_OUTLINED,
        TipoCuidado::Poda => i::CONTENT_CUT_ROUNDED,
        TipoCuidado::Limpieza => i::CLEANING_SERVICES_OUTLINED,
        TipoCuidado::Pulverizacion => i::GRAIN_ROUNDED,
        TipoCuidado::Personalizada => i::TASK_ALT_ROUNDED,
    }
}

/// Encabezado de bloque (`titleMedium`).
fn titulo(texto: &'static str, tema: &Tema) -> Texto {
    Texto::titulo_medio(texto, tema.texto_fuerte)
}
