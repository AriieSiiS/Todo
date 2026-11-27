//! Lateral del editor de categorías (`_buildCategoryAside`).

use gpui_kit::{div, prelude::*, px, Context, Div};
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::EditorCategoria;
use crate::editores::piezas::{caja_suave, linea_resumen, tarjeta_lateral};

const TITULO_EJEMPLO: &str = "Autocuidado";
const DESCRIPCION_EJEMPLO: &str = "Rutinas y tareas para sentirme bien y cuidar de mí: ducha, crema facial, descanso y pequeños hábitos.";

pub(super) fn lateral(e: &EditorCategoria, tema: &Tema, cx: &Context<EditorCategoria>) -> Div {
    let resumen = div()
        .flex()
        .flex_col()
        .child(linea_resumen(i::EVENT_NOTE_OUTLINED, "Categoría permanente", tema))
        .child(linea_resumen(i::CALENDAR_MONTH_OUTLINED, "Se verá en tareas y calendario", tema))
        .child(linea_resumen(i::PALETTE_OUTLINED, format!("Color suave {}", nombre_de_color(e.color)), tema));
    div()
        .flex()
        .flex_col()
        .child(tarjeta_lateral("Resumen", Some("Así se guardará tu categoría."), resumen, tema))
        .child(div().h(px(18.0)))
        .child(tarjeta_lateral("Vista previa", Some("Ejemplo en tus tareas y proyectos."), vista_previa(e, tema, cx), tema))
}

fn vista_previa(e: &EditorCategoria, tema: &Tema, cx: &Context<EditorCategoria>) -> Div {
    let texto = |campo: &gpui_kit::Entity<todo_ui_kit::campo::Campo>, ejemplo: &str| {
        let t = campo.read(cx).texto().trim().to_owned();
        if t.is_empty() {
            ejemplo.to_owned()
        } else {
            t
        }
    };
    let color = argb(e.color);
    let cabecera = div()
        .flex()
        .items_center()
        .child(
            div()
                .size(px(42.0))
                .flex_none()
                .rounded_full()
                .bg(con_alfa(color, 0.16))
                .flex()
                .items_center()
                .justify_center()
                .child(e.icono.icono(argb(0xFF23_3122)).tam(22.0)),
        )
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::new(texto(&e.nombre, TITULO_EJEMPLO), tema.texto_fuerte).tam(20.0).peso(600)))
        .child(div().size(px(8.0)).flex_none().rounded_full().bg(color));
    caja_suave(tema)
        .w_full()
        .p(px(16.0))
        .flex()
        .flex_col()
        .child(cabecera)
        .child(div().h(px(12.0)))
        .child(Texto::cuerpo(texto(&e.descripcion, DESCRIPCION_EJEMPLO), tema.texto_suave).alto(1.45))
        .child(div().h(px(10.0)))
        .child(Texto::cuerpo(format!("{} tareas", e.tareas(cx)), tema.texto_fuerte))
}

/// `_categoryColorName`: el canal más alto da el nombre.
fn nombre_de_color(argb: u32) -> &'static str {
    let (r, g, b) = ((argb >> 16) & 0xFF, (argb >> 8) & 0xFF, argb & 0xFF);
    if g >= r && g >= b {
        "verde"
    } else if b >= r && b >= g {
        "azul"
    } else {
        "coral"
    }
}
