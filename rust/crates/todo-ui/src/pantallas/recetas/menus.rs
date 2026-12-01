//! Pestaña «Menús semanales» (`_WeeklyMenusCatalog`): una tarjeta por menú
//! con su portada, sus datos y los platos de la semana.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, SharedString, Stateful, Window};
use todo_aplicacion::recetas::{duracion, euros};
use todo_dominio::recetas::{MenuSemanal, Receta};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::{borde_de_color, divisor};
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::lista::vacio_con;
use super::{imagen, PantallaRecetas};

const ANCHO_MINIMO: f32 = 280.0;
const ALTO: f32 = 920.0;
const HUECO: f32 = 14.0;
const RADIO: f32 = 18.0;

pub(super) fn vista(p: &mut PantallaRecetas, tema: &Tema, window: &mut Window, cx: &mut Context<PantallaRecetas>) -> AnyElement {
    let espacio = &p.datos.read(cx).espacio;
    let menus: Vec<(MenuSemanal, Vec<Receta>)> =
        espacio.menus_activos().into_iter().map(|m| (m.clone(), espacio.recetas_del_menu(m).into_iter().take(7).cloned().collect())).collect();
    if menus.is_empty() {
        let texto = ("Todavía no hay menús semanales", "Aquí aparecerán las semanas completas, separadas de las recetas individuales.");
        return vacio_con(i::CALENDAR_VIEW_WEEK_OUTLINED, 58.0, texto, tema).into_any_element();
    }
    let ancho = f32::from(p.medida_menus.limites().size.width);
    if ancho < 1.0 {
        window.request_animation_frame();
    }
    let columnas = ((ancho / ANCHO_MINIMO).floor() as usize).clamp(1, 4);
    let ancho_tarjeta = ((ancho - (columnas - 1) as f32 * HUECO) / columnas as f32).max(0.0);
    let filas: Vec<Div> = menus
        .chunks(columnas)
        .map(|fila| div().flex().gap(px(HUECO)).children(fila.iter().map(|(m, recetas)| tarjeta(m, recetas, ancho_tarjeta, tema, cx))))
        .collect();
    let rejilla = div().id("rejilla-menus").size_full().overflow_y_scroll().track_scroll(&p.menus).flex().flex_col().gap(px(HUECO)).children(filas);
    div().relative().size_full().child(p.medida_menus.capa_viva()).child(rejilla).into_any_element()
}

fn tarjeta(m: &MenuSemanal, recetas: &[Receta], ancho: f32, tema: &Tema, cx: &Context<PantallaRecetas>) -> Stateful<Div> {
    let portada = portada(m, tema);
    let titulo = Texto::new(m.titulo.clone(), tema.texto_fuerte).tam(16.0).peso(800).max_lineas(2);
    let datos = div().flex_none().p(px(14.0)).flex().flex_col().child(titulo).child(div().h(px(9.0))).child(resumen(m, recetas.len(), tema));
    let platos = div()
        .flex_none()
        .pt(px(12.0))
        .px(px(14.0))
        .pb(px(8.0))
        .flex()
        .items_center()
        .child(Icono::new(i::RESTAURANT_MENU_ROUNDED, tema.acento).tam(18.0))
        .child(div().w(px(8.0)))
        .child(Texto::new("Platos de la semana", tema.texto_fuerte).peso(800));
    let velo = tema.velo_raton();
    let grupo: SharedString = format!("tarjeta-menu-{}", m.id).into();
    let id = m.id.clone();
    div()
        .id(SharedString::from(format!("menu-{}", m.id)))
        .group(grupo.clone())
        .relative()
        .flex_none()
        .w(px(ancho))
        .h(px(ALTO))
        .flex()
        .flex_col()
        .bg(tema.panel)
        .rounded(px(RADIO))
        .overflow_hidden()
        .cursor_pointer()
        .child(div().absolute().top_0().left_0().size_full().group_hover(grupo, move |s| s.bg(velo)))
        .child(portada)
        .child(datos)
        .child(divisor(tema).bg(tema.borde_pagina))
        .child(platos)
        .child(div().flex_1().min_h_0().px(px(12.0)).pb(px(12.0)).child(filas(m, recetas, tema, cx)))
        .child(borde_de_color(tema.borde_panel, RADIO))
        .on_click(cx.listener(move |p, _, _, cx| p.abrir_menu(id.clone(), cx)))
}

/// Imagen de 250 con la insignia «Menú semanal».
fn portada(m: &MenuSemanal, tema: &Tema) -> Div {
    let ruta = if m.miniatura.is_empty() { &m.imagen } else { &m.miniatura };
    div()
        .relative()
        .h(px(250.0))
        .flex_none()
        .overflow_hidden()
        .child(imagen::cubierta(ruta, tema))
        .child(div().absolute().top(px(10.0)).left(px(10.0)).child(imagen::insignia("Menú semanal")))
}

/// «n recetas», las personas y el precio en el acento.
fn resumen(m: &MenuSemanal, recetas: usize, tema: &Tema) -> Div {
    let tinta = tema.texto_fuerte;
    let precio = (m.centimos > 0).then(|| div().pl(px(12.0)).child(Texto::new(euros(m.centimos), tema.acento).peso(800)));
    div()
        .flex()
        .items_center()
        .child(Icono::new(i::RESTAURANT_ROUNDED, tema.m3_icono).tam(17.0))
        .child(div().w(px(5.0)))
        .child(Texto::new(format!("{} recetas", recetas_del(m, recetas)), tinta))
        .child(div().flex_1())
        .child(Icono::new(i::PERSON_OUTLINE_ROUNDED, tema.m3_icono).tam(17.0))
        .child(div().w(px(4.0)))
        .child(Texto::new(m.personas.to_string(), tinta))
        .children(precio)
}

/// `allRecipeIds.length`: todas las recetas del menú, no solo las siete.
fn recetas_del(m: &MenuSemanal, _mostradas: usize) -> usize {
    todo_dominio::recetas::sin_repetir(m.entradas().into_iter().map(|e| e.receta)).len()
}

/// Hasta siete platos que se reparten el alto, con 7 entre ellos.
fn filas(m: &MenuSemanal, recetas: &[Receta], tema: &Tema, cx: &Context<PantallaRecetas>) -> Div {
    if recetas.is_empty() {
        return div().size_full().flex().items_center().justify_center().child(Texto::cuerpo("No hay recetas enlazadas.", tema.texto_suave));
    }
    let filas = recetas.iter().map(|r| fila(m, r, tema, cx));
    div().size_full().flex().flex_col().gap(px(7.0)).children(filas)
}

/// `_WeeklyMenuRecipeRow`: miniatura, título, «categoría · tiempo» y la flecha.
fn fila(m: &MenuSemanal, r: &Receta, tema: &Tema, cx: &Context<PantallaRecetas>) -> Stateful<Div> {
    let textos = div()
        .flex_1()
        .min_w_0()
        .px(px(10.0))
        .py(px(7.0))
        .flex()
        .flex_col()
        .justify_center()
        .child(Texto::new(r.titulo.clone(), tema.texto_fuerte).tam(13.0).alto(1.15).peso(700).max_lineas(2))
        .child(div().h(px(4.0)))
        .child(Texto::new(format!("{} · {}", r.categoria, duracion(r)), tema.texto_suave).tam(11.0).una_linea());
    let foto = div().h_full().flex_none().overflow_hidden().child(imagen::miniatura(r.ruta_miniatura(), tema));
    let raton = con_alfa(tema.acento, 0.08);
    let id = r.id.clone();
    div()
        .id(SharedString::from(format!("menu-receta-{}-{}", m.id, r.id)))
        .relative()
        .flex_1()
        .min_h_0()
        .flex()
        .items_center()
        .rounded(px(12.0))
        .overflow_hidden()
        .bg(tema.panel_alt)
        .hover(move |s| s.bg(raton))
        .cursor_pointer()
        .child(div().h_full().child(cuadro(foto)))
        .child(textos)
        .child(div().pr(px(9.0)).child(Icono::new(i::ARROW_OUTWARD_ROUNDED, tema.acento).tam(16.0)))
        .child(borde_de_color(tema.borde_pagina, 12.0))
        .on_click(cx.listener(move |p, _, _, cx| {
            cx.stop_propagation();
            p.ficha = Some(id.clone());
            cx.notify();
        }))
}

/// `AspectRatio(1.15)`: tan ancho como 1,15 veces el alto de la fila.
fn cuadro(foto: Div) -> Div {
    div().h_full().aspect_ratio(1.15).child(foto.size_full())
}
