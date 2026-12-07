//! Rejilla de portadas (`_LibraryAllCoverGrid`) y su tarjeta
//! (`_LibraryCoverGridCard`): portada con el tipo arriba a la izquierda,
//! nota, veces vista y 100 % de logros arriba a la derecha, la franja de
//! progreso abajo y, al pasar el ratón, el título, la saga y la fecha.

use gpui_kit::AnimationExt as _;
use gpui_kit::{div, linear_color_stop, linear_gradient, point, prelude::*, px, relative, AnyElement, BoxShadow, Context, Div, Rgba, SharedString};
use todo_aplicacion::biblioteca::progreso::{self, Chapas, Franja};
use todo_aplicacion::biblioteca::textos;
use todo_aplicacion::Espacio;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::EstadoBiblioteca;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::tema::{argb, con_alfa, hsla};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::Tema;

use super::{comun, PantallaBiblioteca};

const SEPARACION_FILAS: f32 = 24.0;
const SEPARACION_COLUMNAS: f32 = 20.0;
const PROPORCION: f32 = 0.66;
/// Margen (izquierda, arriba, derecha, abajo).
const MARGEN: [f32; 4] = [6.0, 6.0, 6.0, 16.0];
/// Lo que sube una portada al pasar el ratón.
const REALCE: f32 = 4.0;
const FONDO_CHAPA: u32 = 0xD920_2732;
const DORADO: u32 = 0xFFF7_D36B;
const BLANCO: Rgba = argb(0xFFFF_FFFF);

/// Columnas y tamaño de cada portada para el hueco disponible.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reparto {
    pub columnas: usize,
    pub ancho: f32,
    pub alto: f32,
}

/// `SliverGridDelegateWithMaxCrossAxisExtent` con las medidas de Flutter. En
/// Propósitos, si las filas casi caben (92 %), se encogen para que quepan.
pub fn repartir(ancho_total: f32, alto_total: f32, cuantas: usize, propositos: bool) -> Reparto {
    let maximo = match (ancho_total >= 980.0, ancho_total >= 720.0, propositos) {
        (true, _, true) => 260.0,
        (true, _, false) => 194.0,
        (false, true, true) => 228.0,
        (false, true, false) => 176.0,
        (false, false, true) => 200.0,
        (false, false, false) => 154.0,
    };
    let ancho_util = (ancho_total - MARGEN[0] - MARGEN[2]).max(0.0);
    let columnas = ((ancho_util / (maximo + SEPARACION_COLUMNAS)).ceil() as usize).max(1);
    let ancho = ((ancho_util - (columnas - 1) as f32 * SEPARACION_COLUMNAS) / columnas as f32).max(0.0);
    let normal = ancho / PROPORCION;
    let mut alto = normal;
    if propositos {
        let filas = cuantas.div_ceil(columnas).max(1);
        let disponible = (alto_total - MARGEN[1] - MARGEN[3] - (filas - 1) as f32 * SEPARACION_FILAS) / filas as f32;
        if disponible < normal && disponible >= normal * 0.92 {
            alto = disponible.floor();
        }
    }
    Reparto { columnas, ancho, alto }
}

pub fn rejilla(p: &PantallaBiblioteca, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let f = p.filtros(cx);
    let espacio = &p.datos.read(cx).espacio;
    let elementos = espacio.biblioteca_visible(&f, &|id| p.porcentaje_logros(id));
    let medida = p.medida_rejilla.capa_viva();
    if elementos.is_empty() {
        let texto = if f.tipo.is_none() || f.estado.is_none() { "No hay contenido para este filtro." } else { textos::vacio(f.estado) };
        let centro = div().size_full().flex().items_center().justify_center().child(Texto::cuerpo(texto, tema.texto_suave));
        return div().relative().size_full().child(medida).child(centro).into_any_element();
    }
    let tam = p.medida_rejilla.limites().size;
    let r = repartir(f32::from(tam.width), f32::from(tam.height), elementos.len(), f.propositos);
    let todos = &espacio.estado.biblioteca;
    let ids: std::rc::Rc<[String]> = elementos.iter().map(|e| e.id.clone()).collect();
    let tarjetas: Vec<AnyElement> = elementos
        .iter()
        .map(|e| {
            let datos = Tarjeta { e, logros: p.logros.get(&e.id).copied(), chapas: progreso::chapas(e, todos), ids: ids.clone(), sobre: p.sobre_portada(&e.id) };
            datos.dibujar(r, espacio, cx).into_any_element()
        })
        .collect();
    let mut columna = div().flex().flex_col().gap(px(SEPARACION_FILAS)).pl(px(MARGEN[0])).pt(px(MARGEN[1])).pr(px(MARGEN[2])).pb(px(MARGEN[3]));
    let mut resto = tarjetas.into_iter();
    loop {
        let fila: Vec<AnyElement> = resto.by_ref().take(r.columnas).collect();
        if fila.is_empty() {
            break;
        }
        columna = columna.child(div().flex().gap(px(SEPARACION_COLUMNAS)).children(fila));
    }
    // Absoluta: las tarjetas no ensanchan el hueco que se mide (si no, el
    // reparto del fotograma anterior podía empujar la página).
    let lista = div().id("rejilla-biblioteca").absolute().top_0().left_0().size_full().overflow_y_scroll().child(columna);
    div().relative().size_full().child(medida).child(lista).into_any_element()
}

/// Lo que necesita una tarjeta, ya calculado.
struct Tarjeta<'a> {
    e: &'a ElementoBiblioteca,
    logros: Option<(usize, usize)>,
    chapas: Option<Chapas>,
    /// La lista que se ve, para pasar de obra en la ficha.
    ids: std::rc::Rc<[String]>,
    /// `Some(true)`: bajo el ratón; `Some(false)`: acaba de soltarse.
    sobre: Option<bool>,
}

impl Tarjeta<'_> {
    fn todos_los_logros(&self) -> bool {
        self.e.tipo == todo_dominio::enumerados::TipoBiblioteca::Juego && self.logros.is_some_and(|(h, t)| t > 0 && h >= t)
    }

    fn dibujar(self, r: Reparto, espacio: &Espacio, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
        let e = self.e;
        let platino = self.todos_los_logros();
        let franja = progreso::franja(e, self.logros);
        let (borde, ancho_borde) = if platino { (argb(0xFFE8_F0FD), 2.0) } else { (comun::color_borde(espacio, e.estado), 4.0) };
        let avance = comun::color_borde(espacio, EstadoBiblioteca::EnCurso);
        let id = SharedString::from(format!("portada-{}", e.id));
        let tarjeta = div()
            .id(id)
            .group("portada")
            .relative()
            .flex_none()
            .w(px(r.ancho))
            .h(px(r.alto))
            .rounded(px(7.0))
            .bg(argb(0xFF18_202A))
            .cursor_pointer()
            .shadow(sombras(e.estado, platino, false))
            .hover(|s| s.shadow(sombras(e.estado, platino, true)))
            .child(div().absolute().inset_0().rounded(px(7.0)).overflow_hidden().child(comun::portada(e, 44.0, 7.0)))
            .child(velo())
            .children(chapas_derecha(e, platino))
            .child(rotulo(e, self.chapas.as_ref(), franja.is_some(), cx))
            .children(franja.map(|f| barra_progreso(f, avance)))
            .child(div().absolute().top(px(8.0)).left(px(8.0)).child(chapa_tipo(e)))
            .child(div().absolute().inset_0().rounded(px(7.0)).border(px(ancho_borde)).border_color(borde));
        let (id, ids) = (e.id.clone(), self.ids);
        let sobre = self.sobre;
        let clave = e.id.clone();
        let tarjeta = tarjeta
            .on_hover(cx.listener({
                let clave = clave.clone();
                move |p, entra: &bool, _, cx| p.poner_sobre(&clave, *entra, cx)
            }));
        let tarjeta = comun::con_menu(tarjeta, &e.id, cx).on_click(cx.listener(move |p, _, window, cx| p.abrir_ficha(&id, ids.clone(), window, cx)));
        match sobre {
            None => tarjeta.into_any_element(),
            Some(sube) => {
                let animacion = gpui_kit::Animation::new(std::time::Duration::from_millis(140)).with_easing(gpui_kit::ease_out_quint());
                tarjeta
                    .with_animation(SharedString::from(format!("realce-{clave}-{sube}")), animacion, move |d, t| {
                        let t = if sube { t } else { 1.0 - t };
                        d.top(px(-REALCE * t))
                    })
                    .into_any_element()
            }
        }
    }
}

fn sombra(color: u32, alfa: f32, (y, difuminado, extension): (f32, f32, f32)) -> BoxShadow {
    BoxShadow {
        color: hsla(con_alfa(argb(color), alfa)),
        offset: point(px(0.0), px(y)),
        blur_radius: px(difuminado),
        spread_radius: px(extension),
        inset: false,
    }
}

/// Brillo verde de completado (o azulado del 100 %) y sombra negra.
fn sombras(estado: EstadoBiblioteca, platino: bool, encima: bool) -> Vec<BoxShadow> {
    let mut lista = Vec::new();
    if platino {
        lista.push(sombra(0xFFB9_CDF0, 0.69, (0.0, 36.0, 0.0)));
    } else if estado == EstadoBiblioteca::Completado {
        lista.push(sombra(0xFF5F_7F49, 0.38, if encima { (0.0, 26.0, 2.0) } else { (0.0, 18.0, 1.0) }));
    }
    lista.push(if encima { sombra(0xFF00_0000, 0.26, (11.0, 22.0, 0.0)) } else { sombra(0xFF00_0000, 0.18, (8.0, 16.0, 0.0)) });
    lista
}

/// Degradado oscuro de abajo que aparece al pasar el ratón (paradas 0,42,
/// 0,72 y 1, hechas con dos tramos).
pub(super) fn velo() -> Div {
    let negro = |alfa: u32| argb(alfa << 24);
    let tramo = |desde: u32, hasta: u32, alto: f32| {
        div().w_full().h(relative(alto)).bg(linear_gradient(180.0, linear_color_stop(negro(desde), 0.0), linear_color_stop(negro(hasta), 1.0)))
    };
    div()
        .absolute()
        .inset_0()
        .rounded(px(7.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .opacity(0.0)
        .group_hover("portada", |s| s.opacity(1.0))
        .child(div().w_full().h(relative(0.42)))
        .child(tramo(0x00, 0x1A, 0.30))
        .child(tramo(0x1A, 0xB8, 0.28))
}

/// Chapa redonda oscura con borde blanco suave.
fn chapa_oscura(borde: Rgba) -> Div {
    div().relative().flex().items_center().bg(argb(FONDO_CHAPA)).rounded_full().child(div().absolute().inset_0().rounded_full().border_1().border_color(borde))
}

fn chapa_tipo(e: &ElementoBiblioteca) -> Div {
    chapa_oscura(con_alfa(BLANCO, 0.18)).size(px(28.0)).justify_center().child(Icono::new(comun::icono(e.tipo), comun::color(e.tipo)).tam(15.0))
}

/// 100 %, nota y veces vista, en columna y separadas 5.
fn chapas_derecha(e: &ElementoBiblioteca, platino: bool) -> Option<Div> {
    let veces = progreso::veces_vista(e);
    let mut lista: Vec<AnyElement> = Vec::new();
    if platino {
        let texto = Texto::new("100 %", argb(DORADO)).tam(11.0).peso(800).alto(1.0);
        let chapa = chapa_oscura(con_alfa(argb(DORADO), 0.85))
            .h(px(28.0))
            .px(px(8.0))
            .gap(px(5.0))
            .child(Icono::new(i::EMOJI_EVENTS_ROUNDED, argb(DORADO)).tam(16.0))
            .child(texto);
        lista.push(chapa.into_any_element());
    }
    if let Some(v) = e.valoracion {
        let texto = Texto::new(textos::valoracion(v), BLANCO).tam(11.0).peso(800);
        let chapa =
            chapa_oscura(con_alfa(BLANCO, 0.22)).px(px(8.0)).py(px(5.0)).gap(px(4.0)).child(Icono::new(i::STAR_ROUNDED, argb(DORADO)).tam(13.0)).child(texto);
        lista.push(chapa.into_any_element());
    }
    if veces > 1 {
        let verde = argb(0xFF60_7A4D);
        let chapa = div()
            .flex()
            .items_center()
            .gap(px(3.0))
            .px(px(8.0))
            .py(px(6.0))
            .rounded_full()
            .bg(argb(0xDDEF_F4E7))
            .shadow(vec![sombra(0xFF00_0000, 0.22, (4.0, 10.0, 0.0))])
            .child(Icono::new(i::REPLAY_ROUNDED, verde).tam(15.0))
            .child(Texto::new(format!("x{veces}"), verde).tam(11.0).peso(900));
        lista.push(chapa.into_any_element());
    }
    (!lista.is_empty()).then(|| div().absolute().top(px(8.0)).right(px(8.0)).flex().flex_col().items_end().gap(px(5.0)).children(lista))
}

/// Título, chapas de colección y fecha, que suben y aparecen con el ratón.
fn rotulo(e: &ElementoBiblioteca, chapas: Option<&Chapas>, con_franja: bool, cx: &Context<PantallaBiblioteca>) -> Div {
    let (abajo, abajo_encima) = if con_franja { (66.0, 78.0) } else { (8.0, 14.0) };
    let fecha = e
        .completado
        .as_ref()
        .filter(|_| e.estado == EstadoBiblioteca::Completado)
        .map(|f| div().pt(px(5.0)).child(Texto::new(textos::fecha(f), con_alfa(BLANCO, 0.70)).tam(12.0).peso(600)));
    div()
        .absolute()
        .left(px(12.0))
        .right(px(12.0))
        .bottom(px(abajo))
        .flex()
        .flex_col()
        .items_center()
        .opacity(0.0)
        .group_hover("portada", |s| s.opacity(1.0).bottom(px(abajo_encima)))
        .child(div().w_full().flex().justify_center().items_center().gap(px(5.0))
            .child(div().min_w_0().child(Texto::new(comun::titulo_obra(e).to_owned(), BLANCO).tam(13.0).peso(800).una_linea()))
            .children(comun::chapa_entrega(e, true, cx)))
        .children(chapas.map(|c| div().max_w_full().pt(px(6.0)).child(chapas_coleccion(e, c, cx))))
        .children(fecha)
}

/// Universo, saga y entrega en una fila si caben; saga y entrega juntas.
fn chapas_coleccion(e: &ElementoBiblioteca, c: &Chapas, cx: &Context<PantallaBiblioteca>) -> Div {
    let chapa = |texto: &str| comun::chapa_coleccion(texto, e.tipo, true, cx);
    let fila = div().flex().max_w_full().gap(px(5.0)).child(chapa(&c.saga)).children(c.entrega.as_deref().map(|n| chapa(n).flex_none()));
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .max_w_full()
        .gap_x(px(5.0))
        .gap_y(px(4.0))
        .children(c.universo.as_deref().map(|u| chapa(u).max_w_full()))
        .child(fila)
}

/// Franja degradada con el texto, el porcentaje y la barra.
pub(super) fn barra_progreso(franja: Franja, color: Rgba) -> Div {
    let porcentaje = franja.porcentaje().map(|n| div().pl(px(6.0)).flex_none().child(Texto::new(format!("{n} %"), argb(0xFFF3_C77A)).tam(12.0).peso(800)));
    let texto = div().flex_1().min_w_0().child(Texto::new(franja.texto.clone(), BLANCO).tam(12.0).peso(700).una_linea());
    let barra = franja.fraccion.map(|f| {
        let lleno = div().h_full().w(relative(f as f32)).bg(color);
        div().mt(px(6.0)).h(px(4.0)).w_full().rounded(px(3.0)).overflow_hidden().bg(con_alfa(BLANCO, 0.22)).child(lleno)
    });
    let fondo = linear_gradient(180.0, linear_color_stop(argb(0x0000_0000), 0.0), linear_color_stop(argb(0xE000_0000), 0.6));
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .rounded_b(px(7.0))
        .bg(fondo)
        .pt(px(26.0))
        .px(px(11.0))
        .pb(px(10.0))
        .flex()
        .flex_col()
        .child(div().flex().items_center().child(texto).children(porcentaje))
        .children(barra)
}

impl PantallaBiblioteca {
    pub(super) fn sobre_portada(&self, id: &str) -> Option<bool> {
        if self.sobre.0.as_deref() == Some(id) {
            Some(true)
        } else if self.sobre.1.as_deref() == Some(id) {
            Some(false)
        } else {
            None
        }
    }

    pub(super) fn poner_sobre(&mut self, id: &str, entra: bool, cx: &mut Context<Self>) {
        if entra {
            if self.sobre.0.as_deref() == Some(id) {
                return;
            }
            self.sobre = (Some(id.to_owned()), self.sobre.0.take());
        } else if self.sobre.0.as_deref() == Some(id) {
            self.sobre = (None, Some(id.to_owned()));
        } else {
            return;
        }
        cx.notify();
    }
}

/// Envuelve una portada para que suba con una animación corta mientras el
/// ratón está encima (`sobre` viene de `sobre_portada`).
pub(super) fn realzada(tarjeta: impl IntoElement, clave: &str, sobre: Option<bool>) -> AnyElement {
    let base = div().flex_none().relative().child(tarjeta);
    match sobre {
        None => base.into_any_element(),
        Some(sube) => {
            let animacion = gpui_kit::Animation::new(std::time::Duration::from_millis(140)).with_easing(gpui_kit::ease_out_quint());
            base.with_animation(SharedString::from(format!("realce-{clave}-{sube}")), animacion, move |d, t| {
                let t = if sube { t } else { 1.0 - t };
                d.top(px(-REALCE * t))
            })
            .into_any_element()
        }
    }
}
