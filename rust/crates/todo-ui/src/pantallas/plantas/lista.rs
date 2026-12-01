//! Búsqueda, píldoras y la rejilla de plantas (`_PlantsPageState.build`
//! y `_PlantCard`).

use gpui_kit::{div, prelude::*, px, uniform_list, AnyElement, Context, Div, SharedString, Stateful, Window};
use todo_aplicacion::plantas::FiltroPlantas;
use todo_aplicacion::plantas_tareas::etiqueta_seguridad;
use todo_dominio::enumerados::SeguridadGatos;
use todo_dominio::plantas::Planta;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, marco, pastilla, Tema};

use super::{imagen, insignia, PantallaPlantas, TODAS};

const ANCHO_MINIMO: f32 = 270.0;
const PROPORCION: f32 = 0.75;
const HUECO: f32 = 14.0;
const RADIO: f32 = 24.0;
const SEGURIDADES: [SeguridadGatos; 4] = [SeguridadGatos::NoToxica, SeguridadGatos::Precaucion, SeguridadGatos::Toxica, SeguridadGatos::SinVerificar];

pub(super) fn vista(p: &mut PantallaPlantas, tema: &Tema, window: &mut Window, cx: &mut Context<PantallaPlantas>) -> AnyElement {
    let espacio = &p.datos.read(cx).espacio;
    let mut ubicaciones = espacio.ubicaciones_plantas();
    ubicaciones.insert(0, TODAS.to_owned());
    if !ubicaciones.contains(&p.ubicacion) {
        p.ubicacion = TODAS.to_owned();
    }
    let hay = espacio.hay_plantas_activas();
    let vacio = plantas(p, cx).is_empty();
    let cuerpo = if vacio { aviso_vacio(hay, tema).into_any_element() } else { rejilla(p, window, cx).into_any_element() };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(div().flex_none().child(marco::con_etiqueta(tema, &p.busqueda, Some(i::SEARCH_ROUNDED), window, cx)))
        .child(div().h(px(10.0)).flex_none())
        .child(pildoras(p, ubicaciones, tema, cx))
        .child(div().h(px(12.0)).flex_none())
        .child(div().flex_1().min_h_0().child(cuerpo))
        .into_any_element()
}

/// Plantas que pasan los filtros, por nombre.
fn plantas(p: &PantallaPlantas, cx: &gpui_kit::App) -> Vec<Planta> {
    let consulta = p.busqueda.read(cx).texto().to_owned();
    let ubicacion = (p.ubicacion != TODAS).then_some(p.ubicacion.as_str());
    let filtro = FiltroPlantas { consulta: &consulta, ubicacion, seguridad: p.seguridad };
    p.datos.read(cx).espacio.plantas_filtradas(&filtro).into_iter().cloned().collect()
}

/// Las ubicaciones (con «Todas») y después las cuatro clasificaciones,
/// que se encienden y apagan.
fn pildoras(p: &PantallaPlantas, ubicaciones: Vec<String>, tema: &Tema, cx: &Context<PantallaPlantas>) -> Stateful<Div> {
    let lugares = ubicaciones.into_iter().map(|u| {
        let elegida = u == p.ubicacion && p.seguridad.is_none();
        pastilla::filtro(format!("plantas-lugar-{u}"), u.clone(), None, elegida, tema).on_click(cx.listener(move |p, _, _, cx| {
            p.ubicacion = u.clone();
            p.seguridad = None;
            cx.notify();
        }))
    });
    let seguridades = SEGURIDADES.into_iter().map(|s| {
        pastilla::filtro(format!("plantas-seguridad-{s:?}"), etiqueta_seguridad(s), None, p.seguridad == Some(s), tema).on_click(cx.listener(
            move |p, _, _, cx| {
                p.seguridad = if p.seguridad == Some(s) { None } else { Some(s) };
                cx.notify();
            },
        ))
    });
    div().id("filtros-plantas").h(px(40.0)).flex_none().flex().items_center().gap(px(7.0)).overflow_x_scroll().children(lugares).children(seguridades)
}

/// Columnas (al menos 2) y tamaño de tarjeta para el ancho medido.
fn medidas(ancho: f32) -> (usize, f32, f32) {
    let columnas = ((ancho / ANCHO_MINIMO).floor() as usize).max(2);
    let ancho_tarjeta = ((ancho - (columnas - 1) as f32 * HUECO) / columnas as f32).max(0.0);
    (columnas, ancho_tarjeta, ancho_tarjeta / PROPORCION)
}

/// Rejilla perezosa: solo se dibujan las filas que se ven.
fn rejilla(p: &PantallaPlantas, window: &mut Window, cx: &mut Context<PantallaPlantas>) -> Div {
    let ancho = f32::from(p.medida.limites().size.width);
    if ancho < 1.0 {
        window.request_animation_frame();
    }
    let (columnas, _, _) = medidas(ancho);
    let filas = plantas(p, cx).len().div_ceil(columnas);
    let lista = uniform_list(
        "rejilla-plantas",
        filas,
        cx.processor(move |p: &mut PantallaPlantas, rango: std::ops::Range<usize>, _, cx| {
            let tema = Tema::actual(cx);
            let (columnas, ancho_t, alto_t) = medidas(f32::from(p.medida.limites().size.width));
            let lista = plantas(p, cx);
            rango
                .map(|fila| {
                    let tarjetas = lista.iter().skip(fila * columnas).take(columnas).enumerate().map(|(n, planta)| {
                        let proximo = p.datos.read(cx).espacio.proximo_cuidado(&planta.id);
                        let x = n as f32 * (ancho_t + HUECO);
                        div().absolute().top_0().left(px(x)).child(tarjeta(planta, proximo, (ancho_t, alto_t), &tema, cx))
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

/// Imagen arriba; debajo el nombre con su seguridad, el nombre científico
/// (o el común), la ubicación y el próximo cuidado.
fn tarjeta(planta: &Planta, proximo: Option<chrono::NaiveDate>, (ancho, alto): (f32, f32), tema: &Tema, cx: &Context<PantallaPlantas>) -> Stateful<Div> {
    let foto = div().relative().flex_1().min_h_0().rounded_t(px(RADIO)).overflow_hidden().child(imagen::cubierta(planta.ruta_miniatura()));
    let textos = textos(planta, proximo, tema);
    let velo_raton = tema.velo_raton();
    let grupo: SharedString = format!("tarjeta-planta-{}", planta.id).into();
    let id = planta.id.clone();
    div()
        .id(SharedString::from(format!("planta-{}", planta.id)))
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
        .on_click(cx.listener(move |p, _, window, cx| p.abrir(id.clone(), window, cx)))
}

/// Nombre con su seguridad, especie, ubicación y próximo cuidado.
fn textos(planta: &Planta, proximo: Option<chrono::NaiveDate>, tema: &Tema) -> Div {
    let nombre = div()
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(Texto::titulo_medio(planta.nombre.clone(), tema.texto_fuerte).una_linea()))
        .child(div().w(px(8.0)).flex_none())
        .child(insignia(planta.seguridad, true));
    let cientifico = !planta.nombre_cientifico.is_empty();
    let especie = if cientifico { planta.nombre_cientifico.clone() } else { planta.nombre_comun.clone() };
    let especie = Texto::new(especie, tema.texto_suave).una_linea();
    let especie = if cientifico { especie.cursiva() } else { especie };
    let ubicacion = (!planta.ubicacion.is_empty()).then(|| linea(i::LOCATION_ON_OUTLINED, planta.ubicacion.clone(), tema));
    let cuidado = match proximo {
        Some(dia) => format!("Próximo: {}", dia.format("%d/%m/%Y")),
        None => "Sin cuidados pendientes".to_owned(),
    };
    div()
        .flex_none()
        .pt(px(14.0))
        .px(px(16.0))
        .pb(px(16.0))
        .flex()
        .flex_col()
        .child(nombre)
        .child(div().h(px(3.0)))
        .child(especie)
        .child(div().h(px(10.0)))
        .children(ubicacion)
        .child(linea(i::EVENT_AVAILABLE_ROUNDED, cuidado, tema))
}

/// `_PlantMetaLine`: icono de 15 y texto de 12, con 5 encima.
fn linea(icono: char, texto: String, tema: &Tema) -> Div {
    div()
        .pt(px(5.0))
        .flex()
        .items_center()
        .child(Icono::new(icono, tema.texto_suave).tam(15.0))
        .child(div().w(px(6.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::new(texto, tema.texto_suave).tam(12.0).una_linea()))
}

/// `_PlantsEmpty`.
fn aviso_vacio(filtrado: bool, tema: &Tema) -> Div {
    let (icono, texto) = if filtrado {
        (i::SEARCH_OFF_ROUNDED, "No hay plantas que coincidan con los filtros.")
    } else {
        (i::ECO_OUTLINED, "Añade tu primera planta para organizar sus cuidados.")
    };
    let columna = div()
        .flex()
        .flex_col()
        .items_center()
        .child(Icono::new(icono, tema.texto_suave).tam(58.0))
        .child(div().h(px(12.0)))
        .child(Texto::cuerpo(texto, tema.texto_suave));
    div().size_full().flex().items_center().justify_center().child(columna)
}
