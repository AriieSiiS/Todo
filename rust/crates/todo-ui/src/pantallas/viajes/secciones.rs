//! Cuerpo del detalle de un viaje: datos, «Itinerario y reservas»,
//! «Documentos» y «Maleta».

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, SharedString, Stateful, Window};
use todo_aplicacion::viajes::{cuenta_atras, detalles_reserva, rango, reservas_ordenadas};
use todo_dominio::viajes::{DocumentoViaje, Reserva, Viaje};
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, globo, iconos as i, Tema};

use super::detalle::{DetalleViaje, EventoDetalle};
use super::{con_etiqueta, icono_reserva, PRIORIDAD};

pub fn cuerpo(d: &DetalleViaje, v: &Viaje, tema: &Tema, cx: &mut Context<DetalleViaje>) -> Vec<AnyElement> {
    let hoy = d.datos.read(cx).espacio.dia_logico();
    let mut chips = Vec::new();
    if !v.destino.is_empty() {
        chips.push(chip::suave(v.destino.clone(), Some(i::PLACE_ROUNDED), None, tema));
    }
    chips.push(chip::suave(rango(v), Some(i::DATE_RANGE_ROUNDED), None, tema));
    chips.push(chip::suave(format!("{} días", v.duracion()), Some(i::WB_SUNNY_OUTLINED), None, tema));
    chips.push(chip::suave(cuenta_atras(v, hoy), Some(i::SCHEDULE_ROUNDED), None, tema));
    let mut hijos = vec![div().flex().flex_wrap().gap(px(8.0)).children(chips).into_any_element()];
    if !v.notas.is_empty() {
        hijos.push(div().pt(px(12.0)).child(Texto::cuerpo(v.notas.clone(), tema.texto_fuerte)).into_any_element());
    }
    hijos.push(espacio());
    hijos.push(titulo(
        "Itinerario y reservas",
        vec![anadir(("viaje-anadir-reserva", "Añadir", i::ADD_ROUNDED), tema, cx, |d, w, cx| d.abrir_reserva(None, w, cx))],
        tema,
    ));
    if v.reservas.is_empty() {
        hijos.push(Texto::cuerpo("Sin reservas todavía.", tema.texto_suave).into_any_element());
    }
    hijos.extend(reservas_ordenadas(v).into_iter().map(|r| fila_reserva(r, tema, cx).into_any_element()));
    hijos.push(espacio());
    let enlace = anadir(("viaje-anadir-enlace", "Enlace", i::LINK_ROUNDED), tema, cx, |d, w, cx| d.abrir_enlace(w, cx));
    let pdf = anadir(("viaje-anadir-pdf", "PDF", i::ADD_ROUNDED), tema, cx, |d, _, cx| d.anadir_pdf(cx));
    hijos.push(titulo("Documentos", vec![enlace, pdf], tema));
    if v.documentos.is_empty() {
        hijos.push(Texto::cuerpo("Sin documentos.", tema.texto_suave).into_any_element());
    }
    hijos.extend(v.documentos.iter().map(|doc| fila_documento(doc, tema, cx).into_any_element()));
    hijos.push(espacio());
    hijos.push(titulo("Maleta", Vec::new(), tema));
    hijos.push(maleta(d, v, tema, cx).into_any_element());
    hijos.into_iter().map(|h| div().flex_none().child(h).into_any_element()).collect()
}

fn espacio() -> AnyElement {
    div().h(px(18.0)).into_any_element()
}

/// `_TripSectionTitle`: título y sus `TextButton.icon`.
fn titulo(texto: &'static str, botones: Vec<Stateful<Div>>, tema: &Tema) -> AnyElement {
    div()
        .pb(px(6.0))
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(Texto::titulo_medio(texto, tema.texto_fuerte)))
        .children(botones)
        .into_any_element()
}

fn anadir(
    (id, texto, icono): (&'static str, &'static str, char),
    tema: &Tema,
    cx: &mut Context<DetalleViaje>,
    accion: impl Fn(&mut DetalleViaje, &mut Window, &mut Context<DetalleViaje>) + 'static,
) -> Stateful<Div> {
    boton::texto_con_icono(id, icono, texto, tema).on_click(cx.listener(move |d, _, w, cx| accion(d, w, cx)))
}

/// `ListTile` denso sin relleno: icono, textos y el botón de quitar.
/// Mide 40, 56 o 68 de alto con una, dos o tres líneas.
fn fila(id: String, icono: char, titulo: &str, subtitulo: Option<String>, tema: &Tema) -> Stateful<Div> {
    let lineas = subtitulo.as_ref().map_or(1, |s| 1 + s.lines().count());
    let alto = [40.0, 56.0, 68.0][lineas.clamp(1, 3) - 1];
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(titulo.to_owned(), tema.m3_sobre_menu).tam(13.0).una_linea())
        .children(subtitulo.map(|s| Texto::new(s, tema.m3_variante).tam(12.0)));
    let velo = con_alfa(tema.texto_fuerte, 0.08);
    div()
        .id(SharedString::from(id))
        .min_h(px(alto))
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(move |s| s.bg(velo))
        .child(Icono::new(icono, tema.m3_variante))
        .child(div().w(px(16.0)).flex_none())
        .child(textos)
        .child(div().w(px(16.0)).flex_none())
}

fn quitar(id: String, ayuda: &'static str, tema: &Tema) -> Stateful<Div> {
    boton::de_icono(SharedString::from(id), i::CLOSE_ROUNDED, tema.m3_variante).tooltip(globo::de(ayuda))
}

/// `_TripReservationTile`: pulsar edita; la X la quita.
fn fila_reserva(r: &Reserva, tema: &Tema, cx: &mut Context<DetalleViaje>) -> impl IntoElement {
    let subtitulo = if r.nota.is_empty() { detalles_reserva(r) } else { format!("{}\n{}", detalles_reserva(r), r.nota) };
    let (editar, borrar) = (r.id.clone(), r.id.clone());
    let x = quitar(format!("quitar-reserva-{}", r.id), "Quitar reserva", tema).on_click(cx.listener(move |d, _, _, cx| {
        cx.stop_propagation();
        let (viaje, reserva) = (d.id.clone(), borrar.clone());
        d.cambiar(cx, |e| e.borrar_reserva(&viaje, &reserva));
    }));
    fila(format!("reserva-{}", r.id), icono_reserva(r.tipo), &r.titulo, Some(subtitulo), tema)
        .on_click(cx.listener(move |d, _, w, cx| d.abrir_reserva(Some(editar.clone()), w, cx)))
        .child(x)
}

/// Documento: pulsar lo abre; la X lo quita.
fn fila_documento(doc: &DocumentoViaje, tema: &Tema, cx: &mut Context<DetalleViaje>) -> impl IntoElement {
    let icono = if doc.archivo.is_empty() { i::LINK_ROUNDED } else { i::PICTURE_AS_PDF_ROUNDED };
    let (archivo, url, borrar) = (doc.archivo.clone(), doc.url.clone(), doc.id.clone());
    let x = quitar(format!("quitar-documento-{}", doc.id), "Quitar documento", tema).on_click(cx.listener(move |d, _, _, cx| {
        cx.stop_propagation();
        d.quitar_documento(borrar.clone(), cx);
    }));
    fila(format!("documento-{}", doc.id), icono, &doc.titulo, None, tema)
        .on_click(cx.listener(move |d, _, _, cx| d.abrir_documento(&archivo, &url, cx)))
        .child(x)
}

/// `_TripPackingPicker`: la maleta asociada y «Crear» o «Ir a Ropa».
fn maleta(d: &DetalleViaje, v: &Viaje, tema: &Tema, cx: &mut Context<DetalleViaje>) -> Div {
    let espacio = &d.datos.read(cx).espacio;
    let actual = v.maleta.as_deref().and_then(|id| espacio.estado.maletas.iter().find(|m| m.id == id)).map(|m| m.nombre.clone());
    let texto = actual.clone().unwrap_or_else(|| "Sin maleta".to_owned());
    let campo = desplegable::campo("viaje-maleta", &Opcion::texto(texto).fuerte(), None, &d.medida, tema).on_click(cx.listener(|d, _, _, cx| {
        d.menu_maleta = true;
        cx.notify();
    }));
    let boton = if actual.is_none() {
        boton::contorno_icono_tinta("viaje-crear-maleta", i::ADD_ROUNDED, "Crear", tema).on_click(cx.listener(|d, _, _, cx| {
            let id = d.id.clone();
            d.cambiar(cx, |e| e.crear_maleta_de_viaje(&id));
        }))
    } else {
        boton::contorno_icono_tinta("viaje-ir-a-ropa", i::CHECKROOM_ROUNDED, "Ir a Ropa", tema)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(EventoDetalle::IrARopa)))
    };
    div()
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(con_etiqueta(campo, "Maleta de Ropa asociada", tema)))
        .child(div().w(px(10.0)).flex_none())
        .child(boton)
}

/// Menú de la maleta: «Sin maleta» y las de Ropa.
pub fn menu_maleta(d: &DetalleViaje, cx: &mut Context<DetalleViaje>) -> Option<impl IntoElement> {
    if !d.menu_maleta {
        return None;
    }
    let espacio = &d.datos.read(cx).espacio;
    let viaje = espacio.viaje(&d.id)?;
    let ids: Vec<Option<String>> = std::iter::once(None).chain(espacio.estado.maletas.iter().map(|m| Some(m.id.clone()))).collect();
    let opciones =
        std::iter::once("Sin maleta".to_owned()).chain(espacio.estado.maletas.iter().map(|m| m.nombre.clone())).map(|t| Opcion::texto(t).fuerte()).collect();
    let elegida = ids.iter().position(|id| id.is_some() && *id == viaje.maleta).unwrap_or(0);
    let (yo, yo2) = (cx.weak_entity(), cx.weak_entity());
    let cerrar = Rc::new(move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |d, cx| {
            d.menu_maleta = false;
            cx.notify();
        });
    });
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
        let maleta = ids.get(n).cloned().flatten();
        let _ = yo2.update(cx, |d, cx| {
            let id = d.id.clone();
            d.cambiar(cx, |e| e.poner_maleta_viaje(&id, maleta));
        });
    });
    Some(desplegable::Menu::new(opciones, elegida, d.medida.limites(), al_elegir, cerrar).prioridad(PRIORIDAD + 2))
}
