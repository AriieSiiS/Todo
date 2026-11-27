//! Recordatorios y Google Calendar del editor.

use chrono::Duration;
use gpui_kit::{div, prelude::*, px, Context, Div, SharedString};
use todo_aplicacion::formato;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::interruptor::interruptor;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{chip, iconos, Tema};

use super::formulario::{dos_columnas, hueco};
use super::subtareas::{boton_pequeno, caja_suave};
use super::{Abierto, EditorTarea};
use crate::editores::etiqueta;

/// Avisos rápidos (`_quickReminderMinutes`).
const RAPIDOS: [i64; 6] = [0, 5, 15, 30, 60, 1440];

/// `_reminderPresetLabelGlobal`.
pub(super) fn texto_aviso(minutos: i64) -> String {
    match minutos {
        0 => "A la hora exacta".to_owned(),
        60 => "1 hora antes".to_owned(),
        1440 => "24 horas antes".to_owned(),
        m => format!("{m} min antes"),
    }
}

impl EditorTarea {
    /// `_activeReminderLabel`: «15 min antes · Viernes, 27 de noviembre a las 09:45».
    fn texto_aviso_activo(&self, minutos: i64) -> String {
        let momento = self.fecha.and_time(self.hora) - Duration::minutes(minutos);
        format!("{} · {} a las {}", texto_aviso(minutos), formato::fecha_larga(momento.date()), formato::hora(momento))
    }

    fn tocar_avisos(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Self)) {
        cambio(self);
        self.avisos_tocados = true;
        cx.notify();
    }
}

pub(super) fn seccion(e: &EditorTarea, tema: &Tema, cx: &mut Context<EditorTarea>) -> Div {
    dos_columnas(recordatorios(e, tema, cx), calendario(e, tema, cx), 18.0)
}

fn recordatorios(e: &EditorTarea, tema: &Tema, cx: &mut Context<EditorTarea>) -> Div {
    let mut chips = vec![chip::filtro("sin-aviso", "Sin aviso", None, e.avisos.is_empty(), tema)
        .on_click(cx.listener(|e, _, _, cx| e.tocar_avisos(cx, |e| e.avisos.clear())))
        .into_any_element()];
    for minutos in RAPIDOS {
        let elegido = e.avisos.contains_key(&minutos);
        let id = SharedString::from(format!("aviso-{minutos}"));
        let chip = chip::filtro(id, texto_aviso(minutos), Some(iconos::NOTIFICATIONS_NONE_ROUNDED), elegido, tema).on_click(cx.listener(
            move |e, _, _, cx| {
                e.tocar_avisos(cx, |e| {
                    if e.avisos.remove(&minutos).is_none() {
                        e.avisos.insert(minutos, false);
                    }
                })
            },
        ));
        chips.push(chip.into_any_element());
    }
    chips.push(
        chip::accion("personalizar-aviso", "Personalizar", iconos::ADD_ROUNDED, tema)
            .on_click(cx.listener(|e, _, _, cx| e.abrir(Some(Abierto::Aviso), cx)))
            .into_any_element(),
    );
    let (icono, resumen) = if e.avisos.is_empty() {
        (iconos::NOTIFICATIONS_OFF_OUTLINED, "Avisos activos: ninguno".to_owned())
    } else {
        (iconos::NOTIFICATIONS_ACTIVE_OUTLINED, format!("Avisos activos ({})", e.avisos.len()))
    };
    let resumen = div()
        .flex()
        .items_center()
        .child(Icono::new(icono, tema.texto_suave).tam(17.0))
        .child(div().w(px(7.0)))
        .child(Texto::cuerpo(resumen, tema.texto_fuerte).tam(13.0).peso(600));
    let mut columna = div()
        .flex()
        .flex_col()
        .child(etiqueta("Recordatorios", tema))
        .child(hueco(8.0))
        .child(div().flex().flex_wrap().gap(px(chip::SEPARACION)).children(chips))
        .child(hueco(10.0))
        .child(resumen);
    if !e.avisos.is_empty() {
        let filas: Vec<_> = e.avisos.iter().map(|(&minutos, &importante)| aviso_activo(e, minutos, importante, tema, cx)).collect();
        columna = columna.child(hueco(8.0)).children(filas);
    }
    columna
}

/// Fila de un aviso activo con su interruptor «Importante».
fn aviso_activo(e: &EditorTarea, minutos: i64, importante: bool, tema: &Tema, cx: &mut Context<EditorTarea>) -> Div {
    let (icono, color) = if importante {
        (iconos::NOTIFICATION_IMPORTANT_ROUNDED, argb(0xFFB0_5C22))
    } else {
        (iconos::NOTIFICATIONS_ACTIVE_OUTLINED, argb(0xFF70_835D))
    };
    let alternar = interruptor(SharedString::from(format!("importante-{minutos}")), importante, tema).on_click(cx.listener(
        move |e, _, _, cx| {
            e.tocar_avisos(cx, |e| {
                e.avisos.insert(minutos, !importante);
            })
        },
    ));
    let quitar = boton_pequeno(SharedString::from(format!("quitar-aviso-{minutos}")), iconos::CLOSE_ROUNDED, tema)
        .on_click(cx.listener(move |e, _, _, cx| e.tocar_avisos(cx, |e| {
            e.avisos.remove(&minutos);
        })));
    div().pb(px(8.0)).child(
        caja_suave(tema)
            .pl(px(12.0))
            .pr(px(5.0))
            .py(px(7.0))
            .flex()
            .items_center()
            .child(Icono::new(icono, color).tam(19.0))
            .child(div().w(px(9.0)))
            .child(div().flex_1().min_w_0().child(Texto::cuerpo(e.texto_aviso_activo(minutos), tema.texto_fuerte).peso(600)))
            .child(Texto::cuerpo("Importante", tema.texto_fuerte).tam(12.0).una_linea())
            .child(alternar)
            .child(quitar),
    )
}

fn calendario(e: &EditorTarea, tema: &Tema, cx: &mut Context<EditorTarea>) -> Div {
    let alternar = interruptor("sincronizar-google", e.sincronizar, tema).on_click(cx.listener(|e, _, _, cx| {
        e.sincronizar = !e.sincronizar;
        cx.notify();
    }));
    let caja = caja_suave(tema)
        .px(px(12.0))
        .py(px(10.0))
        .flex()
        .items_center()
        .child(Icono::new(iconos::CALENDAR_MONTH_ROUNDED, argb(0xFF4A_82D9)))
        .child(div().w(px(10.0)))
        .child(div().flex_1().child(Texto::cuerpo("Google Calendar", tema.texto_fuerte).una_linea()))
        .child(alternar);
    div().flex().flex_col().child(etiqueta("Sincronizar con calendario", tema)).child(hueco(8.0)).child(caja)
}
