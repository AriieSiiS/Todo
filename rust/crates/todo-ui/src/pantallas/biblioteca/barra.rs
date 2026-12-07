//! Fila de filtros de Biblioteca (`_LibraryToolbarRow`): los chips de tipo
//! siempre en una línea a la izquierda y los controles a la derecha, que se
//! encogen si falta sitio (la búsqueda primero).

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, SharedString, Stateful, WeakEntity, Window};
use todo_aplicacion::biblioteca::{textos, Orden};
use todo_dominio::enumerados::TipoBiblioteca;
use todo_ui_kit::borde::anillo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Ancla, Medida, Menu, Opcion};
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, globo, iconos as i, pastilla, Tema};

use super::{comun, MenuBiblioteca, Modo, PantallaBiblioteca};

/// Borde de los botones de filtro y de orden.
const BORDE_BOTON: u32 = 0xFFE8_DCCB;

/// Control con su ancho ideal, el mínimo y si cede antes que los demás.
#[derive(Clone, Copy, Debug)]
pub struct Medidas {
    pub ideal: f32,
    pub minimo: f32,
    pub elastico: bool,
}

/// `_repartirAnchos`: cada control conserva su ancho ideal y, si falta sitio,
/// ceden primero los elásticos y luego todos, hasta su mínimo.
pub fn repartir(controles: &[Medidas], disponible: f32) -> Vec<f32> {
    let mut falta: f32 = controles.iter().map(|c| c.ideal).sum::<f32>() - disponible;
    let mut anchos: Vec<f32> = controles.iter().map(|c| c.ideal).collect();
    for solo_elasticos in [true, false] {
        if falta <= 0.0 {
            break;
        }
        let candidatos: Vec<usize> = (0..controles.len()).filter(|&i| !solo_elasticos || controles[i].elastico).collect();
        let margen: f32 = candidatos.iter().map(|&i| anchos[i] - controles[i].minimo).sum();
        if margen <= 0.0 {
            continue;
        }
        let recorte = falta.min(margen);
        for &i in &candidatos {
            anchos[i] -= recorte * (anchos[i] - controles[i].minimo) / margen;
        }
        falta -= recorte;
    }
    anchos
}

pub fn barra(p: &PantallaBiblioteca, tema: &Tema, window: &Window, cx: &Context<PantallaBiblioteca>) -> Div {
    let f = p.filtros(cx);
    let (universos, sagas) = p.datos.read(cx).espacio.biblioteca_universos_y_sagas(&f);
    let mut controles: Vec<(AnyElement, Medidas)> = Vec::new();
    if !universos.is_empty() {
        let boton = boton_filtro("filtro-universo", f.universo.as_deref().unwrap_or("Universos"), tema);
        controles.push((con_menu(boton, MenuBiblioteca::Universo, cx), Medidas { ideal: 150.0, minimo: 60.0, elastico: false }));
    }
    if !sagas.is_empty() {
        // El panel de un tipo da menos sitio a las sagas que «Todas».
        let ideal = if f.tipo.is_some() { 110.0 } else { 150.0 };
        let boton = boton_filtro("filtro-saga", f.saga.as_deref().unwrap_or("Sagas"), tema);
        controles.push((con_menu(boton, MenuBiblioteca::Saga, cx), Medidas { ideal, minimo: 60.0, elastico: false }));
    }
    controles.push((busqueda(p, tema, window, cx), Medidas { ideal: 230.0, minimo: 64.0, elastico: true }));
    let orden = f.orden.efectivo(f.tipo);
    let etiqueta = f.tipo.map_or(orden.etiqueta(), |t| orden.etiqueta_para(t));
    controles
        .push((con_menu(boton_filtro("orden-biblioteca", etiqueta, tema), MenuBiblioteca::Orden, cx), Medidas { ideal: 130.0, minimo: 70.0, elastico: false }));
    let derecha = derecha(p, controles, f.tipo.is_none().then(|| conmutador(p.modos[p.cual()], tema, cx)));
    div().flex().flex_none().items_center().child(chips(f.tipo, tema, cx)).child(div().w(px(16.0)).flex_none()).child(derecha)
}

/// Controles alineados a la derecha con el ancho repartido.
fn derecha(p: &PantallaBiblioteca, controles: Vec<(AnyElement, Medidas)>, final_: Option<Div>) -> Div {
    let fijo = if final_.is_some() { 86.0 } else { 0.0 } + 10.0 * controles.len().saturating_sub(1) as f32;
    let medidas: Vec<Medidas> = controles.iter().map(|(_, m)| *m).collect();
    let anchos = repartir(&medidas, f32::from(p.medida_barra.limites().size.width) - fijo);
    let mut fila = div().size_full().flex().justify_end().items_center();
    for (n, ((control, _), ancho)) in controles.into_iter().zip(anchos).enumerate() {
        if n > 0 {
            fila = fila.child(div().w(px(10.0)).flex_none());
        }
        fila = fila.child(div().flex_none().max_w(px(ancho.max(0.0))).child(control));
    }
    if let Some(final_) = final_ {
        fila = fila.child(div().w(px(10.0)).flex_none()).child(final_);
    }
    div().relative().flex_1().min_w_0().child(p.medida_barra.capa_viva()).child(fila)
}

/// Todas, Juegos, Libros y Pelis y series (`_LibraryTypeFilters`).
pub(super) fn chips(elegido: Option<TipoBiblioteca>, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let mut fila = div().flex().flex_none().items_center();
    let opciones = std::iter::once(None).chain(TipoBiblioteca::TODOS.iter().copied().map(Some));
    for (n, tipo) in opciones.enumerate() {
        if n > 0 {
            fila = fila.child(div().w(px(10.0)));
        }
        let (texto, icono) = tipo.map_or(("Todas", i::INVENTORY_2_OUTLINED), |t| (textos::tipo_plural(t), comun::icono(t)));
        let id = SharedString::from(format!("tipo-{}", tipo.map_or("todas", TipoBiblioteca::texto)));
        fila = fila.child(pastilla::filtro(id, texto, Some(icono), tipo == elegido, tema).on_click(cx.listener(move |p, _, _, cx| p.poner_tipo(tipo, cx))));
    }
    fila
}

/// Botón de 38 con el texto en negrita y la flecha (`_LibraryFilterButton`).
fn boton_filtro(id: &'static str, texto: &str, tema: &Tema) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .h(px(38.0))
        .max_w(px(220.0))
        .px(px(14.0))
        .flex()
        .items_center()
        .bg(tema.panel)
        .rounded_full()
        .cursor_pointer()
        .child(borde_de_color(argb(BORDE_BOTON), 19.0))
        .child(div().min_w_0().overflow_hidden().child(Texto::new(texto.to_owned(), tema.texto_fuerte).tam(14.0).peso(700).una_linea()))
        .child(div().w(px(8.0)).flex_none())
        .child(Icono::new(i::EXPAND_MORE_ROUNDED, tema.texto_fuerte).tam(18.0))
}

fn con_menu(boton: Stateful<Div>, menu: MenuBiblioteca, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let medida = Medida::default();
    let capa = medida.capa();
    let abrir = cx.listener(move |p, _, _, cx| p.abrir_menu(menu.clone(), medida.ancla(), cx));
    div().relative().child(boton.on_click(abrir)).child(capa).into_any_element()
}

/// Búsqueda de 38 con la lupa y, si hay texto, la cruz para limpiar.
fn busqueda(p: &PantallaBiblioteca, tema: &Tema, window: &Window, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let campo = p.busquedas[p.indice_busqueda()].clone();
    let (vacio, enfocado) = {
        let c = campo.read(cx);
        (c.texto().trim().is_empty(), c.enfocado(window))
    };
    let (color, ancho) = if enfocado { (tema.acento, 1.4) } else { (tema.borde_panel, 1.0) };
    let hueco = |hijo: AnyElement| div().size(px(38.0)).flex_none().flex().items_center().justify_center().child(hijo);
    let limpiar = (!vacio).then(|| {
        let campo = campo.clone();
        let cruz = boton::de_icono_tam("limpiar-busqueda-biblioteca", i::CLOSE_ROUNDED, tema.m3_variante, 18.0).size(px(38.0));
        hueco(cruz.on_click(move |_, _, cx| campo.update(cx, |c, cx| c.poner_texto("", cx))).into_any_element())
    });
    div()
        .relative()
        .w(px(230.0))
        .h(px(38.0))
        .flex()
        .items_center()
        .bg(tema.panel)
        .rounded(px(18.0))
        .child(anillo(color, ancho, 18.0))
        .child(hueco(Icono::new(i::SEARCH_ROUNDED, tema.m3_variante).tam(20.0).into_any_element()))
        .child(div().flex_1().min_w_0().child(campo))
        .children(limpiar)
        .into_any_element()
}

/// Columnas o portadas (`_LibraryOverviewModeToggle`).
fn conmutador(modo: Modo, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let boton = |id: &'static str, icono: char, propio: Modo| {
        let color = if modo == propio { argb(0xFF3F_5B3B) } else { tema.texto_suave };
        div()
            .id(id)
            .w(px(35.0))
            .h(px(34.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .child(Icono::new(icono, color).tam(19.0))
            .tooltip(globo::de(if propio == Modo::Columnas { "Vista de columnas" } else { "Vista de portadas" }))
            .on_click(cx.listener(move |p, _, _, cx| {
                let cual = p.cual();
                p.modos[cual] = propio;
                cx.notify();
            }))
    };
    let izquierda = if modo == Modo::Columnas { 0.0 } else { 35.0 };
    let marca = div().absolute().top_0().left(px(izquierda)).w(px(35.0)).h(px(34.0)).rounded_full().bg(argb(0xFFE8_F0E3));
    let dentro =
        div().relative().w(px(70.0)).h(px(34.0)).flex().child(marca).child(boton("vista-columnas", i::VIEW_COLUMN_ROUNDED, Modo::Columnas)).child(boton(
            "vista-portadas",
            i::GRID_VIEW_ROUNDED,
            Modo::Portadas,
        ));
    div().relative().flex_none().h(px(38.0)).p(px(2.0)).bg(tema.panel).rounded_full().child(borde_de_color(argb(0xFFE3_D7C8), 19.0)).child(dentro)
}

type Cambio = Box<dyn Fn(&mut PantallaBiblioteca)>;

/// Acción de una opción: aplica el cambio y cierra el menú.
fn accion(yo: WeakEntity<PantallaBiblioteca>, cambio: Cambio) -> impl Fn(&mut Window, &mut App) + 'static {
    move |_, cx| {
        let _ = yo.update(cx, |p, cx| {
            cambio(p);
            p.menu = None;
            cx.notify();
        });
    }
}

/// «Universos» o «Sagas» (sin filtro) y luego cada nombre.
fn opciones_de_nombres(nombres: Vec<String>, universo: bool, yo: &WeakEntity<PantallaBiblioteca>) -> Vec<Opcion> {
    let poner = move |p: &mut PantallaBiblioteca, valor: Option<String>| {
        let f = p.filtro_nombres();
        if universo {
            f.universo = valor;
            f.saga = None;
        } else {
            f.saga = valor;
        }
    };
    let todos = Opcion::new(if universo { "Universos" } else { "Sagas" }, accion(yo.clone(), Box::new(move |p| poner(p, None))));
    let opcion = |n: String| Opcion::new(n.clone(), accion(yo.clone(), Box::new(move |p| poner(p, Some(n.clone())))));
    std::iter::once(todos).chain(nombres.into_iter().map(opcion)).collect()
}

/// Menús de universo, saga y orden: bajo el botón, 8 más abajo.
pub fn menu(p: &PantallaBiblioteca, cual: &MenuBiblioteca, ancla: Ancla, cx: &Context<PantallaBiblioteca>) -> Option<Menu> {
    let yo = cx.weak_entity();
    let opciones: Vec<Opcion> = match cual {
        MenuBiblioteca::Universo | MenuBiblioteca::Saga => {
            let universo = *cual == MenuBiblioteca::Universo;
            let (universos, sagas) = p.datos.read(cx).espacio.biblioteca_universos_y_sagas(&p.filtros(cx));
            opciones_de_nombres(if universo { universos } else { sagas }, universo, &yo)
        }
        MenuBiblioteca::Orden => {
            let tipo = p.filtros[p.cual()].tipo;
            let opcion = |o: Orden| {
                let poner = move |p: &mut PantallaBiblioteca| {
                    let cual = p.cual();
                    p.filtros[cual].orden = o;
                };
                Opcion::new(tipo.map_or(o.etiqueta(), |t| o.etiqueta_para(t)), accion(yo.clone(), Box::new(poner)))
            };
            match tipo {
                Some(t) => Orden::de_tipo(t).into_iter().map(opcion).collect(),
                None => Orden::de_todas().iter().copied().map(opcion).collect(),
            }
        }
    };
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| p.cerrar_menu(cx));
    };
    let alto = f32::from(match ancla {
        Ancla::Boton(b) => b.size.height,
        Ancla::Raton(_) => gpui_kit::px(0.0),
    });
    Some(Menu::new(opciones, ancla, cerrar).desplazado(alto + 8.0, None))
}
