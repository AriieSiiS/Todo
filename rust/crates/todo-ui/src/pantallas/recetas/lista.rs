//! Búsqueda, píldoras y la rejilla de recetas (`_recipesCatalog` y
//! `_RecipeCard`).

use gpui_kit::{div, prelude::*, px, uniform_list, AnyElement, App, Context, Div, SharedString, Stateful, Window};
use todo_aplicacion::recetas::{duracion, FiltroRecetas};
use todo_dominio::recetas::Receta;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, pastilla, Tema};

use super::{imagen, PantallaRecetas, TODAS};

const ANCHO_MINIMO: f32 = 285.0;
const PROPORCION: f32 = 0.82;
const HUECO: f32 = 14.0;
const RADIO: f32 = 18.0;

pub(super) fn vista(p: &mut PantallaRecetas, tema: &Tema, window: &mut Window, cx: &mut Context<PantallaRecetas>) -> AnyElement {
    let espacio = &p.datos.read(cx).espacio;
    let categorias = espacio.categorias_recetas();
    if p.categoria != TODAS && !categorias.contains(&p.categoria) {
        p.categoria = TODAS.to_owned();
    }
    let hay = espacio.cuantas_recetas(None) > 0;
    let cuerpo = if recetas(p, cx).is_empty() { vacio(hay, tema).into_any_element() } else { rejilla(p, window, cx).into_any_element() };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(div().flex_none().child(marco::con_etiqueta(tema, &p.busqueda, Some(i::SEARCH_ROUNDED), window, cx)))
        .child(div().h(px(10.0)).flex_none())
        .child(pildoras(p, categorias, tema, cx))
        .child(div().h(px(12.0)).flex_none())
        .child(div().flex_1().min_h_0().child(cuerpo))
        .into_any_element()
}

/// Recetas que pasan los filtros: favoritas primero y luego por título.
fn recetas(p: &PantallaRecetas, cx: &App) -> Vec<Receta> {
    let consulta = p.busqueda.read(cx).texto().to_owned();
    let categoria = (p.categoria != TODAS && !p.favoritas).then_some(p.categoria.as_str());
    let filtro = FiltroRecetas { consulta: &consulta, categoria, favoritas: p.favoritas };
    p.datos.read(cx).espacio.catalogo_recetas(&filtro).into_iter().cloned().collect()
}

/// «Todo (n)», «Favoritos (n)» y una por categoría.
fn pildoras(p: &PantallaRecetas, categorias: Vec<String>, tema: &Tema, cx: &Context<PantallaRecetas>) -> Stateful<Div> {
    let espacio = &p.datos.read(cx).espacio;
    let todo = format!("Todo ({})", espacio.cuantas_recetas(None));
    let todo = pastilla::filtro("recetas-todo", todo, None, p.categoria == TODAS && !p.favoritas, tema).on_click(cx.listener(|p, _, _, cx| {
        p.categoria = TODAS.to_owned();
        p.favoritas = false;
        cx.notify();
    }));
    let favoritas = format!("Favoritos ({})", espacio.cuantas_favoritas());
    let favoritas = pastilla::filtro("recetas-favoritas", favoritas, Some(i::FAVORITE_ROUNDED), p.favoritas, tema).on_click(cx.listener(|p, _, _, cx| {
        p.categoria = TODAS.to_owned();
        p.favoritas = true;
        cx.notify();
    }));
    let resto = categorias.into_iter().map(|c| {
        let texto = format!("{c} ({})", espacio.cuantas_recetas(Some(&c)));
        let elegida = p.categoria == c && !p.favoritas;
        pastilla::filtro(SharedString::from(format!("recetas-categoria-{c}")), texto, None, elegida, tema).on_click(cx.listener(move |p, _, _, cx| {
            p.categoria = c.clone();
            p.favoritas = false;
            cx.notify();
        }))
    });
    div().id("filtros-recetas").h(px(40.0)).flex_none().flex().items_center().gap(px(7.0)).overflow_x_scroll().child(todo).child(favoritas).children(resto)
}

/// Columnas (al menos 2) y tamaño de tarjeta para el ancho medido.
fn medidas(ancho: f32) -> (usize, f32, f32) {
    let columnas = ((ancho / ANCHO_MINIMO).floor() as usize).max(2);
    let ancho_tarjeta = ((ancho - (columnas - 1) as f32 * HUECO) / columnas as f32).max(0.0);
    (columnas, ancho_tarjeta, ancho_tarjeta / PROPORCION)
}

/// Rejilla perezosa: solo se dibujan las filas que se ven.
fn rejilla(p: &PantallaRecetas, window: &mut Window, cx: &mut Context<PantallaRecetas>) -> Div {
    let ancho = f32::from(p.medida.limites().size.width);
    if ancho < 1.0 {
        window.request_animation_frame();
    }
    let (columnas, _, _) = medidas(ancho);
    let filas = recetas(p, cx).len().div_ceil(columnas);
    let lista = uniform_list(
        "rejilla-recetas",
        filas,
        cx.processor(move |p: &mut PantallaRecetas, rango: std::ops::Range<usize>, _, cx| {
            let tema = Tema::actual(cx);
            let (columnas, ancho_t, alto_t) = medidas(f32::from(p.medida.limites().size.width));
            let lista = recetas(p, cx);
            rango
                .map(|fila| {
                    let tarjetas = lista.iter().skip(fila * columnas).take(columnas).enumerate().map(|(n, receta)| {
                        let x = n as f32 * (ancho_t + HUECO);
                        div().absolute().top_0().left(px(x)).child(tarjeta(receta, (ancho_t, alto_t), &tema, cx))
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

/// La imagen con la categoría y el corazón; debajo el título (dos líneas
/// en 40) y el tiempo, las raciones y los ingredientes.
fn tarjeta(r: &Receta, (ancho, alto): (f32, f32), tema: &Tema, cx: &Context<PantallaRecetas>) -> Stateful<Div> {
    let foto = div()
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .child(imagen::cubierta(r.ruta_miniatura(), tema))
        .child(div().absolute().top(px(10.0)).left(px(10.0)).child(imagen::insignia(r.categoria.clone())))
        .child(div().absolute().top(px(7.0)).right(px(7.0)).child(corazon(r, cx)));
    let titulo = Texto::new(r.titulo.clone(), tema.texto_fuerte).peso(800).alto(1.25).max_lineas(2);
    let textos = div().flex_none().p(px(13.0)).flex().flex_col().child(div().h(px(40.0)).child(titulo)).child(div().h(px(8.0))).child(datos(r, tema));
    let velo = tema.velo_raton();
    let grupo: SharedString = format!("tarjeta-receta-{}", r.id).into();
    let id = r.id.clone();
    div()
        .id(SharedString::from(format!("receta-{}", r.id)))
        .group(grupo.clone())
        .relative()
        .flex_none()
        .w(px(ancho))
        .h(px(alto))
        .flex()
        .flex_col()
        .bg(tema.panel)
        .rounded(px(RADIO))
        .overflow_hidden()
        .cursor_pointer()
        .child(foto)
        .child(textos)
        .child(div().absolute().top_0().left_0().size_full().group_hover(grupo, move |s| s.bg(velo)))
        .child(borde_de_color(tema.borde_panel, RADIO))
        .on_click(cx.listener(move |p, _, _, cx| {
            p.ficha = Some(id.clone());
            cx.notify();
        }))
}

/// Botón de favorita sobre un círculo negro al 55 %.
/// El círculo va debajo, como el `Material` de Flutter, para que el velo
/// del ratón se sume a él en vez de sustituirlo.
fn corazon(r: &Receta, cx: &Context<PantallaRecetas>) -> Div {
    let (icono, color) = if r.favorita { (i::FAVORITE_ROUNDED, argb(0xFFFF_8A80)) } else { (i::FAVORITE_BORDER_ROUNDED, argb(0xFFFF_FFFF)) };
    let id = r.id.clone();
    let boton = boton::de_icono(SharedString::from(format!("favorita-{}", r.id)), icono, color).on_click(cx.listener(move |p, _, _, cx| {
        cx.stop_propagation();
        p.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.alternar_receta_favorita(&id)));
    }));
    div().rounded_full().bg(con_alfa(argb(0xFF00_0000), 0.55)).child(boton)
}

/// Reloj y tiempo, personas y raciones, y «n ing.» en gris.
fn datos(r: &Receta, tema: &Tema) -> Div {
    let tinta = tema.texto_fuerte;
    div()
        .flex()
        .items_center()
        .child(Icono::new(i::SCHEDULE_ROUNDED, tema.m3_icono).tam(16.0))
        .child(div().w(px(4.0)))
        .child(div().flex_1().min_w_0().child(Texto::new(duracion(r), tinta).una_linea()))
        .child(div().w(px(8.0)))
        .child(Icono::new(i::PEOPLE_ALT_OUTLINED, tema.m3_icono).tam(16.0))
        .child(div().w(px(4.0)))
        .child(Texto::new(r.raciones.to_string(), tinta))
        .child(div().w(px(8.0)))
        .child(Texto::new(format!("{} ing.", r.ingredientes.len()), tema.texto_suave))
}

/// `_RecipesEmpty`.
fn vacio(filtrado: bool, tema: &Tema) -> Div {
    let (icono, titulo, texto) = if filtrado {
        (i::SEARCH_OFF_ROUNDED, "No hay recetas con estos filtros", "Prueba otra categoría, cambia la búsqueda o muestra todas.")
    } else {
        (i::SOUP_KITCHEN_OUTLINED, "Tu recetario está vacío", "Crea una receta o impórtala desde una web o un archivo JSON.")
    };
    vacio_con(icono, 56.0, (titulo, texto), tema)
}

/// Icono, título y texto centrados (también el de los menús).
pub(super) fn vacio_con(icono: char, tam: f32, (titulo, texto): (&'static str, &'static str), tema: &Tema) -> Div {
    let columna = div()
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(icono, tema.texto_suave).tam(tam))
        .child(div().h(px(12.0)))
        .child(Texto::titulo_medio(titulo, tema.texto_fuerte))
        .child(div().h(px(6.0)))
        .child(Texto::cuerpo(texto, tema.texto_suave).centrado());
    div().size_full().flex().items_center().justify_center().child(columna)
}
