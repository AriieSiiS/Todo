//! Diálogos de Maletas (`_showCreatePackingList`, `_showDuplicatePackingList`
//! y `_showAddPackingOutfit`).

use chrono::{Datelike, NaiveDate, NaiveDateTime};
use gpui_kit::{div, prelude::*, px, AnyElement, App, AppContext, Context, Entity, Window};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::casilla::casilla;
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::lista::Fila;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::Maletas;
use crate::pantallas::ropa::conjuntos::tarjeta;

/// Rejilla de «Añadir un conjunto»: igual que la pestaña Conjuntos.
const ANCHO: f32 = 980.0;
const ALTO: f32 = 600.0;
const ANCHO_MINIMO: f32 = 300.0;
const PROPORCION: f32 = 0.73;
const HUECO: f32 = 16.0;

pub(super) enum Abierto {
    Nueva(Entity<Campo>),
    Duplicar(Duplicado),
    AnadirConjunto,
}

pub(super) struct Duplicado {
    original: String,
    nombre: Entity<Campo>,
    inicio: NaiveDateTime,
    fin: NaiveDateTime,
    descartadas: usize,
    conservar: bool,
    selector: Option<Entity<SelectorFecha>>,
}

#[derive(Clone, Copy)]
enum Extremo {
    Inicio,
    Fin,
}

impl Maletas {
    pub(super) fn abrir_nueva(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let nombre = self.campo("", "Nombre del viaje", window, cx);
        self.abierto = Some(Abierto::Nueva(nombre));
        cx.notify();
    }

    pub(super) fn abrir_duplicar(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(original) = self.datos.read(cx).espacio.maleta(id).cloned() else { return };
        let inicio = self.datos.read(cx).espacio.ahora().date().and_time(Default::default());
        let fin = inicio + (original.fin.componentes() - original.inicio.componentes());
        let nombre = self.campo(&format!("{} · otro viaje", original.nombre), "Nombre del nuevo viaje", window, cx);
        let descartadas = original.descartadas.len();
        self.abierto = Some(Abierto::Duplicar(Duplicado { original: original.id, nombre, inicio, fin, descartadas, conservar: false, selector: None }));
        cx.notify();
    }

    pub(super) fn abrir_anadir_conjunto(&mut self, cx: &mut Context<Self>) {
        self.abierto = Some(Abierto::AnadirConjunto);
        cx.notify();
    }

    fn cerrar_dialogo(&mut self, cx: &mut Context<Self>) {
        self.abierto = None;
        cx.notify();
    }

    /// `TextField` con `autofocus`.
    fn campo(&self, texto: &str, etiqueta: &'static str, window: &mut Window, cx: &mut Context<Self>) -> Entity<Campo> {
        let tema = Tema::actual(cx);
        let campo = cx.new(|cx| Campo::new(texto, Estilo::campo(&tema), window, cx).etiqueta(etiqueta));
        cx.subscribe(&campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        campo.update(cx, |c, cx| c.enfocar(window, cx));
        campo
    }

    fn crear(&mut self, cx: &mut Context<Self>) {
        let Some(Abierto::Nueva(campo)) = &self.abierto else { return };
        let nombre = campo.read(cx).texto().to_owned();
        let mut nueva = None;
        self.cambiar(cx, |e| nueva = Some(e.crear_maleta(&nombre)));
        self.abierto = None;
        self.elegir(nueva, cx);
    }

    fn duplicar(&mut self, cx: &mut Context<Self>) {
        let Some(Abierto::Duplicar(d)) = &self.abierto else { return };
        let (id, nombre, inicio, fin, conservar) = (d.original.clone(), d.nombre.read(cx).texto().to_owned(), d.inicio, d.fin, d.conservar);
        let mut copia = None;
        self.cambiar(cx, |e| copia = e.duplicar_maleta(&id, &nombre, inicio, fin, conservar));
        self.abierto = None;
        match copia {
            Some(copia) => self.elegir(Some(copia), cx),
            None => cx.notify(),
        }
    }

    fn con_duplicado(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Duplicado)) {
        if let Some(Abierto::Duplicar(d)) = &mut self.abierto {
            cambio(d);
            cx.notify();
        }
    }

    /// `showDatePicker` entre 2020 y 2100; el fin no puede ser antes del inicio.
    fn abrir_fecha(&mut self, extremo: Extremo, cx: &mut Context<Self>) {
        let hoy = self.datos.read(cx).espacio.ahora().date();
        let Some(Abierto::Duplicar(d)) = &self.abierto else { return };
        let (inicial, primera) = match extremo {
            Extremo::Inicio => (d.inicio.date(), NaiveDate::from_ymd_opt(2020, 1, 1).unwrap_or(hoy)),
            Extremo::Fin => (d.fin.date(), d.inicio.date()),
        };
        let ultima = NaiveDate::from_ymd_opt(2100, 1, 1).unwrap_or(inicial);
        let selector = cx.new(|cx| SelectorFecha::new(inicial, primera, ultima, hoy, cx));
        cx.subscribe(&selector, move |m, _, evento: &EventoFecha, cx| {
            let elegida = if let EventoFecha::Elegida(dia) = evento { Some(*dia) } else { None };
            m.con_duplicado(cx, |d| {
                d.selector = None;
                if let Some(dia) = elegida {
                    d.poner(extremo, dia);
                }
            });
        })
        .detach();
        self.con_duplicado(cx, |d| d.selector = Some(selector));
    }

    fn anadir_conjunto(&mut self, conjunto: &str, cx: &mut Context<Self>) {
        let Some(maleta) = self.elegida.clone() else { return };
        let mut cuenta = 0;
        self.cambiar(cx, |e| cuenta = e.anadir_conjunto_a_maleta(&maleta, conjunto));
        self.abierto = None;
        let texto = if cuenta == 0 {
            "Las prendas del conjunto ya están en la maleta o están archivadas.".to_owned()
        } else {
            format!("Se añadieron {cuenta} prendas. Las que ya estaban se conservaron.")
        };
        self.avisar(texto, cx);
    }
}

impl Duplicado {
    /// Cambiar el inicio conserva la duración del viaje.
    fn poner(&mut self, extremo: Extremo, dia: NaiveDate) {
        match extremo {
            Extremo::Inicio => {
                let duracion = self.fin - self.inicio;
                self.inicio = dia.and_time(Default::default());
                self.fin = self.inicio + duracion;
            }
            Extremo::Fin => self.fin = dia.and_time(Default::default()),
        }
    }
}

pub(super) fn dibujar(m: &Maletas, tema: &Tema, window: &mut Window, cx: &mut Context<Maletas>) -> Option<AnyElement> {
    let yo = cx.weak_entity();
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |m, cx| m.cerrar_dialogo(cx));
    };
    let cancelar = |id: &'static str, texto: &'static str, cx: &mut Context<Maletas>| {
        boton::texto(id, texto, tema).on_click(cx.listener(|m, _, _, cx| m.cerrar_dialogo(cx)))
    };
    let tinta = if tema.oscuro { tema.m3_sobre_primario } else { argb(0xFFFF_FFFF) };
    let dialogo = match m.abierto.as_ref()? {
        Abierto::Nueva(nombre) => {
            let contenido = marco::con_etiqueta(tema, nombre, None, window, cx);
            let crear = boton::relleno_de_color("crear-maleta", "Crear", tema.acento, tinta).on_click(cx.listener(|m, _, _, cx| m.crear(cx)));
            Dialogo::new("Nueva maleta", contenido, cerrar).accion(cancelar("cancelar-maleta", "Cancelar", cx)).accion(crear).into_any_element()
        }
        Abierto::Duplicar(d) => {
            let contenido = duplicado(d, tema, window, cx);
            let duplicar = boton::relleno_de_color("duplicar-maleta", "Duplicar", tema.acento, tinta).on_click(cx.listener(|m, _, _, cx| m.duplicar(cx)));
            let dialogo =
                Dialogo::new("Duplicar maleta", contenido, cerrar).sin_ancho_maximo().accion(cancelar("cancelar-duplicar", "Cancelar", cx)).accion(duplicar);
            div().child(dialogo).children(d.selector.clone()).into_any_element()
        }
        Abierto::AnadirConjunto => {
            let contenido = conjuntos(m, tema, cx);
            Dialogo::new("Añadir un conjunto a la maleta", contenido, cerrar)
                .sin_ancho_maximo()
                .accion(cancelar("cerrar-anadir", "Cerrar", cx))
                .into_any_element()
        }
    };
    Some(dialogo)
}

/// Nombre, las fechas de inicio y fin y «Conservar prendas descartadas».
fn duplicado(d: &Duplicado, tema: &Tema, window: &mut Window, cx: &mut Context<Maletas>) -> impl IntoElement {
    let fecha = |extremo: Extremo, titulo: &'static str, dia: NaiveDateTime, cx: &mut Context<Maletas>| {
        let icono = Icono::new(i::CALENDAR_TODAY_OUTLINED, tema.m3_variante);
        let velo = tema.velo_raton();
        div()
            .id(titulo)
            .cursor_pointer()
            .hover(move |s| s.bg(velo))
            .child(Fila::new(titulo).subtitulo(format!("{}/{}/{}", dia.day(), dia.month(), dia.year())).fin(icono).dibujar(tema))
            .on_click(cx.listener(move |m, _, _, cx| m.abrir_fecha(extremo, cx)))
    };
    let conservar = div()
        .id("conservar-descartadas")
        .min_h(px(64.0))
        .py(px(8.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(Texto::new("Conservar prendas descartadas", tema.m3_sobre_menu).tam(16.0))
                .child(Texto::cuerpo(format!("{} prendas. Las marcas de preparada se reinician.", d.descartadas), tema.m3_variante)),
        )
        .child(div().w(px(16.0)).flex_none())
        .child(casilla("casilla-conservar", d.conservar, None, tema))
        .on_click(cx.listener(|m, _, _, cx| m.con_duplicado(cx, |d| d.conservar = !d.conservar)));
    div()
        .w(px(480.0))
        .flex()
        .flex_col()
        .child(marco::con_etiqueta(tema, &d.nombre, None, window, cx))
        .child(div().h(px(12.0)))
        .child(fecha(Extremo::Inicio, "Inicio", d.inicio, cx))
        .child(fecha(Extremo::Fin, "Fin", d.fin, cx))
        .child(conservar)
}

/// Las tarjetas de los conjuntos en columnas de 300 como mínimo.
fn conjuntos(m: &Maletas, tema: &Tema, cx: &mut Context<Maletas>) -> impl IntoElement {
    let espacio = &m.datos.read(cx).espacio;
    let marco_ = div().w(px(ANCHO)).h(px(ALTO));
    if espacio.estado.conjuntos.is_empty() {
        return marco_.flex().items_center().justify_center().child(Texto::cuerpo("Crea un conjunto en la pestaña Conjuntos.", tema.texto_fuerte));
    }
    let columnas = ((ANCHO / ANCHO_MINIMO).floor() as usize).max(2);
    let ancho = (ANCHO - (columnas - 1) as f32 * HUECO) / columnas as f32;
    let tarjetas: Vec<_> = espacio
        .estado
        .conjuntos
        .iter()
        .map(|c| {
            let id = c.id.clone();
            tarjeta(espacio, c, (ancho, ancho / PROPORCION), "Añadir conjunto", i::LUGGAGE_OUTLINED, tema)
                .on_click(cx.listener(move |m, _, _, cx| m.anadir_conjunto(&id, cx)))
        })
        .collect();
    let mut filas = div().flex().flex_col().gap(px(HUECO));
    let mut tarjetas = tarjetas.into_iter().peekable();
    while tarjetas.peek().is_some() {
        filas = filas.child(div().flex().gap(px(HUECO)).children(tarjetas.by_ref().take(columnas)));
    }
    marco_.child(div().id("conjuntos-maleta").size_full().overflow_y_scroll().child(filas))
}
