//! Textos con la tipografía de Flutter.
//!
//! GPUI no tiene espaciado entre letras ni reparte la altura de línea como
//! Flutter, así que `Texto` usa su propio elemento (`elemento.rs`): mide los
//! glifos con GPUI, suma el espaciado, corta en líneas (`maquetar.rs`) y
//! coloca la línea base igual que Flutter.
//!
//! Por defecto un `Texto` hereda `bodyMedium` (15 px, altura 1,5 y 0,25 de
//! espaciado), como cualquier `Text` de Flutter con un `TextStyle` suelto.

pub(crate) mod elemento;
pub(crate) mod forma;
pub(crate) mod maquetar;
mod seleccion;

use gpui_kit::{prelude::*, App, FontWeight, Rgba, SharedString, Window};

use crate::campo::marcas::Tramo;
use crate::fuentes;
use elemento::ElementoTexto;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alineacion {
    Inicio,
    Centro,
    Fin,
}

#[derive(IntoElement, Clone)]
pub struct Texto {
    contenido: SharedString,
    familia: &'static str,
    tam: f32,
    /// Multiplicador de altura (`height`); `None` es la altura natural de la fuente.
    alto: Option<f32>,
    espaciado: f32,
    peso: FontWeight,
    color: Rgba,
    una_linea: bool,
    lineas: Option<usize>,
    tachado: bool,
    subrayado: bool,
    cursiva: bool,
    tabular: bool,
    alineacion: Alineacion,
    tramos: Vec<Tramo>,
}

impl Texto {
    /// Texto de solo lectura que se puede seleccionar y copiar.
    pub fn seleccionable(self, id: impl Into<gpui_kit::ElementId>) -> impl IntoElement {
        seleccion::Seleccionable::new(id.into(), self)
    }

    pub fn new(contenido: impl Into<SharedString>, color: Rgba) -> Self {
        Self {
            contenido: contenido.into(),
            familia: fuentes::SANS_BASE,
            tam: 15.0,
            alto: Some(1.5),
            espaciado: 0.25,
            peso: FontWeight::NORMAL,
            color,
            una_linea: false,
            lineas: None,
            tachado: false,
            subrayado: false,
            cursiva: false,
            tabular: false,
            alineacion: Alineacion::Inicio,
            tramos: Vec::new(),
        }
    }

    pub fn tramos(mut self, tramos: Vec<Tramo>) -> Self {
        self.tramos = tramos;
        self
    }

    /// Tamaño de letra actual.
    pub fn tamano(&self) -> f32 {
        self.tam
    }

    pub fn tam(mut self, tam: f32) -> Self {
        self.tam = tam;
        self
    }

    /// Multiplicador de altura de línea (`height` en Flutter).
    pub fn alto(mut self, alto: f32) -> Self {
        self.alto = Some(alto);
        self
    }

    /// Altura natural de la fuente (estilos sin `height`).
    pub fn alto_natural(mut self) -> Self {
        self.alto = None;
        self
    }

    /// Espaciado entre letras en píxeles (`letterSpacing`).
    pub fn espaciado(mut self, espaciado: f32) -> Self {
        self.espaciado = espaciado;
        self
    }

    pub fn peso(mut self, peso: u16) -> Self {
        self.peso = FontWeight(f32::from(peso));
        self
    }

    pub fn color(mut self, color: Rgba) -> Self {
        self.color = color;
        self
    }

    pub fn familia(mut self, familia: &'static str) -> Self {
        self.familia = familia;
        self
    }

    /// Una sola línea cortada con puntos suspensivos.
    pub fn una_linea(mut self) -> Self {
        self.una_linea = true;
        self.lineas = Some(1);
        self
    }

    pub fn max_lineas(mut self, lineas: usize) -> Self {
        self.lineas = Some(lineas);
        self
    }

    /// Texto tachado (`TextDecoration.lineThrough`).
    pub fn tachado(mut self, tachado: bool) -> Self {
        self.tachado = tachado;
        self
    }

    /// Texto subrayado (`TextDecoration.underline`).
    pub fn subrayado(mut self) -> Self {
        self.subrayado = true;
        self
    }

    /// Cifras de ancho fijo (`FontFeature.tabularFigures()`).
    pub fn tabular(mut self) -> Self {
        self.tabular = true;
        self
    }

    pub fn cursiva(mut self) -> Self {
        self.cursiva = true;
        self
    }

    /// Alto que ocupa en `ancho` y si se corta por el máximo de líneas
    /// (`TextPainter.didExceedMaxLines`).
    pub fn medida(&self, ancho: f32, window: &mut Window) -> (f32, bool) {
        forma::medida(self, ancho, window)
    }

    /// Ancho que ocupa (la línea más larga), sin pasar de `maximo`.
    pub fn ancho(&self, maximo: Option<f32>, window: &mut Window) -> f32 {
        forma::ancho(self, maximo, window)
    }

    pub fn centrado(mut self) -> Self {
        self.alineacion = Alineacion::Centro;
        self
    }

    pub fn a_la_derecha(mut self) -> Self {
        self.alineacion = Alineacion::Fin;
        self
    }

    // Estilos del tema (`buildTodoTheme` mezclado con la geometría de
    // Material 2021, que pone el espaciado y la altura que falten).

    /// `bodyMedium`: 15 px, altura 1,5.
    pub fn cuerpo(contenido: impl Into<SharedString>, color: Rgba) -> Self {
        Self::new(contenido, color)
    }

    /// `bodySmall`: 13 px, altura 1,45, espaciado 0,4.
    pub fn pequeno(contenido: impl Into<SharedString>, color: Rgba) -> Self {
        Self::new(contenido, color).tam(13.0).alto(1.45).espaciado(0.4)
    }

    /// `titleMedium`: 17 px, peso 700, altura 1,5, espaciado 0,15.
    pub fn titulo_medio(contenido: impl Into<SharedString>, color: Rgba) -> Self {
        Self::new(contenido, color).familia(fuentes::SANS).tam(17.0).peso(700).espaciado(0.15)
    }

    /// `headlineMedium`: 26 px, peso 700, altura 36/28.
    pub fn titular(contenido: impl Into<SharedString>, color: Rgba) -> Self {
        Self::new(contenido, color).familia(fuentes::SANS).tam(26.0).peso(700).alto(36.0 / 28.0).espaciado(0.0)
    }

    /// `headlineSmall` de Material: 24 px, peso 400, altura 32/24. Como en
    /// Flutter (familia regular de Google Fonts), un peso mayor engorda el
    /// regular.
    pub fn titular_pequeno(contenido: impl Into<SharedString>, color: Rgba) -> Self {
        Self::new(contenido, color).tam(24.0).peso(400).alto(32.0 / 24.0).espaciado(0.0)
    }

    /// `titleLarge` de Material: 22 px, peso 400, altura 28/22 (un peso mayor
    /// engorda el regular, como en Flutter).
    pub fn titulo_grande(contenido: impl Into<SharedString>, color: Rgba) -> Self {
        Self::new(contenido, color).tam(22.0).peso(400).alto(28.0 / 22.0).espaciado(0.0)
    }

    /// `displaySmall`: Cormorant Garamond 48, altura 0,95.
    pub fn titulo_pagina(contenido: impl Into<SharedString>, color: Rgba) -> Self {
        Self::new(contenido, color).familia(fuentes::SERIF_TITULAR).tam(48.0).peso(700).alto(0.95).espaciado(0.0)
    }

    /// `labelLarge` (texto de los botones): 14 px, peso 500, espaciado 0,1.
    pub fn boton(contenido: impl Into<SharedString>, color: Rgba) -> Self {
        Self::new(contenido, color).tam(14.0).peso(500).alto(20.0 / 14.0).espaciado(0.1)
    }
}

impl RenderOnce for Texto {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ElementoTexto::new(self)
    }
}
