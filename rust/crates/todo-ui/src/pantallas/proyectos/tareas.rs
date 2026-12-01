//! Fila de tarea de proyecto (`_ReferenceProjectTaskRow`) y el diálogo
//! «Todas las próximas tareas».

use gpui_kit::{div, prelude::*, px, Context, Div, MouseButton, Rgba, SharedString};
use todo_aplicacion::proyectos::dia_amable;
use todo_aplicacion::Espacio;
use todo_dominio::enumerados::{EstadoTarea, PrioridadTarea};
use todo_dominio::tarea::Tarea;
use todo_ui_kit::casilla::casilla;
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, iconos as i, Tema};

use super::{accion, MenuAbierto, PantallaProyectos};
use crate::componentes::prioridad;

/// Prioridad del diálogo (encima de la pantalla) y de su menú «…».
pub(super) const PRIORIDAD_DIALOGO: usize = 10;

/// `_priorityColor`: el punto de los hitos (otros colores que la bandera).
pub(super) fn color_hito(p: PrioridadTarea) -> Rgba {
    argb(match p {
        PrioridadTarea::Urgente => 0xFFE5_4A44,
        PrioridadTarea::Alta => 0xFFF2_A633,
        PrioridadTarea::Media => 0xFF6E_94E7,
        PrioridadTarea::Baja => 0xFF70_835D,
    })
}

/// Casilla, título, categoría, día, bandera y «…». `lugar` distingue los
/// ids de la misma tarea en la vista y en el diálogo.
pub(super) fn fila(espacio: &Espacio, t: &Tarea, lugar: &str, tema: &Tema, cx: &Context<PantallaProyectos>) -> Div {
    let hoy = espacio.ahora().date();
    let categoria = t.categorias.first().and_then(|c| espacio.estado.categoria(c));
    let id = t.id.clone();
    let marca = casilla(format!("{lugar}-casilla-{}", t.id), t.estado == EstadoTarea::Completada, None, tema)
        .on_click(cx.listener(move |p, _, _, cx| p.cambiar(cx, |e| e.alternar_tarea(&id))));
    let etiqueta =
        div().w(px(132.0)).flex_none().flex().children(categoria.map(|c| chip::etiqueta(&c.nombre, con_alfa(argb(c.color), 0.14), argb(c.color), None)));
    let dia = t.programada.as_ref().map_or("Sin fecha".to_owned(), |f| dia_amable(f, hoy));
    let fecha = div()
        .w(px(110.0))
        .flex_none()
        .flex()
        .items_center()
        .child(Icono::new(i::CALENDAR_TODAY_OUTLINED, tema.m3_sobre_menu).tam(16.0))
        .child(div().w(px(8.0)))
        .child(div().flex_1().min_w_0().child(Texto::cuerpo(dia, tema.texto_fuerte).una_linea()));
    let mas = boton_mas(t, lugar, tema, cx);
    div()
        .pt(px(12.0))
        .px(px(18.0))
        .pb(px(12.0))
        .flex()
        .items_center()
        .child(marca)
        .child(div().flex_1().min_w_0().child(Texto::new(t.titulo.clone(), tema.texto_fuerte).tam(17.0)))
        .child(etiqueta)
        .child(fecha)
        .child(div().w(px(16.0)))
        .child(prioridad::bandera(t.prioridad))
        .child(mas)
}

/// Filas separadas por divisores de 1 px.
pub(super) fn filas(espacio: &Espacio, tareas: &[&Tarea], lugar: &str, tema: &Tema, cx: &Context<PantallaProyectos>) -> Vec<Div> {
    let mut lista = Vec::new();
    for (n, t) in tareas.iter().enumerate() {
        if n > 0 {
            lista.push(divisor(tema));
        }
        lista.push(fila(espacio, t, lugar, tema, cx));
    }
    lista
}

/// «Ver todas las tareas»: todos los hitos en una lista de 640 × 480.
pub(super) fn dialogo_todas(p: &PantallaProyectos, tema: &Tema, cx: &Context<PantallaProyectos>) -> Dialogo {
    let espacio = &p.datos.read(cx).espacio;
    let hitos = espacio.hitos();
    let filas: Vec<Div> = hitos.iter().map(|t| fila(espacio, t, "todas", tema, cx)).collect();
    let lista = div().id("todas-las-tareas").w(px(640.0)).h(px(480.0)).overflow_y_scroll().flex().flex_col().children(filas);
    let cerrar = boton::texto("cerrar-todas", "Cerrar", tema).on_click(cx.listener(|p, _, _, cx| p.ver_todas(false, cx)));
    Dialogo::new("Todas las próximas tareas", lista, accion(cx, |p, cx| p.ver_todas(false, cx))).sin_ancho_maximo().prioridad(PRIORIDAD_DIALOGO).accion(cerrar)
}

/// «…» con el menú de la tarea.
fn boton_mas(t: &Tarea, lugar: &str, tema: &Tema, cx: &Context<PantallaProyectos>) -> Div {
    let medida = Medida::default();
    let id = t.id.clone();
    div()
        .relative()
        .child(boton::de_icono(SharedString::from(format!("{lugar}-mas-{}", t.id)), i::MORE_HORIZ_ROUNDED, tema.m3_icono))
        .child(medida.capa())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |p, _, _, cx| {
                cx.stop_propagation();
                p.abrir_menu(MenuAbierto::Tarea(id.clone(), medida.ancla()), cx);
            }),
        )
}
