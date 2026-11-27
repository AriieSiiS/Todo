//! Modo de escribir la fecha (`InputDatePickerFormField` en español).
//!
//! Medido en la captura de Flutter: formulario de 108 de alto con 24 a los
//! lados y el campo centrado, etiqueta flotante «Introduce una fecha» y el
//! texto entero elegido al entrar. Formato `d/M/aaaa`.

use chrono::{Datelike, NaiveDate};
use gpui_kit::{div, prelude::*, px, Context, Div, Entity, Focusable, Window};

use super::{primero_de_mes, SelectorFecha};
use crate::campo::{Campo, Estilo, EventoCampo};
use crate::texto::Texto;
use crate::{marco, Tema};

/// `_inputFormLandscapeHeight`.
const ALTO_FORMULARIO: f32 = 108.0;
const FORMATO_NO_VALIDO: &str = "Formato no válido.";
const FUERA_DE_PERIODO: &str = "Fuera del periodo válido.";

/// `formatCompactDate` en español: «27/11/2026», «1/2/2026».
pub(super) fn formatear(fecha: NaiveDate) -> String {
    format!("{}/{}/{}", fecha.day(), fecha.month(), fecha.year())
}

/// `parseCompactDate`: día, mes y año separados por «/».
pub(super) fn leer(texto: &str) -> Option<NaiveDate> {
    let partes: Vec<&str> = texto.trim().split('/').collect();
    if partes.len() != 3 || partes.iter().any(|p| p.is_empty() || !p.chars().all(|c| c.is_ascii_digit())) {
        return None;
    }
    let dia = partes[0].parse().ok()?;
    let mes = partes[1].parse().ok()?;
    let ano = partes[2].parse().ok()?;
    NaiveDate::from_ymd_opt(ano, mes, dia)
}

impl SelectorFecha {
    pub(super) fn a_escribir(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tema = Tema::actual(cx);
        let texto = formatear(self.elegida);
        let campo = cx.new(|cx| {
            let mut c = Campo::new(texto, Estilo::campo(&tema), window, cx).pista("dd/mm/aaaa");
            c.elegir_todo(cx);
            c
        });
        cx.subscribe(&campo, |s, _, _: &EventoCampo, cx| s.al_escribir(cx)).detach();
        let foco = campo.read(cx).focus_handle(cx);
        window.focus(&foco, cx);
        self.escribir = Some(campo);
        self.anos = false;
        cx.notify();
    }

    /// Vuelve al calendario con la última fecha válida escrita.
    pub(super) fn a_calendario(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.escribir = None;
        self.error = None;
        self.validar_siempre = false;
        self.mes = primero_de_mes(self.elegida);
        window.focus(&self.foco, cx);
        cx.notify();
    }

    /// `_validateDate`.
    pub(super) fn validar(&self, cx: &gpui_kit::App) -> Option<&'static str> {
        let campo = self.escribir.as_ref()?;
        match leer(campo.read(cx).texto()) {
            None => Some(FORMATO_NO_VALIDO),
            Some(fecha) if fecha < self.primera || fecha > self.ultima => Some(FUERA_DE_PERIODO),
            Some(_) => None,
        }
    }

    /// `_handleChanged`: una fecha válida cambia la cabecera al momento.
    fn al_escribir(&mut self, cx: &mut Context<Self>) {
        if let Some(fecha) = self.escribir.as_ref().and_then(|c| leer(c.read(cx).texto())) {
            if fecha >= self.primera && fecha <= self.ultima {
                self.elegida = fecha;
            }
        }
        if self.validar_siempre {
            self.error = self.validar(cx);
        }
        cx.notify();
    }
}

/// El campo con su etiqueta sobre el borde y el error debajo.
pub(super) fn formulario(s: &SelectorFecha, campo: &Entity<Campo>, tema: &Tema, window: &Window, cx: &mut Context<SelectorFecha>) -> Div {
    let enfocado = campo.read(cx).enfocado(window);
    let color_etiqueta = match (s.error.is_some(), enfocado) {
        (true, _) => tema.peligro,
        (false, true) => tema.m3_primario,
        (false, false) => tema.m3_variante,
    };
    let mut caja = marco::campo(tema, enfocado, None, campo.clone(), None);
    if s.error.is_some() {
        caja = caja.child(div().absolute().top_0().left_0().size_full().rounded(px(marco::RADIO)).border_1().border_color(tema.peligro));
    }
    // El hueco del borde deja ver el relleno del campo bajo la etiqueta.
    let hueco_borde = div().absolute().left_0().right_0().top(px(9.0)).h(px(1.5)).bg(tema.panel);
    let etiqueta = div()
        .absolute()
        .top(px(-9.0))
        .left(px(12.0))
        .px(px(4.0))
        .child(hueco_borde)
        .child(Texto::new("Introduce una fecha", color_etiqueta).tam(12.0).alto(1.5).espaciado(0.4).una_linea());
    let mut columna = div().flex().flex_col().child(div().relative().child(caja).child(etiqueta));
    if let Some(error) = s.error {
        columna = columna.child(div().pt(px(4.0)).px(px(16.0)).child(Texto::new(error, tema.peligro).tam(12.0).alto(1.33).espaciado(0.4)));
    }
    div().h(px(ALTO_FORMULARIO)).flex_none().px(px(24.0)).flex().flex_col().justify_center().child(columna)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_y_escribe_fechas_cortas() {
        let d = NaiveDate::from_ymd_opt(2026, 2, 1).unwrap();
        assert_eq!(formatear(d), "1/2/2026");
        assert_eq!(leer("1/2/2026"), Some(d));
        assert_eq!(leer("01/02/2026"), Some(d));
        assert_eq!(leer("31/2/2026"), None);
        assert_eq!(leer("1-2-2026"), None);
        assert_eq!(leer("1/2/"), None);
    }
}
