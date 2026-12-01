//! «Nuevo viaje» o «Editar viaje» (`_TripEditorDialog`). Uno nuevo va de
//! dentro de una semana a dentro de diez días y crea su maleta en Ropa si
//! no se desmarca.

use std::rc::Rc;

use chrono::{Duration, NaiveDate};
use gpui_kit::{div, prelude::*, px, App, AppContext, Context, Div, Entity, EventEmitter, Window};
use todo_aplicacion::formato;
use todo_aplicacion::viajes::DatosViaje;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::casilla::casilla;
use todo_ui_kit::dialogo::{Accion, Dialogo};
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use crate::datos::Datos;
use crate::editores::Cerrar;

pub struct EditorViaje {
    datos: Entity<Datos>,
    /// Viaje que se edita; `None` para uno nuevo.
    id: Option<String>,
    nombre: Entity<Campo>,
    destino: Entity<Campo>,
    notas: Entity<Campo>,
    ida: NaiveDate,
    vuelta: NaiveDate,
    con_maleta: bool,
    /// Selector abierto y si cambia la ida (o la vuelta).
    selector: Option<(Entity<SelectorFecha>, bool)>,
    prioridad: usize,
}

impl EventEmitter<Cerrar> for EditorViaje {}

impl EditorViaje {
    pub fn new(datos: Entity<Datos>, id: Option<String>, prioridad: usize, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let espacio = &datos.read(cx).espacio;
        let hoy = espacio.dia_logico();
        let guardado = id.as_deref().and_then(|id| espacio.viaje(id)).cloned();
        let tema = Tema::actual(cx);
        let estilo = Estilo::campo(&tema);
        let texto = |f: fn(&todo_dominio::viajes::Viaje) -> &String| guardado.as_ref().map(|v| f(v).clone()).unwrap_or_default();
        let (t_nombre, t_destino, t_notas) = (texto(|v| &v.nombre), texto(|v| &v.destino), texto(|v| &v.notas));
        let nombre = cx.new(|cx| Campo::new(t_nombre, estilo, window, cx).lineas(1, Some(1)).etiqueta("Nombre"));
        let destino = cx.new(|cx| Campo::new(t_destino, estilo, window, cx).lineas(1, Some(1)).etiqueta("Destino"));
        let notas = cx.new(|cx| Campo::new(t_notas, estilo, window, cx).lineas(2, Some(5)).etiqueta("Notas"));
        for campo in [&nombre, &destino, &notas] {
            cx.subscribe(campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        }
        nombre.update(cx, |c, cx| c.enfocar(window, cx));
        let (ida, vuelta) = guardado.as_ref().map_or((hoy + Duration::days(7), hoy + Duration::days(10)), |v| (v.ida(), v.vuelta()));
        Self { datos, id, nombre, destino, notas, ida, vuelta, con_maleta: true, selector: None, prioridad }
    }

    fn abrir_fecha(&mut self, ida: bool, cx: &mut Context<Self>) {
        let hoy = self.datos.read(cx).espacio.ahora().date();
        let (primera, ultima) = (NaiveDate::from_ymd_opt(2000, 1, 1).unwrap_or(hoy), NaiveDate::from_ymd_opt(2100, 1, 1).unwrap_or(hoy));
        let inicial = if ida { self.ida } else { self.vuelta };
        let selector = cx.new(|cx| SelectorFecha::new(inicial, primera, ultima, hoy, cx));
        cx.subscribe(&selector, move |e, _, evento: &EventoFecha, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                e.poner_fecha(ida, *dia);
            }
            e.selector = None;
            cx.notify();
        })
        .detach();
        self.selector = Some((selector, ida));
        cx.notify();
    }

    /// `_pick`: la vuelta nunca queda antes de la ida.
    fn poner_fecha(&mut self, ida: bool, dia: NaiveDate) {
        if ida {
            self.ida = dia;
            self.vuelta = self.vuelta.max(dia);
        } else {
            self.vuelta = dia.max(self.ida);
        }
    }

    fn guardar(&mut self, cx: &mut Context<Self>) {
        let leer = |c: &Entity<Campo>| c.read(cx).texto().to_owned();
        let datos = DatosViaje { nombre: leer(&self.nombre), destino: leer(&self.destino), ida: self.ida, vuelta: self.vuelta, notas: leer(&self.notas) };
        let (id, con_maleta) = (self.id.clone(), self.con_maleta);
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match id {
                Some(id) => e.editar_viaje(&id, datos),
                None => {
                    e.crear_viaje(datos, con_maleta);
                }
            })
        });
        cx.emit(Cerrar);
    }

    /// «Ida» y «Vuelta».
    fn fechas(&self, tema: &Tema, cx: &mut Context<Self>) -> Div {
        let ida = boton::contorno_icono_tinta("viaje-ida", i::FLIGHT_TAKEOFF_ROUNDED, format!("Ida {}", formato::fecha_numerica_cero(self.ida)), tema)
            .flex_1()
            .min_w_0()
            .on_click(cx.listener(|e, _, _, cx| e.abrir_fecha(true, cx)));
        let vuelta = boton::contorno_icono_tinta("viaje-vuelta", i::FLIGHT_LAND_ROUNDED, format!("Vuelta {}", formato::fecha_numerica_cero(self.vuelta)), tema)
            .flex_1()
            .min_w_0()
            .on_click(cx.listener(|e, _, _, cx| e.abrir_fecha(false, cx)));
        div().flex().child(ida).child(div().w(px(10.0)).flex_none()).child(vuelta)
    }

    /// `CheckboxListTile` «Crear la maleta en Ropa» (solo al crear).
    fn maleta(&self, tema: &Tema, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("viaje-con-maleta")
            .h(px(48.0))
            .flex()
            .items_center()
            .cursor_pointer()
            .on_click(cx.listener(|e, _, _, cx| {
                e.con_maleta = !e.con_maleta;
                cx.notify();
            }))
            .child(div().flex_1().child(Texto::new("Crear la maleta en Ropa", tema.texto_fuerte).tam(16.0)))
            .child(casilla("viaje-casilla-maleta", self.con_maleta, None, tema))
    }
}

impl Render for EditorViaje {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let nuevo = self.id.is_none();
        let contenido = div()
            .id("editor-viaje")
            // La etiqueta flotante del primer campo sube 9 sobre su borde:
            // sitio para ella sin mover nada, o la recortaría el desplazamiento.
            .mt(px(-9.0))
            .pt(px(9.0))
            .w(px(480.0))
            .max_h(px(f32::from(window.viewport_size().height) - 260.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(marco::con_etiqueta(&tema, &self.nombre, None, window, cx))
            .child(div().h(px(10.0)))
            .child(marco::con_etiqueta(&tema, &self.destino, None, window, cx))
            .child(div().h(px(12.0)))
            .child(self.fechas(&tema, cx))
            .child(div().h(px(10.0)))
            .child(marco::con_etiqueta(&tema, &self.notas, None, window, cx))
            .children(nuevo.then(|| self.maleta(&tema, cx)));
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        });
        let no = cerrar.clone();
        let cancelar = boton::texto("viaje-cancelar", "Cancelar", &tema).on_click(move |_, w, cx| no(w, cx));
        let guardar =
            boton::relleno_de_color("viaje-guardar", "Guardar", tema.acento, boton::tinta_relleno(&tema)).on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
        let titulo = if nuevo { "Nuevo viaje" } else { "Editar viaje" };
        let dialogo = Dialogo::new(titulo, contenido, move |w, cx| cerrar(w, cx)).accion(cancelar).accion(guardar).prioridad(self.prioridad);
        div().child(dialogo).children(self.selector.as_ref().map(|(s, _)| s.clone()))
    }
}
