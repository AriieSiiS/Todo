//! Piezas comunes de Gastos: `_FinancePanel`, `_FinanceMetric`,
//! `_FinanceListRow`, las celdas de las tablas, `_SummaryHero`,
//! `_SummaryLine` y los círculos de icono.

use gpui_kit::{div, prelude::*, px, AnyElement, Div, Rgba, SharedString};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::sombra::sombras;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::Tema;

/// Borde de las filas y tarjetas pequeñas.
pub const BORDE_FILA: Rgba = argb(0xFFE7_D9C8);
/// Tinta de las tablas.
pub const TINTA_TABLA: Rgba = argb(0xFF20_1D19);
/// Color de reserva (`Color(0xFF70835D)`).
pub const VERDE: Rgba = argb(0xFF70_835D);
const RESALTE: Rgba = argb(0xFFFF_E6A3);

/// `_SettingsPanelCard`: panel con radio 26 y una sombra suave.
pub fn tarjeta(tema: &Tema) -> Div {
    div().bg(tema.panel).border_1().border_color(tema.borde_panel).rounded(px(26.0)).shadow(sombras(&[(0x0A00_0000, 12.0, 4.0)]))
}

/// `_FinancePanel`: icono en su cuadro, título, la acción a la derecha y
/// el contenido debajo.
pub fn panel(titulo: impl Into<SharedString>, icono: char, accion: Option<AnyElement>, contenido: impl IntoElement, tema: &Tema) -> Div {
    let cuadro = div()
        .size(px(36.0))
        .flex_none()
        .rounded(px(12.0))
        .bg(argb(0xFFE8_F0DE))
        .flex()
        .items_center()
        .justify_center()
        .child(Icono::new(icono, VERDE).tam(19.0));
    let cabecera = div()
        .flex()
        .items_center()
        .child(cuadro)
        .child(div().w(px(10.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::new(titulo, tema.texto_fuerte).tam(18.0).peso(800).alto_natural()))
        .children(accion);
    tarjeta(tema).w_full().pt(px(14.0)).px(px(16.0)).pb(px(16.0)).flex().flex_col().child(cabecera).child(div().h(px(14.0)).flex_none()).child(contenido)
}

/// `_FinanceMetric`: tarjeta de 220 con la etiqueta y el valor.
pub fn metrica(etiqueta: &str, valor: impl Into<SharedString>, tema: &Tema) -> Div {
    tarjeta(tema)
        .w(px(220.0))
        .flex_none()
        .p(px(18.0))
        .flex()
        .flex_col()
        .child(Texto::cuerpo(etiqueta.to_owned(), tema.texto_suave))
        .child(div().h(px(8.0)))
        .child(Texto::titular(valor, tema.texto_fuerte).tam(24.0).una_linea())
}

/// `CircleAvatar` con el color al 16 % y el icono en su color.
pub fn circulo(icono: Icono, color: Rgba, radio: f32) -> Div {
    div().size(px(radio * 2.0)).flex_none().rounded_full().bg(con_alfa(color, 0.16)).flex().items_center().justify_center().child(icono)
}

/// Caja de fila: panel, radio 16 y el borde claro.
pub fn caja_fila(tema: &Tema) -> Div {
    div().bg(tema.panel).rounded(px(16.0)).border_1().border_color(BORDE_FILA)
}

/// `_FinanceListRow`: círculo, título y subtítulo, y lo de la derecha.
pub fn fila(circulo: Div, titulo: &str, subtitulo: String, derecha: Vec<AnyElement>, tema: &Tema) -> Div {
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::cuerpo(titulo.to_owned(), tema.texto_fuerte).peso(800))
        .child(div().h(px(2.0)))
        .child(Texto::cuerpo(subtitulo, tema.texto_suave));
    caja_fila(tema).mb(px(10.0)).p(px(12.0)).flex().items_center().child(circulo).child(div().w(px(12.0)).flex_none()).child(textos).children(derecha)
}

/// `_SummaryHero`: el total grande sobre fondo crema.
pub fn heroe(valor: String, etiqueta: String, tema: &Tema) -> Div {
    div()
        .w_full()
        .p(px(16.0))
        .rounded(px(18.0))
        .bg(argb(0xFFF0_E7DA))
        .flex()
        .flex_col()
        .child(Texto::cuerpo(etiqueta, tema.texto_suave))
        .child(div().h(px(6.0)))
        .child(Texto::titular(valor, tema.texto_fuerte).tam(30.0).una_linea())
}

/// `_SummaryLine`: etiqueta apagada y valor en negrita.
pub fn linea(etiqueta: String, valor: String, tema: &Tema) -> Div {
    div()
        .pt(px(10.0))
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(Texto::cuerpo(etiqueta, tema.texto_suave)))
        .child(div().w(px(10.0)).flex_none())
        .child(Texto::cuerpo(valor, tema.texto_fuerte).peso(800).una_linea())
}

/// Celda de tabla (`_DashboardCell`).
#[derive(Clone)]
pub struct Celda {
    pub texto: String,
    pub alto: f32,
    pub fuerte: bool,
    pub resaltada: bool,
    pub izquierda: bool,
    pub tinta: Rgba,
}

impl Celda {
    pub fn new(texto: impl Into<String>) -> Self {
        Self { texto: texto.into(), alto: 42.0, fuerte: false, resaltada: false, izquierda: false, tinta: TINTA_TABLA }
    }

    pub fn alto(mut self, alto: f32) -> Self {
        self.alto = alto;
        self
    }

    pub fn fuerte(mut self, fuerte: bool) -> Self {
        self.fuerte = fuerte;
        self
    }

    pub fn resaltada(mut self, resaltada: bool) -> Self {
        self.resaltada = resaltada;
        self
    }

    pub fn izquierda(mut self) -> Self {
        self.izquierda = true;
        self
    }

    pub fn tinta(mut self, tinta: Rgba) -> Self {
        self.tinta = tinta;
        self
    }

    /// La celda en una columna de ese peso (`FlexColumnWidth`).
    pub fn dibujar(self, peso: f32) -> Div {
        let texto = Texto::new(self.texto, self.tinta).tam(14.0).peso(if self.fuerte { 800 } else { 500 }).alto_natural().espaciado(0.0).tabular().una_linea();
        let contenido = if self.resaltada {
            div().flex_none().min_w(px(34.0)).px(px(9.0)).py(px(4.0)).rounded(px(9.0)).bg(RESALTE).flex().justify_end().child(texto).into_any_element()
        } else {
            texto.into_any_element()
        };
        let caja = div().h(px(self.alto)).px(px(7.0)).py(px(5.0)).flex().items_center().min_w_0().overflow_hidden();
        let caja = if self.izquierda { caja.justify_start() } else { caja.justify_end() };
        columna(peso).child(caja.child(contenido))
    }
}

/// Columna de tabla que reparte el ancho según su peso (`FlexColumnWidth`).
pub fn columna(peso: f32) -> Div {
    div().flex_grow(peso).flex_shrink(1.0).flex_basis(px(0.0)).min_w_0()
}

/// `_DashboardCategoryCell`: icono de 18 en su color y el nombre.
pub fn celda_categoria(icono: Icono, nombre: &str, peso: f32) -> Div {
    let texto = Texto::new(nombre.to_owned(), TINTA_TABLA).tam(14.5).peso(800).alto_natural().espaciado(0.0).una_linea();
    columna(peso).child(
        div()
            .h(px(42.0))
            .px(px(10.0))
            .py(px(5.0))
            .flex()
            .items_center()
            .child(icono)
            .child(div().w(px(8.0)).flex_none())
            .child(div().flex_1().min_w_0().child(texto)),
    )
}

/// `_SoftChip`: píldora `panelAlt` con icono de 15 y el texto.
pub fn chip_suave(texto: String, icono: char, tema: &Tema) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .px(px(10.0))
        .py(px(7.0))
        .rounded_full()
        .bg(tema.panel_alt)
        .child(Icono::new(icono, tema.texto_suave).tam(15.0))
        .child(div().w(px(6.0)))
        .child(Texto::cuerpo(texto, tema.texto_fuerte).espaciado(0.0).una_linea())
}
