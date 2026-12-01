//! Pestaña Inventario: búsqueda, píldoras y la rejilla de artículos
//! (`_inventoryView` y `_HouseholdItemCard`).

use gpui_kit::{div, prelude::*, px, uniform_list, AnyElement, Context, Div, SharedString, Stateful, Window};
use todo_dominio::hogar::ObjetoHogar;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, marco, pastilla, Tema};

use super::{imagen, PantallaHogar};

const ANCHO_MINIMO: f32 = 260.0;
const PROPORCION: f32 = 0.78;
const HUECO: f32 = 14.0;
const RADIO: f32 = 18.0;

pub(super) fn vista(p: &mut PantallaHogar, tema: &Tema, window: &mut Window, cx: &mut Context<PantallaHogar>) -> AnyElement {
    let consulta = p.busqueda.read(cx).texto().to_owned();
    let espacio = &p.datos.read(cx).espacio;
    if !espacio.categorias_hogar().contains(&p.categoria) {
        p.categoria = todo_aplicacion::hogar::TODOS.to_owned();
    }
    let hay = espacio.objetos_hogar_activos().next().is_some();
    let vacio = espacio.inventario_hogar(&p.categoria, &consulta).is_empty();
    let cuerpo = if vacio { aviso_vacio(hay, tema).into_any_element() } else { rejilla(p, window, cx).into_any_element() };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(div().flex_none().child(marco::con_etiqueta(tema, &p.busqueda, Some(i::SEARCH_ROUNDED), window, cx)))
        .child(div().h(px(10.0)).flex_none())
        .child(pildoras(p, tema, cx))
        .child(div().h(px(12.0)).flex_none())
        .child(div().flex_1().min_h_0().child(cuerpo))
        .into_any_element()
}

/// «Todos» y una por categoría, con su número.
fn pildoras(p: &PantallaHogar, tema: &Tema, cx: &Context<PantallaHogar>) -> Stateful<Div> {
    let espacio = &p.datos.read(cx).espacio;
    let pildoras = espacio.categorias_hogar().into_iter().map(|categoria| {
        let texto = format!("{categoria} ({})", espacio.cuantos_en_hogar(&categoria));
        let elegida = categoria == p.categoria;
        pastilla::filtro(format!("hogar-cat-{categoria}"), texto, None, elegida, tema).on_click(cx.listener(move |p, _, _, cx| {
            p.categoria = categoria.clone();
            cx.notify();
        }))
    });
    div().id("filtros-hogar").h(px(40.0)).flex_none().flex().items_center().gap(px(7.0)).overflow_x_scroll().children(pildoras)
}

/// Columnas (al menos 2) y tamaño de tarjeta para el ancho medido.
fn medidas(ancho: f32) -> (usize, f32, f32) {
    let columnas = ((ancho / ANCHO_MINIMO).floor() as usize).max(2);
    let ancho_tarjeta = ((ancho - (columnas - 1) as f32 * HUECO) / columnas as f32).max(0.0);
    (columnas, ancho_tarjeta, ancho_tarjeta / PROPORCION)
}

/// Rejilla perezosa: solo se dibujan las filas que se ven.
fn rejilla(p: &PantallaHogar, window: &mut Window, cx: &mut Context<PantallaHogar>) -> Div {
    let ancho = f32::from(p.medida.limites().size.width);
    if ancho < 1.0 {
        window.request_animation_frame();
    }
    let (columnas, _, _) = medidas(ancho);
    let consulta = p.busqueda.read(cx).texto().to_owned();
    let filas = p.datos.read(cx).espacio.inventario_hogar(&p.categoria, &consulta).len().div_ceil(columnas);
    let lista = uniform_list(
        "rejilla-hogar",
        filas,
        cx.processor(move |p: &mut PantallaHogar, rango: std::ops::Range<usize>, _, cx| {
            let tema = Tema::actual(cx);
            let (columnas, ancho_t, alto_t) = medidas(f32::from(p.medida.limites().size.width));
            let consulta = p.busqueda.read(cx).texto().to_owned();
            let objetos: Vec<ObjetoHogar> = p.datos.read(cx).espacio.inventario_hogar(&p.categoria, &consulta).into_iter().cloned().collect();
            rango
                .map(|fila| {
                    let tarjetas = objetos.iter().skip(fila * columnas).take(columnas).enumerate().map(|(n, o)| {
                        let x = n as f32 * (ancho_t + HUECO);
                        div().absolute().top_0().left(px(x)).child(tarjeta(o, (ancho_t, alto_t), &tema, cx))
                    });
                    div().relative().h(px(alto_t + HUECO)).children(tarjetas)
                })
                .collect()
        }),
    )
    .track_scroll(&p.rejilla)
    .size_full();
    div().relative().size_full().child(p.medida.capa()).child(lista)
}

/// Imagen con la categoría encima; debajo el nombre, «marca · modelo», los
/// iconos de manual y factura y la ubicación.
fn tarjeta(o: &ObjetoHogar, (ancho, alto): (f32, f32), tema: &Tema, cx: &Context<PantallaHogar>) -> Stateful<Div> {
    let foto = foto(o, tema);
    let textos = textos(o, tema);
    let velo_raton = tema.velo_raton();
    let grupo: SharedString = format!("tarjeta-hogar-{}", o.id).into();
    let id = o.id.clone();
    div()
        .id(SharedString::from(format!("hogar-{}", o.id)))
        .group(grupo.clone())
        .relative()
        .flex_none()
        .w(px(ancho))
        .h(px(alto))
        .flex()
        .flex_col()
        .bg(tema.panel)
        .rounded(px(RADIO))
        .cursor_pointer()
        .child(foto)
        .child(textos)
        .child(div().absolute().top_0().left_0().size_full().rounded(px(RADIO)).group_hover(grupo, move |s| s.bg(velo_raton)))
        .child(borde_de_color(tema.borde_panel, RADIO))
        .on_click(cx.listener(move |p, _, _, cx| p.abrir_ficha(&id, cx)))
}

/// Imagen de la tarjeta con la categoría encima.
fn foto(o: &ObjetoHogar, tema: &Tema) -> Div {
    let categoria = div()
        .absolute()
        .top(px(10.0))
        .left(px(10.0))
        .px(px(9.0))
        .py(px(5.0))
        .rounded_full()
        .bg(con_alfa(argb(0xFF00_0000), 0.64))
        .child(Texto::new(o.categoria.clone(), argb(0xFFFF_FFFF)).tam(11.0).peso(700).alto_natural().una_linea());
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .bg(tema.panel_alt)
        .rounded_t(px(RADIO))
        .overflow_hidden()
        .child(imagen::contenida(o.ruta_miniatura(), tema))
        .child(categoria)
}

/// Nombre, «marca · modelo», iconos de manual y factura y ubicación.
fn textos(o: &ObjetoHogar, tema: &Tema) -> Div {
    let identidad = o.identidad();
    let identidad = if identidad.is_empty() { "Marca y modelo pendientes".to_owned() } else { identidad };
    let icono = |icono: char, activo: bool| Icono::new(icono, if activo { tema.acento } else { tema.texto_suave }).tam(18.0);
    let ubicacion =
        (!o.ubicacion.is_empty()).then(|| div().min_w_0().flex_shrink(1.0).child(Texto::new(o.ubicacion.clone(), tema.texto_fuerte).tam(11.0).una_linea()));
    let estado = div()
        .flex()
        .items_center()
        .child(icono(i::MENU_BOOK_ROUNDED, o.tiene_manual()))
        .child(div().w(px(7.0)))
        .child(icono(i::RECEIPT_LONG_ROUNDED, o.tiene_factura()))
        .child(div().flex_1())
        .children(ubicacion);
    div()
        .flex_none()
        .p(px(13.0))
        .flex()
        .flex_col()
        .child(Texto::new(o.nombre.clone(), tema.texto_fuerte).peso(800).una_linea())
        .child(div().h(px(4.0)))
        .child(Texto::new(identidad, tema.texto_suave).tam(12.0).una_linea())
        .child(div().h(px(9.0)))
        .child(estado)
}

/// `_HouseholdEmpty`.
pub(super) fn aviso_vacio(filtrado: bool, tema: &Tema) -> Div {
    let (icono, titulo, texto) = if filtrado {
        (i::SEARCH_OFF_ROUNDED, "No hay artículos con estos filtros", "Prueba otra categoría o cambia la búsqueda.")
    } else {
        (i::HOME_WORK_OUTLINED, "Tu inventario del hogar está vacío", "Añade una compra o pídele a Codex que prepare la imagen, la ficha y el manual.")
    };
    let columna = div()
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(icono, tema.texto_suave).tam(54.0))
        .child(div().h(px(12.0)))
        .child(Texto::titulo_medio(titulo, tema.texto_fuerte))
        .child(div().h(px(6.0)))
        .child(Texto::new(texto, tema.texto_suave).centrado());
    div().size_full().flex().items_center().justify_center().child(columna)
}
