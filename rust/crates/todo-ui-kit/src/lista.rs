//! Fila de lista de Material 3 (`ListTile`) con la densidad compacta de
//! escritorio: 48 de alto con una línea y 64 con subtítulo, 16 a la
//! izquierda, 24 a la derecha y 16 entre el icono y el texto.

use gpui_kit::{div, prelude::*, px, AnyElement, Div, SharedString};

use crate::texto::Texto;
use crate::Tema;

pub struct Fila {
    titulo: SharedString,
    subtitulo: Option<SharedString>,
    inicio: Option<AnyElement>,
    fin: Option<AnyElement>,
    /// `contentPadding: EdgeInsets.zero`.
    sin_margen: bool,
}

impl Fila {
    pub fn new(titulo: impl Into<SharedString>) -> Self {
        Self { titulo: titulo.into(), subtitulo: None, inicio: None, fin: None, sin_margen: false }
    }

    pub fn subtitulo(mut self, texto: impl Into<SharedString>) -> Self {
        self.subtitulo = Some(texto.into());
        self
    }

    pub fn inicio(mut self, elemento: impl IntoElement) -> Self {
        self.inicio = Some(elemento.into_any_element());
        self
    }

    pub fn fin(mut self, elemento: impl IntoElement) -> Self {
        self.fin = Some(elemento.into_any_element());
        self
    }

    pub fn sin_margen(mut self) -> Self {
        self.sin_margen = true;
        self
    }

    pub fn dibujar(self, tema: &Tema) -> Div {
        let alto = if self.subtitulo.is_some() { 64.0 } else { 48.0 };
        let mut textos = div().flex_1().min_w_0().flex().flex_col().child(Texto::new(self.titulo, tema.m3_sobre_menu).tam(16.0));
        if let Some(s) = self.subtitulo {
            textos = textos.child(Texto::cuerpo(s, tema.m3_variante));
        }
        let mut fila = div().flex().items_center().min_h(px(alto)).py(px(8.0));
        if !self.sin_margen {
            fila = fila.pl(px(16.0)).pr(px(24.0));
        }
        if let Some(inicio) = self.inicio {
            fila = fila.child(div().flex_none().child(inicio)).child(div().w(px(16.0)).flex_none());
        }
        fila = fila.child(textos);
        if let Some(fin) = self.fin {
            fila = fila.child(div().w(px(16.0)).flex_none()).child(div().flex_none().child(fin));
        }
        fila
    }
}
