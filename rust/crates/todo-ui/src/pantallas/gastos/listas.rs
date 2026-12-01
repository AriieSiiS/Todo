//! «Pagos fijos» (`_FixedPaymentsView`), «Categorías»
//! (`_ExpenseCategoriesView`) y «Métodos de pago» (`_PaymentMethodsView`).

use chrono::{Datelike, NaiveDate};
use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div};
use todo_aplicacion::gastos::{coste_mensual, cuando_cobro, dinero, fecha_corta};
use todo_dominio::gastos::{FrecuenciaPago, PagoFijo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::interruptor::interruptor;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::dialogos::Nombre;
use super::mensual::icono_categoria;
use super::piezas::{chip_suave, circulo, fila, panel};
use super::{MenuGastos, PantallaGastos};

/// Botón «Nuevo …» de la cabecera del panel (`FilledButton.icon`).
fn nuevo(
    id: &'static str,
    texto: &'static str,
    tema: &Tema,
    cx: &Context<PantallaGastos>,
    abrir: fn(&mut PantallaGastos, &mut gpui_kit::Window, &mut Context<PantallaGastos>),
) -> AnyElement {
    boton::relleno_con_icono(id, i::ADD_ROUNDED, texto, tema).on_click(cx.listener(move |p, _, window, cx| abrir(p, window, cx))).into_any_element()
}

pub(super) fn fijos(p: &mut PantallaGastos, tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let e = p.espacio(cx);
    let hoy = e.dia_logico();
    let pagos: Vec<PagoFijo> = e.pagos_fijos_ordenados().into_iter().cloned().collect();
    let mensual = e.total_mensual_fijos();
    let activos = pagos.iter().filter(|p| p.activo).count();
    let cercanos: Vec<String> = e.cobros_cercanos(hoy).iter().map(|p| texto_cercano(p, hoy)).collect();
    let chips = div()
        .flex()
        .flex_wrap()
        .gap_x(px(10.0))
        .gap_y(px(8.0))
        .child(chip_suave(format!("Al mes: {}", dinero(mensual)), i::CALENDAR_VIEW_MONTH_ROUNDED, tema))
        .child(chip_suave(format!("Al año: {}", dinero(mensual * 12.0)), i::EVENT_REPEAT_ROUNDED, tema))
        .child(chip_suave(format!("{activos} activos"), i::CHECK_CIRCLE_OUTLINE_ROUNDED, tema));
    let vacio = pagos.is_empty().then(|| Texto::cuerpo("Todavía no hay pagos fijos.", tema.texto_suave));
    let filas: Vec<Div> = pagos.iter().map(|pago| fila_fijo(p, pago, hoy, tema, cx)).collect();
    let contenido = div()
        .flex()
        .flex_col()
        .child(chips)
        .children((!cercanos.is_empty()).then(|| aviso_cercanos(&cercanos)))
        .child(div().h(px(14.0)))
        .children(vacio)
        .children(filas);
    let accion = nuevo("nuevo-pago-fijo", "Nuevo pago fijo", tema, cx, |p, w, cx| p.abrir_pago(None, w, cx));
    panel("Suscripciones y pagos fijos", i::AUTORENEW_ROUNDED, Some(accion), contenido, tema)
}

/// `_fixedPaymentDueText`: «Luz (mañana, 40,00 €)».
fn texto_cercano(p: &PagoFijo, hoy: NaiveDate) -> String {
    let dias = (p.proximo.dia() - hoy).num_days();
    let cuando = if dias > 1 { format!("en {dias} días") } else { cuando_cobro(dias) };
    format!("{} ({cuando}, {})", p.nombre, dinero(p.importe))
}

fn aviso_cercanos(textos: &[String]) -> Div {
    let texto = format!("Próximos cobros: {}.", textos.join(", "));
    div().mt(px(12.0)).p(px(12.0)).rounded(px(14.0)).bg(argb(0xFFFF_F3DD)).border_1().border_color(argb(0xFFEB_CB93)).flex().items_center().children([
        Icono::new(i::NOTIFICATIONS_ACTIVE_ROUNDED, argb(0xFFB7_791F)).into_any_element(),
        div().w(px(10.0)).flex_none().into_any_element(),
        div().flex_1().min_w_0().child(Texto::cuerpo(texto, argb(0xFF23_201B))).into_any_element(),
    ])
}

/// Fila de un pago fijo: importe, fecha, «registrar cobro», menú e interruptor.
fn fila_fijo(p: &mut PantallaGastos, pago: &PagoFijo, hoy: NaiveDate, tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let e = p.espacio(cx);
    let categoria = e.categoria_gasto(&pago.categoria);
    let metodo = pago.metodo.as_deref().and_then(|m| e.metodo_pago(m)).map_or("Sin método", |m| m.nombre.as_str());
    let equivalente = if pago.frecuencia == FrecuenciaPago::Mensual { String::new() } else { format!(" - ≈ {}/mes", dinero(coste_mensual(pago))) };
    let subtitulo = format!("{} - {metodo} - {}{equivalente}", categoria.map_or("Sin categoría", |c| c.nombre.as_str()), pago.frecuencia.nombre());
    let color = icono_categoria(categoria, 24.0).1;
    let fechas = div().flex().flex_col().items_end().child(Texto::cuerpo(dinero(pago.importe), tema.texto_fuerte).peso(800).una_linea()).child(
        Texto::cuerpo(format!("{} · {}", fecha_corta(pago.proximo.dia()), cuando_cobro((pago.proximo.dia() - hoy).num_days())), tema.texto_fuerte).una_linea(),
    );
    let mut derecha = vec![fechas.into_any_element(), div().w(px(8.0)).flex_none().into_any_element()];
    if pago.activo {
        derecha.push(registrar(&pago.id, tema, cx));
    }
    let medida = p.medidas_fijos.entry(pago.id.clone()).or_default().clone();
    derecha.push(mas(&pago.id, &medida, tema, cx));
    derecha.push(div().w(px(8.0)).flex_none().into_any_element());
    derecha.push(conmutador(format!("fijo-{}", pago.id), pago.activo, tema, cx, Conmutar::Fijo(pago.id.clone())));
    fila(circulo(Icono::new(i::AUTORENEW_ROUNDED, color), color, 20.0), &pago.nombre, subtitulo, derecha, tema)
}

/// `IconButton.filledTonal` «Registrar el cobro y pasar a la siguiente fecha».
fn registrar(id: &str, tema: &Tema, cx: &Context<PantallaGastos>) -> AnyElement {
    let id = id.to_owned();
    let (fondo, tinta) = (tema.m3_tonal, tema.m3_sobre_tonal);
    div()
        .id(format!("pagado-{id}"))
        .size(px(40.0))
        .flex_none()
        .rounded_full()
        .bg(fondo)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(todo_ui_kit::tema::velo(fondo, tinta)))
        .child(Icono::new(i::CHECK_ROUNDED, tinta))
        .on_click(cx.listener(move |p, _, _, cx| {
            let mut nombre = None;
            p.cambiar(cx, |e| nombre = e.marcar_pago_pagado(&id));
            if let Some(nombre) = nombre {
                p.avisar(format!("Cobro de {nombre} registrado como gasto."), cx);
            }
        }))
        .into_any_element()
}

/// «Más opciones»: Editar y Eliminar.
fn mas(id: &str, medida: &Medida, tema: &Tema, cx: &Context<PantallaGastos>) -> AnyElement {
    let id = id.to_owned();
    let boton = boton::de_icono(format!("mas-{id}"), i::MORE_VERT, tema.m3_variante).on_click(cx.listener(move |p, _, _, cx| {
        p.menu = Some(MenuGastos::Fijo(id.clone()));
        cx.notify();
    }));
    div().relative().child(boton).child(medida.capa()).into_any_element()
}

/// Qué cambia un interruptor.
pub(super) enum Conmutar {
    Fijo(String),
    Categoria(String),
    Metodo(String),
}

fn conmutador(id: String, encendido: bool, tema: &Tema, cx: &Context<PantallaGastos>, que: Conmutar) -> AnyElement {
    interruptor(id, encendido, tema)
        .on_click(cx.listener(move |p, _, _, cx| match &que {
            Conmutar::Fijo(id) => p.cambiar(cx, |e| e.alternar_pago_fijo(id)),
            Conmutar::Categoria(id) => p.cambiar(cx, |e| e.alternar_categoria_gasto(id)),
            Conmutar::Metodo(id) => p.cambiar(cx, |e| e.alternar_metodo_pago(id)),
        }))
        .into_any_element()
}

/// Tarjetas de 260 con el gasto del mes en curso.
pub(super) fn categorias(p: &PantallaGastos, tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let e = p.espacio(cx);
    let hoy = e.ahora().date();
    let tarjetas = e.estado.categorias_gasto.iter().map(|c| {
        let gastado = e.total_categoria(&c.id, hoy.year(), Some(hoy.month()));
        let (icono, color) = icono_categoria(Some(c), 24.0);
        let fila = div()
            .flex()
            .items_center()
            .child(circulo(icono, color, 20.0))
            .child(div().w(px(10.0)).flex_none())
            .child(div().flex_1().min_w_0().child(Texto::cuerpo(c.nombre.clone(), tema.texto_fuerte).peso(800)))
            .child(conmutador(format!("categoria-{}", c.id), c.activa, tema, cx, Conmutar::Categoria(c.id.clone())));
        div()
            .w(px(260.0))
            .flex_none()
            .p(px(14.0))
            .bg(tema.panel)
            .rounded(px(18.0))
            .border_1()
            .border_color(argb(0xFFE3_D5C4))
            .flex()
            .flex_col()
            .child(fila)
            .child(div().h(px(12.0)))
            .child(Texto::cuerpo(format!("Gastado este mes: {}", dinero(gastado)), tema.texto_fuerte))
    });
    let accion = nuevo("nueva-categoria-gasto", "Nueva categoría", tema, cx, |p, w, cx| p.abrir_nombre(Nombre::Categoria, w, cx));
    panel("Categorías financieras", i::CATEGORY_ROUNDED, Some(accion), div().flex().flex_wrap().gap(px(12.0)).children(tarjetas), tema)
}

pub(super) fn metodos(p: &PantallaGastos, tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let e = p.espacio(cx);
    let filas = e.estado.metodos_pago.iter().map(|m| {
        let color = argb(m.color);
        let icono = Icono::guardado(m.icono, i::CREDIT_CARD_ROUNDED, color);
        let estado = if m.activo { "Activo" } else { "Inactivo" };
        let derecha =
            vec![div().w(px(8.0)).flex_none().into_any_element(), conmutador(format!("metodo-{}", m.id), m.activo, tema, cx, Conmutar::Metodo(m.id.clone()))];
        fila(circulo(icono, color, 20.0), &m.nombre, estado.into(), derecha, tema)
    });
    let accion = nuevo("nuevo-metodo-pago", "Nuevo método", tema, cx, |p, w, cx| p.abrir_nombre(Nombre::Metodo, w, cx));
    panel("Métodos de pago", i::CREDIT_CARD_ROUNDED, Some(accion), div().flex().flex_col().children(filas), tema)
}
