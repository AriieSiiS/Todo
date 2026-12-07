//! «Limpiar lista de deseados» (`SteamListaDeseadosDialog`): pide el token
//! de sesión si falta, quita los juegos del plan familiar de la lista de
//! deseados y enseña el resultado. Todo lo de Steam va en segundo plano.

use futures::StreamExt;
use gpui_kit::{div, prelude::*, px, AnyElement, AppContext, ClipboardItem, Context, Div, Entity, EventEmitter, SharedString, Window};
use todo_almacen::steam_red::deseados::{self, Fallo, Juego, Limpieza, PAGINA_TOKEN};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::juegos_steam::Cerrar;
use crate::pantallas::miniaturas::comun::girando;

const DESCARGANDO: &str = "Descargando la lista de deseados y el plan familiar…";
const EXPLICACION: &str = "El plan familiar y los cambios en la lista de deseados necesitan un token de sesión de Steam; la clave de la API no sirve. \
Abre la página con la sesión de Steam iniciada en el navegador, copia todo su texto y pégalo aquí. El token dura unas 24 horas y se guarda cifrado en este PC.";

enum Fase {
    Token { aviso: Option<String>, guardando: bool },
    Trabajando(String),
    Resultado { limpieza: Limpieza, copiado: bool },
    Error(String),
}

pub struct DeseadosSteam {
    token: Entity<Campo>,
    fase: Fase,
}

impl EventEmitter<Cerrar> for DeseadosSteam {}

impl DeseadosSteam {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let estilo = Estilo::campo(&Tema::actual(cx));
        let token = cx.new(|cx| Campo::new("", estilo, window, cx).lineas(1, Some(1)).oculto().etiqueta("Token de sesión de Steam"));
        cx.subscribe(&token, |d: &mut Self, _, ev: &EventoCampo, cx| match ev {
            EventoCampo::Enviar => d.guardar_token(cx),
            _ => cx.notify(),
        })
        .detach();
        let mut dialogo = Self { token, fase: Fase::Trabajando(DESCARGANDO.to_owned()) };
        dialogo.empezar(cx);
        dialogo
    }

    fn pedir_token(&mut self, fallo: &Fallo, cx: &mut Context<Self>) {
        self.fase = Fase::Token { aviso: (!fallo.falta).then(|| fallo.texto.clone()), guardando: false };
        cx.notify();
    }

    fn al_fallar(&mut self, fallo: &Fallo, cx: &mut Context<Self>) {
        if fallo.token {
            self.pedir_token(fallo, cx);
        } else {
            self.fase = Fase::Error(fallo.texto.clone());
            cx.notify();
        }
    }

    fn empezar(&mut self, cx: &mut Context<Self>) {
        self.fase = Fase::Trabajando(DESCARGANDO.to_owned());
        cx.notify();
        cx.spawn(async move |d, cx| {
            let vigente = cx.background_executor().spawn(async { deseados::token_vigente() }).await;
            let _ = d.update(cx, |d, cx| match vigente {
                Ok(_) => d.ejecutar(cx),
                Err(fallo) => d.al_fallar(&fallo, cx),
            });
        })
        .detach();
    }

    fn guardar_token(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.fase, Fase::Token { guardando: false, .. }) {
            return;
        }
        let texto = self.token.read(cx).texto().to_owned();
        self.fase = Fase::Token { aviso: None, guardando: true };
        cx.notify();
        cx.spawn(async move |d, cx| {
            let guardado = cx.background_executor().spawn(async move { deseados::guardar_token(&texto) }).await;
            let _ = d.update(cx, |d, cx| match guardado {
                Ok(_) => {
                    d.token.update(cx, |c, cx| c.poner_texto("", cx));
                    d.ejecutar(cx);
                }
                Err(fallo) => d.pedir_token(&Fallo { token: true, falta: false, ..fallo }, cx),
            });
        })
        .detach();
    }

    fn ejecutar(&mut self, cx: &mut Context<Self>) {
        self.fase = Fase::Trabajando(DESCARGANDO.to_owned());
        cx.notify();
        let (envio, mut avances) = futures::channel::mpsc::unbounded::<(usize, usize)>();
        cx.spawn(async move |d, cx| {
            let tarea = cx.background_executor().spawn(async move { deseados::limpiar(&|hechos, total| drop(envio.unbounded_send((hechos, total)))) });
            while let Some((hechos, total)) = avances.next().await {
                let texto = if hechos < total {
                    format!("Quitando de la lista de deseados: {} de {total}…", hechos + 1)
                } else {
                    "Guardando el resultado…".to_owned()
                };
                let _ = d.update(cx, |d, cx| {
                    d.fase = Fase::Trabajando(texto);
                    cx.notify();
                });
            }
            let resultado = tarea.await;
            let _ = d.update(cx, |d, cx| match resultado {
                Ok(limpieza) => {
                    d.fase = Fase::Resultado { limpieza, copiado: false };
                    cx.notify();
                }
                Err(fallo) => d.al_fallar(&fallo, cx),
            });
        })
        .detach();
    }

    fn copiar(&mut self, cx: &mut Context<Self>) {
        if let Fase::Resultado { limpieza, copiado } = &mut self.fase {
            cx.write_to_clipboard(ClipboardItem::new_string(limpieza.texto()));
            *copiado = true;
            cx.notify();
        }
    }

    fn paso_token(&self, aviso: Option<&String>, guardando: bool, window: &Window, cx: &mut Context<Self>) -> Div {
        let tema = Tema::actual(cx);
        let aviso = aviso.map(|a| div().pb(px(12.0)).child(Texto::cuerpo(a.clone(), tema.peligro)));
        let abrir =
            boton::texto_con_icono("abrir-token-steam", i::OPEN_IN_NEW, "Abrir la página del token", &tema).on_click(|_, _, cx| cx.open_url(PAGINA_TOKEN));
        let ayuda = Texto::new("Puedes pegar la página completa; no lo envíes por chat.", tema.m3_variante).tam(12.0).alto(1.45).espaciado(0.4);
        let etiqueta = if guardando { "Comprobando…" } else { "Guardar y continuar" };
        let guardar = boton::relleno_con_icono("guardar-token-steam", i::CHECK, etiqueta, &tema).on_click(cx.listener(|d, _, _, cx| d.guardar_token(cx)));
        div()
            .flex()
            .flex_col()
            .children(aviso)
            .child(Texto::cuerpo(EXPLICACION, tema.texto_fuerte))
            .child(div().h(px(12.0)))
            .child(div().flex().child(abrir))
            .child(div().h(px(8.0)))
            .child(marco::con_etiqueta(&tema, &self.token, None, window, cx))
            .child(div().pt(px(4.0)).pl(px(20.0)).child(ayuda))
            .child(div().h(px(16.0)))
            .child(div().flex().child(guardar))
    }
}

/// `ListTile` denso con el enlace del juego (y el motivo si falló).
fn fila(juego: &Juego, motivo: Option<&str>, tema: &Tema) -> impl IntoElement {
    let url = juego.url();
    let debajo = motivo.map_or_else(|| url.clone(), |m| format!("{url}\n{m}"));
    let abrir = url.clone();
    div()
        .id(SharedString::from(format!("deseado-{}", juego.app)))
        .py(px(4.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .on_click(move |_, _, cx| cx.open_url(&abrir))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(Texto::cuerpo(juego.nombre.clone(), tema.texto_fuerte))
                .child(Texto::new(debajo, tema.m3_variante).tam(13.0)),
        )
        .child(
            boton::de_icono_tam(SharedString::from(format!("abrir-deseado-{}", juego.app)), i::OPEN_IN_NEW, tema.m3_icono, 18.0)
                .on_click(move |_, _, cx| cx.open_url(&url)),
        )
}

fn paso_resultado(limpieza: &Limpieza, copiado: bool, tema: &Tema, cx: &mut Context<DeseadosSteam>) -> Div {
    let mut lista = div().flex().flex_col().children(limpieza.quitados.iter().map(|j| fila(j, None, tema)));
    if !limpieza.fallos.is_empty() {
        lista = lista
            .child(div().h(px(12.0)))
            .child(Texto::new("No se pudieron quitar", tema.peligro).tam(14.0).peso(500))
            .children(limpieza.fallos.iter().map(|(j, m)| fila(j, Some(m), tema)));
    }
    let archivo = limpieza.archivo.as_ref().map(|a| div().pt(px(12.0)).child(Texto::new(format!("Guardado en {a}"), tema.m3_variante).tam(12.0)));
    let copiar = (limpieza.total() > 0).then(|| {
        let (icono, texto) = if copiado { (i::CHECK, "Lista copiada") } else { (i::COPY, "Copiar lista") };
        div().pt(px(12.0)).flex().child(boton::relleno_con_icono("copiar-deseados", icono, texto, tema).on_click(cx.listener(|d, _, _, cx| d.copiar(cx))))
    });
    div()
        .flex()
        .flex_col()
        .child(Texto::new(limpieza.primera_linea(), tema.texto_fuerte).tam(14.0).peso(500))
        .when(limpieza.total() > 0, |d| d.child(div().id("lista-deseados").max_h(px(380.0)).overflow_y_scroll().child(lista)))
        .children(archivo)
        .children(copiar)
}

impl Render for DeseadosSteam {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let contenido: AnyElement =
            match &self.fase {
                Fase::Token { aviso, guardando } => self.paso_token(aviso.as_ref(), *guardando, window, cx).into_any_element(),
                Fase::Trabajando(texto) => div()
                    .flex()
                    .items_center()
                    .child(girando(20.0, 2.0, tema.m3_primario))
                    .child(div().w(px(14.0)))
                    .child(Texto::cuerpo(texto.clone(), tema.texto_fuerte))
                    .into_any_element(),
                Fase::Error(texto) => div()
                    .flex()
                    .flex_col()
                    .child(Texto::cuerpo(texto.clone(), tema.texto_fuerte))
                    .child(div().h(px(16.0)))
                    .child(div().flex().child(
                        boton::relleno_con_icono("reintentar-deseados", i::REFRESH, "Reintentar", &tema).on_click(cx.listener(|d, _, _, cx| d.empezar(cx))),
                    ))
                    .into_any_element(),
                Fase::Resultado { limpieza, copiado } => paso_resultado(limpieza, *copiado, &tema, cx).into_any_element(),
            };
        let cerrar_boton = boton::de_icono("cerrar-deseados", i::CLOSE, tema.m3_icono).on_click(cx.listener(|_, _, _, cx| cx.emit(Cerrar)));
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        };
        Dialogo::new("Limpiar lista de deseados", div().w(px(632.0)).child(contenido), cerrar).sin_ancho_maximo().junto_al_titulo(cerrar_boton)
    }
}
