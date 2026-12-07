//! «Ver juegos» de la tarjeta Steam (`SteamGameDialog` sin ficha): tus
//! juegos con buscador y, al elegir uno, sus logros. La red va en segundo
//! plano y los logros se guardan como los de la ficha de Biblioteca.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, uniform_list, AnyElement, AppContext, Context, Div, Entity, EventEmitter, SharedString, Window};
use serde_json::Value;
use todo_almacen::steam::{self, Logro, Logros};
use todo_almacen::steam_red;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use crate::pantallas::biblioteca::ficha_logros::{barra_logros, decimal, ordenar, tarjeta_logro};
use crate::pantallas::miniaturas::comun::girando;

/// Se pidió cerrar el diálogo.
pub struct Cerrar;

enum Carga<T> {
    Cargando,
    Lista(T),
    Fallo(String),
}

struct Juego {
    app: u64,
    nombre: String,
    minutos: Option<f64>,
}

impl Juego {
    fn de(v: &Value) -> Option<Self> {
        let nombre = v.get("name").and_then(Value::as_str).unwrap_or("Juego").to_owned();
        Some(Self { app: v.get("appid")?.as_u64()?, nombre, minutos: v.get("playtime_minutes").and_then(Value::as_f64) })
    }

    /// `_hours`.
    fn horas(&self) -> String {
        self.minutos.map_or("Horas no disponibles".to_owned(), |m| format!("{} h jugadas", decimal(m / 60.0)))
    }
}

pub struct JuegosSteam {
    busqueda: Entity<Campo>,
    juegos: Carga<Rc<[Juego]>>,
    /// Logros del juego elegido.
    logros: Option<(u64, Carga<Logros>)>,
}

impl EventEmitter<Cerrar> for JuegosSteam {}

impl JuegosSteam {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let estilo = Estilo::campo(&Tema::actual(cx));
        let busqueda = cx.new(|cx| Campo::new("", estilo, window, cx).lineas(1, Some(1)).etiqueta("Buscar en tus juegos de Steam"));
        cx.subscribe(&busqueda, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        let mut juegos = Self { busqueda, juegos: Carga::Cargando, logros: None };
        juegos.cargar(cx);
        juegos
    }

    fn cargar(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |d, cx| {
            let lista = cx.background_executor().spawn(async { steam_red::juegos(false) }).await;
            let _ = d.update(cx, |d, cx| {
                d.juegos = match lista {
                    Ok(lista) => Carga::Lista(lista.iter().filter_map(Juego::de).collect()),
                    Err(error) => Carga::Fallo(error),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn elegir(&mut self, app: u64, refrescar: bool, cx: &mut Context<Self>) {
        self.logros = Some((app, Carga::Cargando));
        cx.notify();
        cx.spawn(async move |d, cx| {
            let resultado = cx
                .background_executor()
                .spawn(async move {
                    steam_red::logros(app, refrescar)
                        .and_then(|_| steam::logros_de_app(app).ok_or_else(|| "No se pudieron leer los logros guardados.".to_owned()))
                })
                .await;
            let _ = d.update(cx, |d, cx| {
                d.logros = Some((app, resultado.map_or_else(Carga::Fallo, Carga::Lista)));
                cx.notify();
            });
        })
        .detach();
    }

    fn visibles(&self, cx: &Context<Self>) -> Vec<usize> {
        let Carga::Lista(juegos) = &self.juegos else { return Vec::new() };
        let buscado = self.busqueda.read(cx).texto().trim().to_lowercase();
        juegos.iter().enumerate().filter(|(_, j)| j.nombre.to_lowercase().contains(&buscado)).map(|(n, _)| n).collect()
    }

    fn lista(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let tema = Tema::actual(cx);
        let visibles = self.visibles(cx);
        let cuerpo: AnyElement = if visibles.is_empty() {
            centrado(Texto::cuerpo("No hay juegos que coincidan.", tema.texto_fuerte))
        } else {
            uniform_list(
                "juegos-steam",
                visibles.len(),
                cx.processor(move |d: &mut Self, rango: std::ops::Range<usize>, _, cx| {
                    let tema = Tema::actual(cx);
                    let Carga::Lista(juegos) = &d.juegos else { return Vec::new() };
                    let juegos = juegos.clone();
                    rango.filter_map(|n| visibles.get(n).and_then(|&j| juegos.get(j))).map(|j| fila(j, &tema, cx)).collect()
                }),
            )
            .size_full()
            .into_any_element()
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(marco::con_etiqueta(&tema, &self.busqueda, Some(i::SEARCH), window, cx))
            .child(div().h(px(12.0)).flex_none())
            .child(div().flex_1().min_h_0().child(cuerpo))
            .into_any_element()
    }
}

fn centrado(contenido: impl IntoElement) -> AnyElement {
    div().size_full().flex().items_center().justify_center().child(contenido).into_any_element()
}

/// `ListTile` de dos líneas con la flecha al final.
fn fila(juego: &Juego, tema: &Tema, cx: &mut Context<JuegosSteam>) -> gpui_kit::Stateful<Div> {
    let app = juego.app;
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(juego.nombre.clone(), tema.texto_fuerte).tam(16.0).una_linea())
        .child(Texto::new(juego.horas(), tema.m3_variante).tam(14.0).una_linea());
    div()
        .id(SharedString::from(format!("juego-steam-{app}")))
        .w_full()
        .h(px(72.0))
        .px(px(16.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(|s| s.bg(tema.velo_raton()))
        .child(textos)
        .child(div().w(px(16.0)))
        .child(Icono::new(i::CHEVRON_RIGHT, tema.m3_variante))
        .on_click(cx.listener(move |d, _, _, cx| d.elegir(app, false, cx)))
}

/// Resumen, barra y logros del juego elegido.
fn logros(app: u64, datos: &Logros, tema: &Tema, cx: &mut Context<JuegosSteam>) -> AnyElement {
    let cifras = div()
        .flex()
        .items_baseline()
        .child(Texto::new(datos.desbloqueados.to_string(), tema.texto_fuerte).tam(26.0).peso(800))
        .child(Texto::new(format!(" de {} logros", datos.total), tema.texto_fuerte).tam(16.0).peso(600));
    let detalle = datos.porcentaje.map_or(String::new(), |p| format!("{} % completado", decimal(p)));
    let actualizar =
        boton::de_icono("actualizar-logros-ajustes", i::REFRESH_ROUNDED, tema.m3_variante).on_click(cx.listener(move |d, _, _, cx| d.elegir(app, true, cx)));
    let resumen = div()
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().flex().flex_col().child(cifras).child(div().h(px(2.0))).child(Texto::new(detalle, tema.m3_variante).tam(13.0)))
        .child(actualizar);
    let barra = barra_logros(datos, tema);
    let mut lista: Vec<&Logro> = datos.lista.iter().collect();
    ordenar(&mut lista);
    let cuerpo = if datos.total == 0 {
        centrado(Texto::cuerpo("Este juego no tiene logros en Steam.", tema.texto_fuerte))
    } else {
        let filas = lista.chunks(2).map(|par| div().flex().gap(px(10.0)).children(par.iter().map(|l| div().flex_1().min_w_0().child(tarjeta_logro(l, tema)))));
        div().id("logros-ajustes").size_full().overflow_y_scroll().child(div().flex().flex_col().gap(px(10.0)).children(filas)).into_any_element()
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(resumen)
        .child(div().h(px(10.0)).flex_none())
        .child(barra)
        .child(div().h(px(14.0)).flex_none())
        .child(div().flex_1().min_h_0().child(cuerpo))
        .into_any_element()
}

impl Render for JuegosSteam {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let espera = || centrado(girando(36.0, 4.0, tema.m3_primario));
        let contenido = match (&self.logros, &self.juegos) {
            (Some((_, Carga::Cargando)), _) | (None, Carga::Cargando) => espera(),
            (Some((_, Carga::Fallo(e))), _) | (None, Carga::Fallo(e)) => centrado(div().p(px(24.0)).child(Texto::cuerpo(e.clone(), tema.texto_fuerte))),
            (Some((app, Carga::Lista(datos))), _) => logros(*app, datos, &tema, cx),
            (None, Carga::Lista(_)) => self.lista(window, cx),
        };
        let cerrar = boton::de_icono("cerrar-juegos-steam", i::CLOSE, tema.m3_icono).on_click(cx.listener(|_, _, _, cx| cx.emit(Cerrar)));
        let cabecera =
            div().flex().items_center().child(div().flex_1().child(Texto::new("Steam", tema.texto_fuerte).tam(22.0).peso(700).una_linea())).child(cerrar);
        let panel = div()
            .size_full()
            .p(px(24.0))
            .flex()
            .flex_col()
            .child(cabecera)
            .child(div().h(px(12.0)).flex_none())
            .child(div().flex_1().min_h_0().child(contenido));
        let yo = cx.weak_entity();
        let al_cerrar: dialogo::Accion = Rc::new(move |_, cx| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        });
        dialogo::libre("juegos-steam", (760.0, 620.0), panel, (al_cerrar, 10)).dibujar(window, cx)
    }
}
