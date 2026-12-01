//! La planta abierta (`_showPlantDetails` y `_PlantDetailContent`): la
//! imagen, los cuidados, la seguridad, las rutinas, las fuentes y las
//! notas, con «Archivar», «Eliminar», «Historial visual» y «Editar».

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, App, AppContext, Context, Div, Entity, EventEmitter, Rgba, Window};
use todo_aplicacion::plantas::fecha_corta;
use todo_aplicacion::plantas_tareas::texto_frecuencia;
use todo_dominio::plantas::{Planta, RutinaPlanta};
use todo_ui_kit::dialogo::{self, Accion, Hueco};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::lista::Fila;
use todo_ui_kit::superficie::{borde_de_color, divisor};
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::historial::Historial;
use super::{icono_cuidado, imagen, insignia, titulo, PRIORIDAD};
use crate::datos::Datos;
use crate::editores::Cerrar;

const ANCHO: f32 = 1040.0;
const ALTO: f32 = 820.0;

/// Lo que se eligió al cerrar la ficha (Flutter la cierra y después actúa).
pub enum EventoFicha {
    Cerrar,
    Editar,
    Archivar,
    /// Pide confirmación en la página.
    Eliminar,
    Aviso(String),
}

pub struct FichaPlanta {
    datos: Entity<Datos>,
    id: String,
    historial: Option<Entity<Historial>>,
}

impl EventEmitter<EventoFicha> for FichaPlanta {}

impl FichaPlanta {
    pub fn new(datos: Entity<Datos>, id: String) -> Self {
        Self { datos, id, historial: None }
    }

    fn abrir_historial(&mut self, cx: &mut Context<Self>) {
        let (datos, id) = (self.datos.clone(), self.id.clone());
        let historial = cx.new(|_| Historial::new(datos, id));
        cx.subscribe(&historial, |f, _, _: &Cerrar, cx| {
            f.historial = None;
            cx.notify();
        })
        .detach();
        cx.subscribe(&historial, |_, _, aviso: &super::historial::Aviso, cx| cx.emit(EventoFicha::Aviso(aviso.0.clone()))).detach();
        self.historial = Some(historial);
        cx.notify();
    }
}

impl Render for FichaPlanta {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let Some(planta) = self.datos.read(cx).espacio.planta(&self.id).cloned() else {
            cx.emit(EventoFicha::Cerrar);
            return div();
        };
        let foto = div().w(px(340.0)).h(px(390.0)).flex_none().rounded(px(22.0)).overflow_hidden().child(imagen::cubierta(&planta.imagen));
        let cuerpo = div()
            .id("cuerpo-ficha-planta")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(24.0))
            .child(div().flex().items_start().child(foto).child(div().w(px(24.0)).flex_none()).child(div().flex_1().min_w_0().child(detalles(&planta, &tema))));
        let contenido = div()
            .size_full()
            .flex()
            .flex_col()
            .child(cabecera(&planta, &tema, cx))
            .child(divisor(&tema))
            .child(cuerpo)
            .child(divisor(&tema))
            .child(pie(&tema, cx));
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(EventoFicha::Cerrar));
        });
        let hueco = Hueco::con_margen(ANCHO, ALTO, 28.0, (32.0, 24.0));
        div().child(dialogo::libre("ficha-planta", hueco, contenido, (cerrar, PRIORIDAD)).dibujar(window, cx)).children(self.historial.clone())
    }
}

/// Nombre, nombre científico, seguridad y la cruz.
fn cabecera(planta: &Planta, tema: &Tema, cx: &Context<FichaPlanta>) -> Div {
    let cientifico = (!planta.nombre_cientifico.is_empty()).then(|| Texto::new(planta.nombre_cientifico.clone(), tema.texto_suave).cursiva());
    let textos = div().flex_1().min_w_0().flex().flex_col().child(Texto::titular_pequeno(planta.nombre.clone(), tema.texto_fuerte)).children(cientifico);
    let cerrar = boton::de_icono("cerrar-ficha-planta", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|_, _, _, cx| cx.emit(EventoFicha::Cerrar)));
    div()
        .flex_none()
        .flex()
        .items_center()
        .pt(px(20.0))
        .pl(px(24.0))
        .pr(px(14.0))
        .pb(px(14.0))
        .child(textos)
        .child(insignia(planta.seguridad, false))
        .child(div().w(px(8.0)).flex_none())
        .child(cerrar)
}

/// «Archivar», «Eliminar», «Historial visual» y «Editar».
fn pie(tema: &Tema, cx: &Context<FichaPlanta>) -> Div {
    let accion = |id: &'static str, icono: char, texto: &'static str, evento: fn() -> EventoFicha| {
        boton::texto_con_icono(id, icono, texto, tema).on_click(cx.listener(move |_, _, _, cx| cx.emit(evento())))
    };
    let historial = boton::texto_con_icono("planta-historial", i::PHOTO_LIBRARY_OUTLINED, "Historial visual", tema)
        .on_click(cx.listener(|f, _, _, cx| f.abrir_historial(cx)));
    div()
        .flex_none()
        .flex()
        .items_center()
        .pt(px(12.0))
        .px(px(20.0))
        .pb(px(16.0))
        .child(accion("planta-archivar", i::ARCHIVE_OUTLINED, "Archivar", || EventoFicha::Archivar))
        .child(accion("planta-eliminar", i::DELETE_OUTLINE_ROUNDED, "Eliminar", || EventoFicha::Eliminar))
        .child(historial)
        .child(div().flex_1())
        .child(boton::relleno_con_icono("planta-editar", i::EDIT_OUTLINED, "Editar", tema).on_click(cx.listener(|_, _, _, cx| cx.emit(EventoFicha::Editar))))
}

/// Los cuidados que tienen texto, con su icono.
fn cuidados(p: &Planta) -> Vec<(&'static str, String, char)> {
    let c = &p.cuidados;
    [
        ("Nombre común", &p.nombre_comun, i::BADGE_OUTLINED),
        ("Cultivar", &p.cultivar, i::ECO_OUTLINED),
        ("Ubicación", &p.ubicacion, i::LOCATION_ON_OUTLINED),
        ("Luz", &c.luz, i::LIGHT_MODE_OUTLINED),
        ("Riego", &c.riego, i::WATER_DROP_OUTLINED),
        ("Humedad", &c.humedad, i::WATER_OUTLINED),
        ("Temperatura", &c.temperatura, i::THERMOSTAT_OUTLINED),
        ("Sustrato", &c.sustrato, i::LANDSCAPE_OUTLINED),
        ("Abonado", &c.abonado, i::SCIENCE_OUTLINED),
        ("Poda", &c.poda, i::CONTENT_CUT_ROUNDED),
        ("Propagación", &c.propagacion, i::CALL_SPLIT_ROUNDED),
        ("Trasplante", &c.trasplante, i::LOCAL_FLORIST_OUTLINED),
        ("Problemas frecuentes", &c.problemas, i::BUG_REPORT_OUTLINED),
    ]
    .into_iter()
    .filter(|(_, texto, _)| !texto.trim().is_empty())
    .map(|(etiqueta, texto, icono)| (etiqueta, texto.clone(), icono))
    .collect()
}

fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

fn detalles(p: &Planta, tema: &Tema) -> Div {
    let mut columna = div().flex().flex_col();
    if !p.descripcion.is_empty() {
        columna = columna.child(Texto::cuerpo(p.descripcion.clone(), tema.texto_fuerte)).child(hueco(20.0));
    }
    columna = columna.child(titulo("Cuidados", tema)).child(hueco(10.0));
    for (etiqueta, texto, icono) in cuidados(p) {
        columna = columna.child(fila_densa(icono, 20.0, etiqueta.to_owned(), texto, tema));
    }
    let seguridad = if p.notas_seguridad.is_empty() { "No hay información verificada todavía.".to_owned() } else { p.notas_seguridad.clone() };
    columna = columna
        .child(hueco(18.0))
        .child(titulo("Seguridad para gatos", tema))
        .child(hueco(8.0))
        .child(Texto::cuerpo(seguridad, tema.texto_fuerte))
        .child(hueco(20.0))
        .child(titulo("Rutinas y tareas", tema))
        .child(hueco(8.0))
        .children(p.rutinas.iter().map(|r| rutina(r, tema)));
    if !p.fuentes.is_empty() {
        columna = columna.child(hueco(18.0)).child(titulo("Fuentes", tema));
        for (n, fuente) in p.fuentes.iter().enumerate() {
            let url = fuente.url.clone();
            let fila = fila_densa(i::OPEN_IN_NEW_ROUNDED, 19.0, fuente.titulo.clone(), fuente.url.clone(), tema);
            columna = columna.child(div().id(("fuente-planta", n)).cursor_pointer().child(fila).on_click(move |_, _, cx| cx.open_url(&url)));
        }
    }
    if !p.notas.is_empty() {
        columna = columna.child(hueco(18.0)).child(titulo("Notas", tema)).child(hueco(8.0)).child(Texto::cuerpo(p.notas.clone(), tema.texto_fuerte));
    }
    columna
}

/// `ListTile` denso sin márgenes: el icono, y el título en negrita (13)
/// sobre el texto (12). Mide al menos 56 con 8 arriba y abajo.
fn fila_densa(icono: char, tam: f32, titulo: String, texto: String, tema: &Tema) -> Div {
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(titulo, tema.texto_fuerte).tam(13.0).peso(700))
        .child(Texto::new(texto, tema.m3_variante).tam(12.0));
    div()
        .min_h(px(56.0))
        .py(px(8.0))
        .flex()
        .items_center()
        .child(div().w(px(24.0)).flex_none().child(Icono::new(icono, tema.m3_variante).tam(tam)))
        .child(div().w(px(16.0)).flex_none())
        .child(textos)
}

/// Tarjeta de una rutina: tipo, título, frecuencia, primera fecha y si
/// está activa.
fn rutina(r: &RutinaPlanta, tema: &Tema) -> Div {
    let subtitulo = format!("{} · Próxima fecha: {}", texto_frecuencia(&r.recurrencia), fecha_corta(r.primera.componentes()));
    let (estado, color): (char, Rgba) = if r.activa { (i::CHECK_CIRCLE_ROUNDED, argb(0xFF52_744B)) } else { (i::PAUSE_CIRCLE, tema.texto_suave) };
    let fila = Fila::new(r.titulo.clone())
        .subtitulo(subtitulo)
        .inicio(Icono::new(icono_cuidado(r.tipo), tema.m3_variante).tam(24.0))
        .fin(Icono::new(estado, color).tam(24.0))
        .dibujar(tema);
    let tarjeta = div().relative().bg(tema.panel).rounded(px(18.0)).child(fila).child(borde_de_color(tema.borde_panel, 18.0));
    div().pb(px(8.0)).child(tarjeta)
}
