//! Conexión Kindle, Google Calendar y Steam.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, SharedString, Window};

use crate::pantallas::miniaturas::comun::girando;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::interruptor::interruptor;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::tarjeta::titulo_fila;
use super::PantallaAjustes;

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
    let interruptor = interruptor("kindle-cerrado", p.kindle.con_todo_cerrado, tema).on_click(cx.listener(|p, _, _, cx| p.alternar_kindle(cx)));
    let cabecera = div()
        .min_h(px(48.0))
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(Texto::new("Conexión Kindle con Todo cerrado", tema.texto_fuerte).tam(16.0)))
        .child(interruptor);
    let dispositivos = p.kindle.dispositivos.iter().enumerate().map(|(n, (id, nombre))| {
        let (id, nombre_aviso) = (id.clone(), nombre.clone());
        let revocar = boton::de_icono(format!("revocar-kindle-{n}"), i::LINK_OFF_ROUNDED, tema.m3_variante)
            .on_click(cx.listener(move |p, _, _, cx| p.revocar_kindle(&id, &nombre_aviso, cx)));
        fila_lista(i::MENU_BOOK_ROUNDED, nombre.clone(), revocar, tema)
    });
    let instalar = boton::contorno_con_icono("instalar-kindle", i::USB_ROUNDED, "Instalar o actualizar por USB", tema)
        .on_click(cx.listener(|p, _, _, cx| p.instalar_kindle(cx)));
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

/// «Última sincronización: 16/11/2026 a las 20:17. …».
fn texto_ultima(ultima: Option<chrono::NaiveDateTime>) -> String {
    use chrono::{Datelike, Timelike};
    match ultima {
        None => "Aún no se ha sincronizado.".to_owned(),
        Some(f) => format!(
            "Última sincronización: {}/{}/{} a las {:02}:{:02}. Se repite cada 5 minutos y tras cada cambio.",
            f.day(),
            f.month(),
            f.year(),
            f.hour(),
            f.minute()
        ),
    }
}

pub fn google(p: &PantallaAjustes, tema: &Tema, window: &Window, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let datos = p.datos.read(cx);
    let error = datos.espacio.google_error();
    let ocupado = datos.google.ocupado();
    let conexion = datos.espacio.google_conectado();
    let mut columna = div().flex().flex_col().items_start();
    columna = match conexion {
        Some((correo, ultima)) => {
            let ultima = texto_ultima(ultima.map(|f| f.en_local()));
            let sincronizar = if ocupado {
                boton::relleno(SharedString::from("sincronizar-google"), tema)
                    .opacity(0.6)
                    .child(girando(16.0, 2.0, boton::tinta_relleno(tema)))
                    .child(div().w(px(8.0)))
                    .child(boton::etiqueta("Sincronizar ahora", boton::tinta_relleno(tema)))
            } else {
                boton::relleno_con_icono("sincronizar-google", i::SYNC_ROUNDED, "Sincronizar ahora", tema)
                    .on_click(cx.listener(|p, _, _, cx| p.sincronizar_google(cx)))
            };
            let desconectar = boton::contorno_con_icono("desconectar-google", i::LINK_OFF_ROUNDED, "Desconectar", tema)
                .on_click(cx.listener(|p, _, _, cx| p.desconectar_google(cx)));
            columna
                .child(titulo_fila(format!("Conectado como {correo}"), tema))
                .child(div().h(px(4.0)))
                .child(texto_suave(ultima))
                .child(div().h(px(12.0)))
                .child(div().flex().flex_wrap().gap(px(8.0)).child(sincronizar).child(desconectar))
        }
        None => sin_conectar(p, columna, tema, window, cx),
    };
    if !error.is_empty() {
        columna = columna.child(div().h(px(10.0))).child(Texto::new(error, argb(0xFFB0_5A2C)));
    }
    columna.into_any_element()
}

/// Sin conectar: la explicación, el ID y el secreto, y «Conectar con Google».
fn sin_conectar(p: &PantallaAjustes, columna: Div, tema: &Tema, window: &Window, cx: &mut Context<PantallaAjustes>) -> Div {
    let conectar =
        boton::relleno_con_icono("conectar-google", i::LINK_ROUNDED, "Conectar con Google", tema).on_click(cx.listener(|p, _, _, cx| p.conectar_google(cx)));
    let columna = columna.child(texto_suave(
        "Crea en Google Cloud un ID de cliente OAuth de tipo «Aplicación de escritorio», activa la API de Google Calendar y pega aquí el ID y el secreto. Solo se sincroniza tu calendario principal.",
    ));
    let campos = p.campos_google().map(|(id, secreto)| {
        div()
            .w_full()
            .pt(px(12.0))
            .flex()
            .flex_col()
            .child(marco::con_etiqueta(tema, id, None, window, cx))
            .child(div().h(px(10.0)))
            .child(marco::con_etiqueta(tema, secreto, None, window, cx))
    });
    columna.children(campos).child(div().h(px(12.0))).child(conectar)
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

/// «Guardar y comprobar» y, con la conexión hecha, el resto de acciones.
fn botones_steam(p: &PantallaAjustes, tema: &Tema, cx: &mut Context<PantallaAjustes>) -> Div {
    let etiqueta = if p.steam.ocupado { "Comprobando…" } else { "Guardar y comprobar" };
    let mut botones = div()
        .flex()
        .flex_wrap()
        .gap_x(px(10.0))
        .gap_y(px(8.0))
        .child(boton::relleno_con_icono("steam-guardar", i::LINK, etiqueta, tema).on_click(cx.listener(|p, _, _, cx| p.guardar_steam(cx))));
    if p.steam.configurado {
        botones = botones
            .child(
                boton::contorno("steam-juegos", tema)
                    .child(boton::etiqueta("Ver juegos", tema.texto_fuerte))
                    .on_click(cx.listener(|p, _, window, cx| p.ver_juegos_steam(window, cx))),
            )
            .child(
                boton::contorno("steam-deseados", tema)
                    .child(boton::etiqueta("Limpiar lista de deseados", tema.texto_fuerte))
                    .on_click(cx.listener(|p, _, window, cx| p.limpiar_deseados(window, cx))),
            )
            .child(boton::texto("steam-desconectar", "Desconectar", tema).on_click(cx.listener(|p, _, _, cx| p.desconectar_steam(cx))));
    }
    botones
        .child(boton::texto("steam-clave", "Obtener clave", tema).on_click(|_, _, cx| cx.open_url("https://steamcommunity.com/dev/apikey")))
        .child(boton::texto("steam-privacidad", "Privacidad de Steam", tema).on_click(|_, _, cx| cx.open_url("https://steamcommunity.com/my/edit/settings/")))
}

pub fn steam(p: &PantallaAjustes, tema: &Tema, window: &Window, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let s = &p.steam;
    let ayuda = if s.configurado { "Déjala vacía para conservar la clave guardada." } else { "Introduce aquí la clave; no la envíes por chat." };
    let botones = botones_steam(p, tema, cx);
    let mensaje = (!s.mensaje.is_empty()).then(|| div().pt(px(10.0)).child(Texto::cuerpo(s.mensaje.clone(), tema.texto_fuerte)));
    let campo = |entidad: Option<&gpui_kit::Entity<todo_ui_kit::campo::Campo>>, etiqueta: &'static str| match entidad {
        Some(e) => marco::con_etiqueta(tema, e, None, window, cx),
        None => campo_fijo(etiqueta, None, tema),
    };
    let (perfil, clave) = (s.campos.as_ref().map(|c| &c.0), s.campos.as_ref().map(|c| &c.1));
    div()
        .flex()
        .flex_col()
        .child(campo(perfil, "SteamID o enlace del perfil"))
        .child(div().h(px(12.0)))
        .child(campo(clave, "Clave de la API de Steam"))
        .child(div().pt(px(4.0)).pl(px(20.0)).child(Texto::new(ayuda, tema.m3_variante).tam(12.0).alto(1.45).espaciado(0.4)))
        .child(div().h(px(12.0)))
        .child(botones)
        .children(mensaje)
        .into_any_element()
}
