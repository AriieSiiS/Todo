//! Pantalla Viajes (`trips_page.dart`): viajes activos o archivados, con
//! sus fechas, reservas, documentos y la maleta de Ropa.
//!
//! - `lista`: tarjetas de próximos y pasados, o el aviso de vacío.
//! - `editor`: «Nuevo viaje» o «Editar viaje».
//! - `detalle`: el viaje abierto, con «Eliminar» y «Archivar»; `secciones`
//!   dibuja su cuerpo (reservas, documentos y maleta).
//! - `reserva`: «Nueva reserva» o «Editar reserva».
//! - `enlace`: «Añadir enlace».
//!
//! Los PDF de Flutter se leen de `Documents\Todo\trips` sin tocarlos; los
//! nuevos se guardan en `Documents\Todo-rust\trips`.

mod detalle;
mod editor;
mod enlace;
mod lista;
mod reserva;
mod secciones;

use gpui_kit::{div, prelude::*, px, AppContext, Context, Div, Entity, Window};
use todo_dominio::enumerados::Seccion;
use todo_dominio::viajes::TipoReserva;
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::{boton, iconos as i, marco, pagina, pastilla, Tema};

use crate::datos::Datos;
use crate::editores::Cerrar;
use detalle::{DetalleViaje, EventoDetalle};
use editor::EditorViaje;

pub const SECCION: &str = "trips";

/// Dibujo: el detalle en 10, su menú en 12, los diálogos que abre en 14
/// (con sus menús en 16), las confirmaciones en 20 y los selectores en 30.
const PRIORIDAD: usize = 10;
const PRIORIDAD_ENCIMA: usize = 14;
const PRIORIDAD_CONFIRMAR: usize = 20;

pub struct PantallaViajes {
    datos: Entity<Datos>,
    archivados: bool,
    editor: Option<Entity<EditorViaje>>,
    detalle: Option<Entity<DetalleViaje>>,
    aviso: Option<(String, u32)>,
}

impl PantallaViajes {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        Self { datos, archivados: false, editor: None, detalle: None, aviso: None }
    }

    /// `showTripEditor` sin viaje: «Nuevo viaje».
    fn nuevo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorViaje::new(datos, None, PRIORIDAD, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor = None;
            cx.notify();
        })
        .detach();
        self.editor = Some(editor);
        cx.notify();
    }

    /// `showTripDetails`.
    fn abrir(&mut self, id: String, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let detalle = cx.new(|_| DetalleViaje::new(datos, id));
        cx.subscribe(&detalle, |p, _, evento: &EventoDetalle, cx| match evento {
            EventoDetalle::Cerrar => {
                p.detalle = None;
                cx.notify();
            }
            EventoDetalle::IrARopa => {
                p.detalle = None;
                p.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.poner_seccion(Seccion::Ropa)));
            }
            EventoDetalle::Aviso(texto) => p.avisar(texto.clone(), cx),
        })
        .detach();
        self.detalle = Some(detalle);
        cx.notify();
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

    /// Las pastillas «Activos» y «Archivados».
    fn filtros(&self, tema: &Tema, cx: &mut Context<Self>) -> Div {
        let pastilla = |id: &'static str, texto: &'static str, archivados: bool| {
            pastilla::filtro(id, texto, None, self.archivados == archivados, tema).on_click(cx.listener(move |p, _, _, cx| {
                p.archivados = archivados;
                cx.notify();
            }))
        };
        div().flex().flex_none().child(pastilla("viajes-activos", "Activos", false)).child(div().w(px(7.0))).child(pastilla(
            "viajes-archivados",
            "Archivados",
            true,
        ))
    }
}

impl Render for PantallaViajes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let nuevo = boton::accion_cabecera("viajes-nuevo", i::ADD_ROUNDED, "Nuevo viaje").on_click(cx.listener(|p, _, window, cx| p.nuevo(window, cx)));
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(pagina::cabecera("Viajes", nuevo, &tema))
            .child(div().h(px(12.0)).flex_none())
            .child(self.filtros(&tema, cx))
            .child(div().h(px(14.0)).flex_none())
            .child(lista::vista(self, &tema, cx))
            .children(self.detalle.clone())
            .children(self.editor.clone())
            .children(self.aviso.as_ref().map(|(t, _)| Aviso::new(t.clone())))
    }
}

/// Icono de cada tipo de reserva (`_tripReservationIcon`).
fn icono_reserva(tipo: TipoReserva) -> char {
    match tipo {
        TipoReserva::Flight => i::FLIGHT_ROUNDED,
        TipoReserva::Lodging => i::HOTEL_ROUNDED,
        TipoReserva::Transport => i::DIRECTIONS_BUS_ROUNDED,
        TipoReserva::Activity => i::LOCAL_ACTIVITY_ROUNDED,
        TipoReserva::Other => i::BOOKMARK_ROUNDED,
    }
}

/// Un desplegable con `labelText`: la etiqueta siempre va sobre el borde.
fn con_etiqueta(campo: impl IntoElement, etiqueta: &'static str, tema: &Tema) -> Div {
    div().relative().w_full().child(campo).child(marco::etiqueta_flotante(etiqueta, tema.m3_variante, tema.panel, 17.0))
}
