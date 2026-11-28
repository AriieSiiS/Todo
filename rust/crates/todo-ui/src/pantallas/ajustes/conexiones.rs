//! Conexión Kindle, Google Calendar y Steam. La versión en Rust solo
//! enseña su estado: el agente Kindle y Steam se siguen gestionando desde la
//! app actual y Google Calendar no se sincroniza.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::interruptor::interruptor;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::tarjeta::titulo_fila;
use super::PantallaAjustes;

const SOLO_CONSULTA_KINDLE: &str = "La conexión Kindle se sigue cambiando desde la app actual.";
const SIN_GOOGLE: &str = "La versión nueva no se sincroniza con Google Calendar.";
const SIN_STEAM: &str = "Steam todavía no está en la versión nueva.";

type AlPulsar = Box<dyn Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut gpui_kit::App)>;

fn avisar(texto: &'static str, cx: &Context<PantallaAjustes>) -> AlPulsar {
    Box::new(cx.listener(move |p, _, _, cx| p.avisar(texto, cx)))
}

/// Fila de `ListTile` sin relleno: icono, título y una acción al final.
fn fila_lista(icono: char, titulo: String, final_: impl IntoElement, tema: &Tema) -> Div {
    div()
        .h(px(48.0))
        .flex()
        .items_center()
        .child(Icono::new(icono, tema.m3_variante))
        .child(div().w(px(16.0)))
        .child(div().flex_1().min_w_0().child(Texto::new(titulo, tema.texto_fuerte).tam(16.0).una_linea()))
        .child(final_)
}

pub fn kindle(p: &PantallaAjustes, tema: &Tema, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let interruptor = interruptor("kindle-cerrado", p.kindle.con_todo_cerrado, tema).on_click(avisar(SOLO_CONSULTA_KINDLE, cx));
    let cabecera = div()
        .min_h(px(48.0))
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(Texto::new("Conexión Kindle con Todo cerrado", tema.texto_fuerte).tam(16.0)))
        .child(interruptor);
    let dispositivos = p.kindle.dispositivos.iter().enumerate().map(|(n, nombre)| {
        let revocar = boton::de_icono(format!("revocar-kindle-{n}"), i::LINK_OFF_ROUNDED, tema.m3_variante).on_click(avisar(SOLO_CONSULTA_KINDLE, cx));
        fila_lista(i::MENU_BOOK_ROUNDED, nombre.clone(), revocar, tema)
    });
    let instalar =
        boton::contorno_con_icono("instalar-kindle", i::USB_ROUNDED, "Instalar o actualizar por USB", tema).on_click(avisar(SOLO_CONSULTA_KINDLE, cx));
    div()
        .flex()
        .flex_col()
        .items_start()
        .child(cabecera.w_full())
        .children(dispositivos.map(|d| d.w_full()))
        .child(div().h(px(10.0)))
        .child(instalar)
        .into_any_element()
}

fn texto_suave(texto: impl Into<gpui_kit::SharedString>) -> Texto {
    Texto::new(texto, argb(0xFF7E_7568)).alto(1.35)
}

pub fn google(p: &PantallaAjustes, tema: &Tema, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let espacio = &p.datos.read(cx).espacio;
    let error = espacio.estado.extra.get("calendarSettings").and_then(|a| a.get("lastError")).and_then(|v| v.as_str()).unwrap_or_default().to_owned();
    let mut columna = div().flex().flex_col().items_start();
    columna = match espacio.google_conectado() {
        Some((correo, ultima)) => {
            let ultima = ultima.map(|f| f.componentes()).map_or_else(
                || "Aún no se ha sincronizado.".to_owned(),
                |f| {
                    use chrono::{Datelike, Timelike};
                    format!(
                        "Última sincronización: {}/{}/{} a las {:02}:{:02}. Se repite cada 5 minutos y tras cada cambio.",
                        f.day(),
                        f.month(),
                        f.year(),
                        f.hour(),
                        f.minute()
                    )
                },
            );
            let sincronizar = boton::relleno_con_icono("sincronizar-google", i::SYNC_ROUNDED, "Sincronizar ahora", tema).on_click(avisar(SIN_GOOGLE, cx));
            let desconectar = boton::contorno_con_icono("desconectar-google", i::LINK_OFF_ROUNDED, "Desconectar", tema).on_click(avisar(SIN_GOOGLE, cx));
            columna
                .child(titulo_fila(format!("Conectado como {correo}"), tema))
                .child(div().h(px(4.0)))
                .child(texto_suave(ultima))
                .child(div().h(px(12.0)))
                .child(div().flex().flex_wrap().gap(px(8.0)).child(sincronizar).child(desconectar))
        }
        None => {
            let conectar = boton::relleno_con_icono("conectar-google", i::LINK_ROUNDED, "Conectar con Google", tema).on_click(avisar(SIN_GOOGLE, cx));
            columna
                .child(texto_suave(
                    "Crea en Google Cloud un ID de cliente OAuth de tipo «Aplicación de escritorio», activa la API de Google Calendar y pega aquí el ID y el secreto. Solo se sincroniza tu calendario principal.",
                ))
                .child(div().h(px(12.0)))
                .child(conectar)
        }
    };
    if !error.is_empty() {
        columna = columna.child(div().h(px(10.0))).child(Texto::new(error, argb(0xFFB0_5A2C)));
    }
    columna.into_any_element()
}

/// Campo de texto de solo lectura con la etiqueta subida (o dentro si está vacío).
fn campo_fijo(etiqueta: &'static str, valor: Option<String>, tema: &Tema) -> Div {
    match valor {
        Some(valor) => div()
            .relative()
            .w_full()
            .child(marco::campo(tema, false, None, Texto::new(valor, tema.texto_fuerte).tam(16.0).una_linea(), None))
            .child(marco::etiqueta_flotante(etiqueta, tema.m3_variante, tema.panel, 17.0)),
        None => marco::campo(tema, false, None, Texto::new(etiqueta, tema.m3_variante).tam(16.0).una_linea(), None),
    }
}

pub fn steam(p: &PantallaAjustes, tema: &Tema, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let configurado = p.steam.is_some();
    let ayuda = if configurado { "Déjala vacía para conservar la clave guardada." } else { "Introduce aquí la clave; no la envíes por chat." };
    let etiqueta = if p.steam_leido { "Guardar y comprobar" } else { "Comprobando…" };
    let mut botones = div()
        .flex()
        .flex_wrap()
        .gap_x(px(10.0))
        .gap_y(px(8.0))
        .child(boton::relleno_con_icono("steam-guardar", i::LINK, etiqueta, tema).on_click(avisar(SIN_STEAM, cx)));
    if configurado {
        botones = botones
            .child(boton::contorno("steam-juegos", tema).child(boton::etiqueta("Ver juegos", tema.texto_fuerte)).on_click(avisar(SIN_STEAM, cx)))
            .child(
                boton::contorno("steam-deseados", tema).child(boton::etiqueta("Limpiar lista de deseados", tema.texto_fuerte)).on_click(avisar(SIN_STEAM, cx)),
            )
            .child(boton::texto("steam-desconectar", "Desconectar", tema).on_click(avisar(SIN_STEAM, cx)));
    }
    botones = botones
        .child(boton::texto("steam-clave", "Obtener clave", tema).on_click(|_, _, cx| cx.open_url("https://steamcommunity.com/dev/apikey")))
        .child(boton::texto("steam-privacidad", "Privacidad de Steam", tema).on_click(|_, _, cx| cx.open_url("https://steamcommunity.com/my/edit/settings/")));
    let mensaje =
        configurado.then(|| div().pt(px(10.0)).child(Texto::cuerpo("Conexión guardada. Comprueba el acceso a Steam cuando quieras.", tema.texto_fuerte)));
    div()
        .flex()
        .flex_col()
        .child(campo_fijo("SteamID o enlace del perfil", p.steam.clone(), tema))
        .child(div().h(px(12.0)))
        .child(campo_fijo("Clave de la API de Steam", None, tema))
        .child(div().pt(px(4.0)).pl(px(20.0)).child(Texto::new(ayuda, tema.m3_variante).tam(12.0).alto(1.45).espaciado(0.4)))
        .child(div().h(px(12.0)))
        .child(botones)
        .children(mensaje)
        .into_any_element()
}
