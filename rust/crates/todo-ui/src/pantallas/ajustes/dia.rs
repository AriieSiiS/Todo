//! «Regla del día» y «Notificaciones», con sus desplegables de horas y de
//! recordatorio predeterminado.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, rgb, AnyElement, App, Context, Div, Window};
use todo_aplicacion::ajustes::{Aviso, RECORDATORIOS};
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::interruptor::interruptor;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::tarjeta::{divisor, fila};
use super::{Desplegable, PantallaAjustes};

const HORAS_FIN: (u32, u32) = (0, 12);
const HORAS_SIGUIENTE: (u32, u32) = (5, 14);

fn horas((primera, ultima): (u32, u32)) -> Vec<u32> {
    (primera..=ultima).collect()
}

fn texto_hora(hora: u32) -> String {
    format!("{hora:02}:00")
}

/// Lo fijo de cada campo de hora de «Regla del día».
struct CampoHora {
    id: &'static str,
    etiqueta: &'static str,
    rango: (u32, u32),
    cual: Desplegable,
}

const CAMPO_FIN: CampoHora = CampoHora { id: "hora-fin-dia", etiqueta: "El día termina a las", rango: HORAS_FIN, cual: Desplegable::FinDelDia };
const CAMPO_SIGUIENTE: CampoHora =
    CampoHora { id: "hora-siguiente-dia", etiqueta: "Adelantar el próximo día desde", rango: HORAS_SIGUIENTE, cual: Desplegable::SiguienteDia };

/// `_SettingsHourField`: etiqueta en negrita y el desplegable con el reloj.
fn campo_hora(c: &CampoHora, valor: u32, medida: &Medida, tema: &Tema, cx: &Context<PantallaAjustes>) -> Div {
    let opciones = horas(c.rango);
    let elegida = if opciones.contains(&valor) { valor } else { c.rango.0 };
    let cual = c.cual;
    let campo = desplegable::campo(c.id, &Opcion::texto(texto_hora(elegida)).fuerte(), Some(i::SCHEDULE_ROUNDED), medida, tema)
        .on_click(cx.listener(move |p, _, _, cx| p.abrir_desplegable(cual, cx)));
    div().flex_1().min_w_0().flex().flex_col().child(Texto::new(c.etiqueta, tema.texto_fuerte).tam(15.0).peso(700)).child(div().h(px(10.0))).child(campo)
}

pub fn regla(p: &PantallaAjustes, tema: &Tema, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let espacio = &p.datos.read(cx).espacio;
    let ajustes = espacio.estado.ajustes_dia.clone();
    let manual = espacio.tiene_dia_manual();
    let fin = campo_hora(&CAMPO_FIN, ajustes.fin_del_dia, &p.medida_fin, tema, cx);
    let siguiente = campo_hora(&CAMPO_SIGUIENTE, ajustes.siguiente_dia_visible, &p.medida_siguiente, tema, cx);
    let anterior = boton::contorno_con_icono("dia-anterior", i::SKIP_PREVIOUS_ROUNDED, "Día anterior", tema)
        .on_click(cx.listener(|p, _, _, cx| p.cambiar(cx, |e| e.dia_anterior())));
    let automatico = manual.then(|| {
        boton::contorno_con_icono("dia-automatico", i::UNDO_ROUNDED, "Volver a automático", tema)
            .on_click(cx.listener(|p, _, _, cx| p.cambiar(cx, |e| e.dia_automatico())))
    });
    let siguiente_dia = boton::relleno_con_icono("dia-siguiente", i::SKIP_NEXT_ROUNDED, "Día siguiente", tema)
        .on_click(cx.listener(|p, _, _, cx| p.cambiar(cx, |e| e.dia_siguiente())));
    let botones = div().flex().flex_wrap().justify_end().gap(px(8.0)).child(anterior).children(automatico).child(siguiente_dia);
    let titulo = if manual { "Día cambiado manualmente" } else { "Cambiar el día actual" };
    div()
        .flex()
        .flex_col()
        .child(div().flex().items_start().child(fin).child(div().w(px(16.0))).child(siguiente))
        .child(divisor(34.0, tema))
        .child(fila(titulo, botones, tema))
        .into_any_element()
}

fn interruptor_aviso(aviso: Aviso, activo: bool, tema: &Tema, cx: &Context<PantallaAjustes>) -> impl IntoElement {
    let id = match aviso {
        Aviso::Activados => "avisos-activados",
        Aviso::ComienzoDelDia => "aviso-comienzo",
        Aviso::CierreDelDia => "aviso-cierre",
    };
    interruptor(id, activo, tema).on_click(cx.listener(move |p, _, _, cx| p.cambiar(cx, |e| e.poner_aviso(aviso, !activo))))
}

pub fn avisos(p: &PantallaAjustes, tema: &Tema, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let espacio = &p.datos.read(cx).espacio;
    let activo = |a| espacio.aviso_activo(a);
    let (activados, comienzo, cierre) = (activo(Aviso::Activados), activo(Aviso::ComienzoDelDia), activo(Aviso::CierreDelDia));
    let minutos = espacio.minutos_recordatorio();
    let etiqueta = espacio.texto_avisos();
    let mut columna = div().flex().flex_col().child(fila("Activar recordatorios", interruptor_aviso(Aviso::Activados, activados, tema, cx), tema));
    if activados {
        let texto = RECORDATORIOS.iter().find(|(m, _)| *m == minutos).map_or("30 minutos", |(_, t)| t);
        let recordatorio = desplegable::campo("recordatorio-predeterminado", &Opcion::texto(texto).fuerte(), None, &p.medida_recordatorio, tema)
            .on_click(cx.listener(|p, _, _, cx| p.abrir_desplegable(Desplegable::Recordatorio, cx)));
        columna = columna
            .child(divisor(30.0, tema))
            .child(fila("Comienzo del día", interruptor_aviso(Aviso::ComienzoDelDia, comienzo, tema, cx), tema))
            .child(divisor(30.0, tema))
            .child(fila("Cierre del día", interruptor_aviso(Aviso::CierreDelDia, cierre, tema, cx), tema))
            .child(divisor(30.0, tema))
            .child(fila("Recordatorio predeterminado", div().w(px(170.0)).child(recordatorio), tema));
    }
    columna.child(div().h(px(18.0))).child(pie_avisos(p, etiqueta, tema, cx)).into_any_element()
}

/// Botones de prueba y estado de los avisos (o el fallo de la última prueba).
fn pie_avisos(p: &PantallaAjustes, etiqueta: String, tema: &Tema, cx: &mut Context<PantallaAjustes>) -> Div {
    let prueba = boton::relleno_con_icono("enviar-prueba", i::SEND_OUTLINED, "Enviar prueba", tema)
        .on_click(cx.listener(|p, _, _, cx| p.probar_aviso(false, cx)));
    let alarma = boton::relleno_con_icono("probar-alarma", i::ALARM_ROUNDED, "Probar alarma importante", tema)
        .on_click(cx.listener(|p, _, _, cx| p.probar_aviso(true, cx)));
    let estado = match &p.error_avisos {
        Some(error) => Texto::new(error.clone(), rgb(0x9D5D3A)),
        None => Texto::new(etiqueta, tema.texto_suave),
    };
    let ajustes_windows = p.error_avisos.as_ref().filter(|e| e.contains("Windows")).map(|_| {
        boton::contorno_con_icono("ajustes-windows", i::SETTINGS_OUTLINED, "Abrir ajustes de Windows", tema)
            .on_click(|_, _, cx| cx.open_url("ms-settings:notifications"))
    });
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(12.0))
        .gap_y(px(10.0))
        .child(prueba)
        .child(alarma)
        .child(estado.tam(13.0))
        .children(ajustes_windows)
}

/// Menú del desplegable abierto, encima de todo.
pub fn menu(p: &PantallaAjustes, cx: &mut Context<PantallaAjustes>) -> Option<AnyElement> {
    let cual = p.desplegable?;
    let espacio = &p.datos.read(cx).espacio;
    let (opciones, elegida, medida): (Vec<Opcion>, usize, &Medida) = match cual {
        Desplegable::FinDelDia | Desplegable::SiguienteDia => {
            let (rango, valor, medida) = if cual == Desplegable::FinDelDia {
                (HORAS_FIN, espacio.estado.ajustes_dia.fin_del_dia, &p.medida_fin)
            } else {
                (HORAS_SIGUIENTE, espacio.estado.ajustes_dia.siguiente_dia_visible, &p.medida_siguiente)
            };
            let lista = horas(rango);
            let elegida = lista.iter().position(|h| *h == valor).unwrap_or(0);
            (lista.into_iter().map(|h| Opcion::texto(texto_hora(h)).fuerte()).collect(), elegida, medida)
        }
        Desplegable::Recordatorio => {
            let minutos = espacio.minutos_recordatorio();
            let elegida = RECORDATORIOS.iter().position(|(m, _)| *m == minutos).unwrap_or(3);
            (RECORDATORIOS.iter().map(|(_, t)| Opcion::texto(*t).fuerte()).collect(), elegida, &p.medida_recordatorio)
        }
    };
    let pantalla = cx.weak_entity();
    let cerrar = {
        let pantalla = pantalla.clone();
        Rc::new(move |_: &mut Window, cx: &mut App| {
            let _ = pantalla.update(cx, |p, cx| {
                p.desplegable = None;
                cx.notify();
            });
        })
    };
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
        let _ = pantalla.update(cx, |p, cx| elegir(p, cual, n, cx));
    });
    Some(desplegable::Menu::new(opciones, elegida, medida.limites(), al_elegir, cerrar).into_any_element())
}

fn elegir(p: &mut PantallaAjustes, cual: Desplegable, n: usize, cx: &mut Context<PantallaAjustes>) {
    match cual {
        Desplegable::FinDelDia => {
            let hora = horas(HORAS_FIN)[n];
            p.cambiar(cx, |e| e.poner_fin_del_dia(hora));
        }
        Desplegable::SiguienteDia => {
            let hora = horas(HORAS_SIGUIENTE)[n];
            p.cambiar(cx, |e| e.poner_siguiente_dia_visible(hora));
        }
        Desplegable::Recordatorio => {
            let minutos = RECORDATORIOS[n].0;
            p.cambiar(cx, |e| e.poner_minutos_recordatorio(minutos));
        }
    }
}
