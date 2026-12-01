//! Campos del editor de prendas (`_form`).

use std::rc::Rc;

use gpui_kit::{anchored, deferred, div, point, prelude::*, px, AnyElement, App, Context, Div, Entity, Window};
use todo_aplicacion::busqueda::normalizar;
use todo_aplicacion::ropa_taxonomia::MATERIALES;
use todo_dominio::ropa::EstadoLavado;
use todo_ui_kit::campo::Campo;
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::interruptor::interruptor;
use todo_ui_kit::sombra::elevacion_6;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, iconos as i, marco, Tema};

use super::eleccion::Grupo;
use super::{EditorPrenda, Lista, PRIORIDAD};

const PRIORIDAD_MENU: usize = PRIORIDAD + 2;

fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

pub(super) fn formulario(e: &EditorPrenda, tema: &Tema, window: &Window, cx: &Context<EditorPrenda>) -> impl IntoElement {
    let abrir = |lista: Lista| {
        cx.listener(move |e, _, _, cx| {
            e.menu = Some(lista);
            cx.notify();
        })
    };
    let categoria =
        desplegable::campo("categoria-prenda", &Opcion::texto(e.categoria.clone()), None, &e.medida_categoria, tema).on_click(abrir(Lista::Categoria));
    let lavado = desplegable::campo("lavado-prenda", &Opcion::texto(e.lavado.etiqueta()), None, &e.medida_lavado, tema).on_click(abrir(Lista::Lavado));
    let material = div().relative().child(marco::con_etiqueta(tema, &e.material, None, window, cx)).child(e.medida_material.capa());
    div()
        .id("formulario-prenda")
        .flex_1()
        .h_full()
        .overflow_y_scroll()
        .track_scroll(&e.desplazamiento)
        .p(px(24.0))
        .flex()
        .flex_col()
        .child(Texto::titulo_medio("Información básica", tema.texto_fuerte))
        .child(hueco(14.0))
        .child(con_error(marco::con_etiqueta(tema, &e.nombre, None, window, cx), e.error_nombre.then_some("Este campo es obligatorio"), tema))
        .child(hueco(12.0))
        .child(con_etiqueta(categoria, "Categoría", tema))
        .child(hueco(12.0))
        .child(material)
        .child(hueco(22.0))
        .child(Texto::titulo_medio("Clasificación", tema.texto_fuerte))
        .child(hueco(14.0))
        .child(clasificacion(e, tema, cx))
        .child(hueco(22.0))
        .child(Texto::titulo_medio("Estado y valor", tema.texto_fuerte))
        .child(hueco(14.0))
        .child(con_etiqueta(lavado, "Lavandería", tema))
        .child(hueco(12.0))
        .child(con_error(precio(&e.precio, tema, window, cx), e.error_precio.then_some("Escribe un importe válido"), tema))
        .child(hueco(12.0))
        .child(favorita(e.favorita, tema, cx))
}

/// Colores, temporadas, ocasiones y etiquetas.
fn clasificacion(e: &EditorPrenda, tema: &Tema, cx: &Context<EditorPrenda>) -> Div {
    div()
        .flex()
        .flex_col()
        .child(multiple(e, Grupo::Colores, &e.colores, tema, cx))
        .child(hueco(16.0))
        .child(multiple(e, Grupo::Temporadas, &e.temporadas, tema, cx))
        .child(hueco(16.0))
        .child(multiple(e, Grupo::Ocasiones, &e.ocasiones, tema, cx))
        .child(hueco(16.0))
        .child(etiquetas(e, tema, cx))
}

fn con_etiqueta(campo: impl IntoElement, etiqueta: &'static str, tema: &Tema) -> Div {
    div().relative().w_full().child(campo).child(marco::etiqueta_flotante(etiqueta, tema.m3_variante, tema.panel, 17.0))
}

/// Texto de error bajo el campo (`errorText`): 12 px a 16 del borde.
fn con_error(campo: impl IntoElement, error: Option<&'static str>, tema: &Tema) -> Div {
    let texto = error.map(|t| div().pt(px(4.0)).px(px(16.0)).child(Texto::new(t, tema.peligro).tam(12.0)));
    div().flex().flex_col().child(campo).children(texto)
}

/// Precio con el sufijo «€».
fn precio(campo: &Entity<Campo>, tema: &Tema, window: &Window, cx: &App) -> Div {
    let c = campo.read(cx);
    let enfocado = c.enfocado(window);
    let sufijo = Texto::new("€", tema.m3_variante).tam(16.0).into_any_element();
    let caja = marco::campo(tema, enfocado, None, campo.clone(), Some(div().pr(px(8.0)).child(sufijo).into_any_element()));
    let color = if enfocado { tema.m3_primario } else { tema.m3_variante };
    let etiqueta = (c.etiqueta_arriba(window) || !c.texto().is_empty()).then(|| marco::etiqueta_flotante("Precio", color, tema.panel, 17.0));
    div().relative().w_full().child(caja).children(etiqueta)
}

/// `InputDecorator` con etiqueta y contenido libre.
fn decorado(etiqueta: &'static str, contenido: impl IntoElement, tema: &Tema) -> Div {
    let caja = marco::caja(tema, false).child(div().px(px(20.0)).py(px(12.0)).child(contenido));
    div().relative().w_full().child(caja).child(marco::etiqueta_flotante(etiqueta, tema.m3_variante, tema.panel, 17.0))
}

/// `_multiChoiceField`: lo elegido en chips y «Elegir …».
fn multiple(_: &EditorPrenda, grupo: Grupo, elegidas: &[String], tema: &Tema, cx: &Context<EditorPrenda>) -> Div {
    let chips = elegidas.iter().map(|valor| {
        let quitar = valor.clone();
        chip::borrable(
            format!("{}-{valor}", grupo.etiqueta()),
            valor.clone(),
            tema,
            cx.listener(move |e, _, _, cx| {
                e.lista(grupo).retain(|v| *v != quitar);
                cx.notify();
            }),
        )
    });
    let elegir = boton::texto_con_icono(format!("elegir-{}", grupo.etiqueta()), i::TUNE_ROUNDED, format!("Elegir {}", grupo.etiqueta().to_lowercase()), tema)
        .on_click(cx.listener(move |e, _, _, cx| e.abrir_eleccion(grupo, cx)));
    let mut contenido = div().flex().flex_col().items_start();
    if !elegidas.is_empty() {
        contenido = contenido.child(div().flex().flex_wrap().gap(px(7.0)).children(chips)).child(hueco(6.0));
    }
    decorado(grupo.etiqueta(), contenido.child(elegir), tema)
}

/// `_tagsField`: chips, el campo sin borde y el botón «+».
fn etiquetas(e: &EditorPrenda, tema: &Tema, cx: &Context<EditorPrenda>) -> Div {
    let chips = e.etiquetas.iter().enumerate().map(|(n, valor)| {
        chip::borrable(
            format!("etiqueta-prenda-{n}"),
            valor.clone(),
            tema,
            cx.listener(move |e, _, _, cx| {
                if n < e.etiquetas.len() {
                    e.etiquetas.remove(n);
                }
                cx.notify();
            }),
        )
    });
    let anadir = boton::de_icono("anadir-etiqueta", i::ADD_ROUNDED, tema.m3_variante).on_click(cx.listener(|e, _, _, cx| e.anadir_etiqueta(cx)));
    let fila = div().flex().items_center().child(div().flex_1().min_w_0().child(e.etiqueta.clone())).child(anadir);
    let mut contenido = div().flex().flex_col();
    if !e.etiquetas.is_empty() {
        contenido = contenido.child(div().flex().flex_wrap().gap(px(7.0)).children(chips)).child(hueco(8.0));
    }
    decorado("Etiquetas", contenido.child(fila), tema)
}

/// `SwitchListTile` «Prenda favorita».
fn favorita(encendida: bool, tema: &Tema, cx: &Context<EditorPrenda>) -> impl IntoElement {
    let textos = div()
        .flex_1()
        .flex()
        .flex_col()
        .child(Texto::new("Prenda favorita", tema.m3_sobre_menu).tam(16.0))
        .child(Texto::new("Aparecerá primero y podrá mostrarse con el filtro de favoritas.", tema.m3_variante).tam(14.0));
    div()
        .id("prenda-favorita")
        .flex()
        .items_center()
        .px(px(4.0))
        .py(px(8.0))
        .cursor_pointer()
        .child(Icono::new(i::FAVORITE_OUTLINE_ROUNDED, tema.m3_variante))
        .child(div().w(px(16.0)))
        .child(textos)
        .child(div().w(px(16.0)))
        .child(interruptor("interruptor-favorita", encendida, tema))
        .on_click(cx.listener(|e, _, _, cx| {
            e.favorita = !e.favorita;
            cx.notify();
        }))
}

/// Listas abiertas: el desplegable de categoría o de lavandería y las
/// sugerencias de material (`Autocomplete`).
pub(super) fn menus(e: &EditorPrenda, tema: &Tema, window: &Window, cx: &Context<EditorPrenda>) -> Option<AnyElement> {
    match e.menu {
        Some(lista) => Some(desplegable_abierto(e, lista, cx).into_any_element()),
        None => sugerencias(e, tema, window, cx),
    }
}

fn desplegable_abierto(e: &EditorPrenda, lista: Lista, cx: &Context<EditorPrenda>) -> desplegable::Menu {
    let yo = cx.weak_entity();
    let cerrar = {
        let yo = yo.clone();
        Rc::new(move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| {
                e.menu = None;
                cx.notify();
            });
        })
    };
    let (opciones, elegida, medida) = match lista {
        Lista::Categoria => {
            let opciones = e.categorias.iter().map(|c| Opcion::texto(c.clone())).collect();
            (opciones, e.categorias.iter().position(|c| *c == e.categoria).unwrap_or(0), &e.medida_categoria)
        }
        Lista::Lavado => {
            let opciones = EstadoLavado::TODOS.iter().map(|l| Opcion::texto(l.etiqueta())).collect();
            (opciones, EstadoLavado::TODOS.iter().position(|l| *l == e.lavado).unwrap_or(0), &e.medida_lavado)
        }
    };
    let categorias = e.categorias.clone();
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |e, cx| {
            match lista {
                Lista::Categoria => e.categoria = categorias.get(n).cloned().unwrap_or_else(|| e.categoria.clone()),
                Lista::Lavado => e.lavado = EstadoLavado::TODOS.get(n).copied().unwrap_or(e.lavado),
            }
            e.menu = None;
            cx.notify();
        });
    });
    desplegable::Menu::new(opciones, elegida, medida.limites(), al_elegir, cerrar).prioridad(PRIORIDAD_MENU)
}

/// Sugerencias de material bajo el campo mientras tiene el foco.
fn sugerencias(e: &EditorPrenda, tema: &Tema, window: &Window, cx: &Context<EditorPrenda>) -> Option<AnyElement> {
    let campo = e.material.read(cx);
    if e.material_elegido || !campo.enfocado(window) {
        return None;
    }
    let consulta = normalizar(campo.texto().trim());
    let opciones: Vec<&'static str> = MATERIALES.iter().copied().filter(|m| consulta.is_empty() || normalizar(m).contains(&consulta)).collect();
    if opciones.is_empty() {
        return None;
    }
    let limites = e.medida_material.limites();
    let filas = opciones.into_iter().map(|opcion| {
        let velo = tema.velo_raton();
        div().id(format!("material-{opcion}")).p(px(16.0)).cursor_pointer().hover(move |s| s.bg(velo)).child(Texto::cuerpo(opcion, tema.texto_fuerte)).on_click(
            cx.listener(move |e, _, _, cx| {
                e.material.update(cx, |c, cx| c.poner_texto(opcion, cx));
                e.material_elegido = true;
                cx.notify();
            }),
        )
    });
    let lista = div()
        .id("sugerencias-material")
        .w(limites.size.width)
        .max_h(px(200.0))
        .overflow_y_scroll()
        .bg(tema.panel)
        .shadow(elevacion_6())
        .occlude()
        .children(filas);
    let sitio = point(limites.origin.x, limites.origin.y + limites.size.height);
    Some(deferred(anchored().position(sitio).child(lista)).with_priority(PRIORIDAD_MENU).into_any_element())
}
