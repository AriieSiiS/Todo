//! «Elegir icono» (`_showIconPicker`): 36 iconos en 6 columnas de un
//! cuadro de 520 de ancho. Las casillas son opacas, así que no se iluminan
//! al pasar el ratón (en Flutter la tinta queda debajo).

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, App, Window};
use todo_ui_kit::boton;
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::icono::Simbolo;
use todo_ui_kit::tema::argb;
use todo_ui_kit::{iconos as i, iconos_mdi as mdi, Tema};

const ICONOS: [Simbolo; 36] = [
    Simbolo::material(i::CELEBRATION_ROUNDED),
    Simbolo::material(i::CHAIR_ROUNDED),
    Simbolo::material(i::EMOJI_EMOTIONS_OUTLINED),
    Simbolo::material(i::SPORTS_GYMNASTICS_ROUNDED),
    Simbolo::material(i::MENU_BOOK_ROUNDED),
    Simbolo::material(i::SHOPPING_BAG_OUTLINED),
    Simbolo::material(i::CLEANING_SERVICES_OUTLINED),
    Simbolo::material(i::LOCAL_FLORIST_OUTLINED),
    Simbolo::material(i::FAVORITE_OUTLINE_ROUNDED),
    Simbolo::material(i::PALETTE_OUTLINED),
    Simbolo::material(i::EVENT_OUTLINED),
    Simbolo::material(i::RESTAURANT_OUTLINED),
    Simbolo::material(i::BED_OUTLINED),
    Simbolo::material(i::FLIGHT_TAKEOFF_OUTLINED),
    Simbolo::material(i::COMPUTER_OUTLINED),
    Simbolo::material(i::EDIT_NOTE_OUTLINED),
    Simbolo::material(i::PETS_OUTLINED),
    Simbolo::material(i::MUSIC_NOTE_OUTLINED),
    Simbolo::material(i::CAMERA_ALT_OUTLINED),
    Simbolo::material(i::WORK_OUTLINE_ROUNDED),
    Simbolo::material(i::LIGHTBULB_OUTLINE_ROUNDED),
    Simbolo::material(i::HOME_REPAIR_SERVICE_OUTLINED),
    Simbolo::material(i::SPA_OUTLINED),
    Simbolo::material(i::SCHOOL_OUTLINED),
    Simbolo::mdi(mdi::PARTY_POPPER),
    Simbolo::mdi(mdi::SOFA_OUTLINE),
    Simbolo::mdi(mdi::BROOM),
    Simbolo::mdi(mdi::DUMBBELL),
    Simbolo::mdi(mdi::BOOK_OPEN_PAGE_VARIANT_OUTLINE),
    Simbolo::mdi(mdi::GIFT_OUTLINE),
    Simbolo::mdi(mdi::SILVERWARE_FORK_KNIFE),
    Simbolo::mdi(mdi::LEAF),
    Simbolo::mdi(mdi::PAW_OUTLINE),
    Simbolo::mdi(mdi::BRIEFCASE_OUTLINE),
    Simbolo::mdi(mdi::NOTEBOOK_OUTLINE),
    Simbolo::mdi(mdi::COFFEE_OUTLINE),
];

const COLUMNAS: usize = 6;
const ANCHO: f32 = 520.0;
const HUECO: f32 = 10.0;

/// Diálogo encima de otro (prioridad 30). `elegir` recibe `None` al cancelar.
pub fn dialogo(tema: &Tema, elegir: impl Fn(Option<Simbolo>, &mut Window, &mut App) + 'static) -> Dialogo {
    let elegir = Rc::new(elegir);
    let lado = (ANCHO - HUECO * (COLUMNAS - 1) as f32) / COLUMNAS as f32;
    let filas = ICONOS.chunks(COLUMNAS).enumerate().map(|(f, fila)| {
        // Casillas flexibles: con 78,33 fijas GPUI redondea y la fila mide 518.
        div().w(px(ANCHO)).flex().gap(px(HUECO)).children(fila.iter().enumerate().map(|(c, simbolo)| {
            let (simbolo, elegir) = (*simbolo, elegir.clone());
            div()
                .id(("icono", f * COLUMNAS + c))
                .flex_1()
                .h(px(lado))
                .flex()
                .items_center()
                .justify_center()
                .bg(tema.m3_contenedor_maximo)
                .border_1()
                .border_color(argb(0xFFE2_D5C4))
                .rounded(px(14.0))
                .cursor_pointer()
                .on_click(move |_, w, cx| elegir(Some(simbolo), w, cx))
                .child(simbolo.icono(tema.m3_sobre_menu))
        }))
    });
    let cuadricula = div().w(px(ANCHO)).flex().flex_col().gap(px(HUECO)).children(filas);
    let (cancelar, cerrar) = (elegir.clone(), elegir);
    Dialogo::new("Elegir icono", cuadricula, move |w, cx| cerrar(None, w, cx))
        .sin_ancho_maximo()
        .prioridad(30)
        .accion(boton::texto("cancelar-icono", "Cancelar", tema).on_click(move |_, w, cx| cancelar(None, w, cx)))
}
