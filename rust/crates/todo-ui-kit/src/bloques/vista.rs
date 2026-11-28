//! Dibujo del editor: cada bloque con su marca a la izquierda (viñeta,
//! número, casilla o barra de cita), las imágenes y los divisores.

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, MouseButton, Window};

use super::editor::{EditorBloques, Modo};
use super::markdown::Tipo;
use crate::campo::{Abajo, Arriba, Estilo, Intro};
use crate::icono::Icono;
use crate::iconos as i;
use crate::tema::{argb, con_alfa};
use crate::texto::Texto;
use crate::{fuentes, Tema};

/// Ancho de la columna de la marca (`minWidth: 26` más 4 de margen).
const SANGRIA: f32 = 30.0;
/// `Colors.grey` (pista y divisor).
const GRIS: u32 = 0xFF9E_9E9E;

/// Letra de un bloque según su tipo (`EditorStyle.desktop` de las notas).
pub(super) fn estilo(tipo: &Tipo, modo: Modo, cx: &App) -> Estilo {
    let tema = Tema::actual(cx);
    let (tam, alto) = match modo {
        Modo::Directo => (17.0, 1.55),
        Modo::Compacto => (16.0, 1.15),
    };
    let mut e =
        Estilo { familia: fuentes::SANS_BASE, tam, alto, espaciado: 0.0, peso: 400, peso_negrita: 800, color: tema.texto_fuerte, ..Estilo::campo(&tema) };
    e.pista = argb(GRIS);
    e.cursor = tema.acento;
    e.seleccion = con_alfa(tema.acento, 0.3);
    match tipo {
        // `fontSizes.elementAtOrNull(level)`: el nivel 1 sale con 28.
        Tipo::Titulo(n) => {
            e.tam = [28.0, 24.0, 18.0][usize::from((*n).clamp(1, 3)) - 1];
            e.peso = 700;
        }
        Tipo::Tarea(true) => {
            e.color = argb(0xFFBD_BDBD);
            e.tachado = true;
        }
        _ => {}
    }
    e
}

impl EditorBloques {
    fn pista_de(&self, i: usize, tipo: &Tipo, vacio: bool, enfocado: bool) -> String {
        if !vacio {
            return String::new();
        }
        match tipo {
            Tipo::Tarea(_) => "Tarea".to_owned(),
            _ if !enfocado || i != self.activo => String::new(),
            Tipo::Parrafo => self.pista.clone(),
            Tipo::Titulo(n) => format!("Título {n}"),
            Tipo::Vineta | Tipo::Numerada(_) => "Lista".to_owned(),
            Tipo::Cita => "Cita".to_owned(),
            Tipo::Imagen(_) | Tipo::Divisor => String::new(),
        }
    }

    /// Ajusta estilo (por si cambió el tema) y pista de cada campo.
    fn ajustar(&mut self, window: &Window, cx: &mut Context<Self>) {
        for n in 0..self.bloques.len() {
            let tipo = self.bloques[n].tipo.clone();
            let estilo = estilo(&tipo, self.modo, cx);
            let campo = self.bloques[n].campo.clone();
            let (vacio, enfocado) = {
                let c = campo.read(cx);
                (c.texto().is_empty(), c.enfocado(window))
            };
            if enfocado {
                self.activo = n;
            }
            let pista = self.pista_de(n, &tipo, vacio, enfocado);
            campo.update(cx, |c, _| c.fijar_aspecto(estilo, &pista));
        }
    }

    fn bloque(&self, n: usize, numero: u32, tema: &Tema, cx: &mut Context<Self>) -> AnyElement {
        let v = &self.bloques[n];
        let relleno = if matches!(v.tipo, Tipo::Parrafo | Tipo::Vineta | Tipo::Numerada(_)) { 0.0 } else { 4.0 };
        let cuerpo = match &v.tipo {
            Tipo::Imagen(fuente) => super::imagen::bloque(fuente, tema),
            Tipo::Divisor => div().h(px(10.0)).flex().items_center().child(div().w_full().h(px(1.0)).bg(argb(GRIS))).into_any_element(),
            tipo => {
                let estilo = v.campo.read(cx).estilo();
                let marca = marca(tipo, (n, numero), &estilo, tema, cx);
                let fila = div().flex().w_full();
                let fila = if *tipo == Tipo::Cita { fila.items_stretch() } else { fila.items_start() };
                fila.children(marca).child(div().flex_1().min_w_0().child(v.campo.clone())).into_any_element()
            }
        };
        let sangria = if matches!(v.tipo, Tipo::Parrafo | Tipo::Titulo(_)) { 0.0 } else { SANGRIA };
        div().relative().w_full().py(px(relleno)).child(cuerpo).children(self.menu_barra(n, sangria, cx)).into_any_element()
    }
}

/// Alto de la primera línea sin el interlineado recortado.
fn alto_primera(estilo: &Estilo) -> f32 {
    let linea = (estilo.alto * estilo.tam).round_ties_even();
    linea.min(estilo.tam * 1.26).max(22.0)
}

/// Viñeta, número, casilla o raya de cita del bloque `n` (con su número de lista).
fn marca(tipo: &Tipo, (n, numero): (usize, u32), estilo: &Estilo, tema: &Tema, cx: &mut Context<EditorBloques>) -> Option<AnyElement> {
    let alto = alto_primera(estilo);
    let caja =
        |hijo: AnyElement| div().w(px(SANGRIA)).h(px(alto)).pr(px(4.0)).flex_none().flex().items_center().justify_center().child(hijo).into_any_element();
    Some(match tipo {
        Tipo::Vineta => {
            let lado = (estilo.tam * 0.36).round();
            caja(div().size(px(lado)).rounded_full().bg(estilo.color).into_any_element())
        }
        Tipo::Numerada(_) => caja(Texto::new(format!("{numero}."), estilo.color).tam(estilo.tam).alto_natural().into_any_element()),
        Tipo::Tarea(hecha) => {
            let icono = if *hecha { i::CHECK_BOX } else { i::CHECK_BOX_OUTLINE_BLANK };
            let color = if *hecha { tema.acento } else { tema.texto_fuerte };
            let boton = div()
                .id(("casilla-bloque", n))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |e, _, _, cx| {
                        cx.stop_propagation();
                        e.alternar_tarea(n, cx);
                    }),
                )
                .child(Icono::new(icono, color).tam(20.0));
            caja(boton.into_any_element())
        }
        Tipo::Cita => div().w(px(SANGRIA)).pr(px(22.0)).flex_none().child(div().w(px(4.0)).h_full().bg(argb(0xFF00_BCF0))).into_any_element(),
        _ => return None,
    })
}

impl Render for EditorBloques {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        self.ajustar(window, cx);
        let numeros = self.numeros();
        let relleno = if self.modo == Modo::Compacto { 18.0 } else { 0.0 };
        let mut columna = div().flex().flex_col().w_full().min_h_full().p(px(relleno));
        for (n, numero) in numeros.into_iter().enumerate() {
            columna = columna.child(self.bloque(n, numero, &tema, cx));
        }
        let debajo = div()
            .id("debajo-de-los-bloques")
            .flex_grow(1.0)
            .min_h(px(24.0))
            .cursor_text()
            .on_mouse_down(MouseButton::Left, cx.listener(|e, _, w, cx| e.enfocar_final(w, cx)));
        div()
            .id("editor-bloques")
            .size_full()
            .overflow_y_scroll()
            .capture_action(cx.listener(|e: &mut Self, _: &Arriba, _, cx| {
                if e.barra.is_some() {
                    cx.stop_propagation();
                    e.mover_barra(-1, cx);
                }
            }))
            .capture_action(cx.listener(|e: &mut Self, _: &Abajo, _, cx| {
                if e.barra.is_some() {
                    cx.stop_propagation();
                    e.mover_barra(1, cx);
                }
            }))
            .capture_action(cx.listener(|e: &mut Self, _: &Intro, w, cx| {
                if e.barra.is_some() {
                    cx.stop_propagation();
                    e.elegir_barra(None, w, cx);
                }
            }))
            .child(columna.child(debajo))
    }
}
