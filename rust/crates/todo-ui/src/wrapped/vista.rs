//! Dibujo del reproductor: tarjeta centrada con su fondo, barras de
//! progreso, controles a la derecha y aviso de vista previa.

use std::rc::Rc;

use gpui_kit::{deferred, div, prelude::*, px, AnyElement, Context, Div, MouseButton, MouseDownEvent, Render, SharedString, Window};
use todo_aplicacion::wrapped::modelo::PISTAS;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::iconos as i;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{dialogo, fuentes};

use super::descargas::Descarga;
use super::fondo::fondo;
use super::lienzo::{blanco, color, Lienzo, ALTO, ANCHO, BLANCO};
use super::reproductor::Reproductor;

/// Prioridad de Esc: por encima de todo lo de Biblioteca.
const PRIORIDAD: usize = 40;

fn texto(contenido: impl Into<SharedString>, tam: f32) -> Texto {
    Texto::new(contenido, BLANCO).familia(fuentes::SANS).tam(tam).peso(500).alto(1.3).espaciado(0.0)
}

impl Render for Reproductor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.avanzar_solo(cx) {
            window.request_animation_frame();
        }
        let ventana = window.viewport_size();
        let (w, h) = (f32::from(ventana.width), f32::from(ventana.height));
        let alto = (h - 72.0).clamp(320.0, 4000.0);
        let ancho = alto * ANCHO / ALTO;
        let yo = cx.entity().downgrade();
        let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
            let _ = yo.update(cx, |r, cx| r.cerrar(cx));
        });
        let capa = div()
            .id("wrapped")
            .track_focus(&self.foco)
            .on_key_down(cx.listener(Self::tecla))
            .w(px(w))
            .h(px(h))
            .relative()
            .bg(color(0xFF05_0508))
            .occlude()
            .child(dialogo::escape_de(PRIORIDAD, cerrar))
            .child(div().absolute().size_full().opacity(0.55).child(fondo(self.diapositiva().paleta, self.t(), self.semilla(), 0.0)))
            .child(div().absolute().size_full().flex().items_center().justify_center().child(self.tarjeta((ancho, alto), (w - ancho) / 2.0, window, cx)))
            .child(div().absolute().top_0().bottom_0().left(px((w + ancho) / 2.0 + 22.0)).flex().items_center().child(self.controles(cx)))
            .children(self.vista_previa.clone().map(|v| aviso_vista_previa(v, ((w - ancho) / 2.0 - 48.0).clamp(0.0, 280.0))))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(10.0))
                    .flex()
                    .justify_center()
                    .child(texto("Espacio: pausa · ← →: moverse · M: música · Esc: salir", 11.0).color(blanco(0.38))),
            )
            .children(self.aviso.clone().map(|a| self.barra_aviso(a, cx)))
            .children(self.tarea.as_ref().map(|t| super::descargas::panel(t, cx)));
        if self.tarea.as_ref().is_some_and(|t| t.avance <= 0.0) {
            window.request_animation_frame();
        }
        deferred(gpui_kit::anchored().position(gpui_kit::point(px(0.0), px(0.0))).child(capa)).with_priority(PRIORIDAD)
    }
}

impl Reproductor {
    fn diapositiva(&self) -> &super::diapositiva::Diapositiva {
        &self.diapositivas[self.indice]
    }

    fn semilla(&self) -> u32 {
        self.indice as u32 + 3
    }

    fn tarjeta(&self, (ancho, alto): (f32, f32), x0: f32, window: &mut Window, cx: &mut Context<Self>) -> gpui_kit::Stateful<Div> {
        let radio = ancho * 0.055;
        let l = Lienzo { k: ancho / ANCHO, t: self.t() };
        let d = self.diapositiva();
        let contenido = (d.construir)(&l, window, cx);
        let pulsar = cx.listener(move |r, e: &MouseDownEvent, _, cx| {
            if f32::from(e.position.x) < x0 + ancho * 0.3 {
                r.anterior(cx);
            } else {
                r.siguiente(cx);
            }
        });
        div()
            .id("tarjeta-wrapped")
            .relative()
            .w(px(ancho))
            .h(px(alto))
            .rounded(px(radio))
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, pulsar)
            .child(div().absolute().size_full().child(fondo(d.paleta, l.t, self.semilla(), radio)))
            .child(div().absolute().size_full().child(contenido))
            .child(self.barras())
            .children(self.terminado.then(|| self.otra_vez(cx)))
    }

    fn barras(&self) -> Div {
        let t = self.t();
        let barras = (0..self.diapositivas.len()).map(|n| {
            let lleno = if n < self.indice || self.terminado {
                1.0
            } else if n == self.indice {
                t
            } else {
                0.0
            };
            div()
                .flex_1()
                .h(px(3.0))
                .mx(px(1.5))
                .rounded(px(2.0))
                .bg(blanco(0.24))
                .child(div().h_full().w(gpui_kit::relative(lleno)).rounded(px(2.0)).bg(BLANCO))
        });
        div().absolute().top(px(10.0)).left(px(10.0)).right(px(10.0)).flex().children(barras)
    }

    fn otra_vez(&self, cx: &mut Context<Self>) -> Div {
        let boton = div()
            .id("ver-otra-vez")
            .h(px(40.0))
            .px(px(24.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .rounded_full()
            .bg(BLANCO)
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|r, _, _, cx| r.ir(0, cx)))
            .child(Icono::new(i::REPLAY_ROUNDED, color(0xFF00_0000)).tam(18.0))
            .child(texto("Ver otra vez", 14.0).peso(500).color(color(0xFF00_0000)));
        div().absolute().left_0().right_0().bottom(px(24.0)).flex().justify_center().child(boton)
    }

    fn controles(&self, cx: &mut Context<Self>) -> Div {
        let (icono, ayuda) = if self.terminado {
            (i::REPLAY_ROUNDED, "Ver otra vez")
        } else if self.pausado() {
            (i::PLAY_ARROW_ROUNDED, "Reanudar")
        } else {
            (i::PAUSE_ROUNDED, "Pausar")
        };
        let nota = if self.hay_musica && self.musica_activa { i::MUSIC_NOTE_ROUNDED } else { i::MUSIC_OFF_ROUNDED };
        let indice = self.indice;
        div()
            .flex()
            .flex_col()
            .child(control("pausa", icono, ayuda, cx.listener(|r, _, _, cx| r.alternar_pausa(cx))))
            .child(
                div()
                    .relative()
                    .child(control(
                        "musica",
                        nota,
                        "Música",
                        cx.listener(|r, _, _, cx| {
                            r.menu_musica = !r.menu_musica;
                            cx.notify();
                        }),
                    ))
                    .children(self.menu_musica.then(|| self.menu_pistas(cx))),
            )
            .child(div().h(px(10.0)))
            .child(control("imagen", i::DOWNLOAD_ROUNDED, "Descargar esta imagen", cx.listener(|r, _, _, cx| r.descargar(Descarga::Actual, cx))))
            .child(control("imagenes", i::COLLECTIONS_ROUNDED, "Descargar todas las imágenes", cx.listener(|r, _, _, cx| r.descargar(Descarga::Todas, cx))))
            .child(control(
                "video",
                i::MOVIE_CREATION_OUTLINED,
                "Descargar el vídeo entero con música",
                cx.listener(|r, _, _, cx| r.descargar(Descarga::Video, cx)),
            ))
            .child(div().h(px(10.0)))
            .child(control(
                "personalizar",
                i::TUNE_ROUNDED,
                "Personalizar",
                cx.listener(move |_, _, _, cx| cx.emit(super::reproductor::EventoReproductor::Personalizar(indice))),
            ))
            .child(div().h(px(10.0)))
            .child(control("cerrar", i::CLOSE_ROUNDED, "Cerrar", cx.listener(|r, _, _, cx| r.cerrar(cx))))
    }

    fn menu_pistas(&self, cx: &mut Context<Self>) -> AnyElement {
        let actual = self.pista_actual();
        let mut opciones: Vec<(String, String, Option<&'static str>)> = PISTAS.iter().map(|p| (p.id.to_owned(), p.nombre.to_owned(), Some(p.estilo))).collect();
        if actual == "propia" {
            opciones.push((self.valor_musica.clone().unwrap_or_default(), "Tu música".to_owned(), None));
        }
        opciones.push(("ninguna".to_owned(), "Sin música".to_owned(), None));
        let filas = opciones.into_iter().map(|(valor, titulo, sub)| {
            let marcada = valor == actual || (actual == "propia" && titulo == "Tu música");
            let elegir = valor.clone();
            div()
                .id(SharedString::from(format!("pista-{valor}")))
                .px(px(14.0))
                .py(px(9.0))
                .flex()
                .items_center()
                .gap(px(10.0))
                .cursor_pointer()
                .hover(|s| s.bg(blanco(0.06)))
                .on_click(cx.listener(move |r, _, _, cx| r.elegir_musica(elegir.clone(), cx)))
                .child(Icono::new(if marcada { i::RADIO_BUTTON_CHECKED_ROUNDED } else { i::RADIO_BUTTON_OFF_ROUNDED }, BLANCO).tam(18.0))
                .child(div().flex().flex_col().child(texto(titulo, 14.0).peso(700)).children(sub.map(|s| texto(s, 12.0).color(blanco(0.6)))))
        });
        let menu = div()
            .id("menu-pistas")
            .occlude()
            .absolute()
            .top(px(51.0))
            .left_0()
            .w(px(240.0))
            .py(px(8.0))
            .rounded(px(4.0))
            .bg(color(0xFF1B_1B26))
            .shadow(todo_ui_kit::sombra::elevacion_8())
            .children(filas);
        deferred(menu).with_priority(PRIORIDAD + 1).into_any_element()
    }

    fn barra_aviso(&self, texto_aviso: String, cx: &mut Context<Self>) -> Div {
        let cerrar = div().id("cerrar-aviso-wrapped").cursor_pointer().on_click(cx.listener(|r, _, _, cx| {
            r.aviso = None;
            cx.notify();
        }));
        // «Abrir carpeta» (`SnackBarAction`) cuando el aviso es de una descarga.
        let abrir = self.carpeta_aviso.clone().map(|carpeta| {
            div().id("abrir-carpeta-wrapped").cursor_pointer().child(texto("Abrir carpeta", 14.0).peso(600).color(color(0xFFD0_BCFF))).on_click(
                move |_, _, _| {
                    let _ = std::process::Command::new("explorer.exe").arg(&carpeta).spawn();
                },
            )
        });
        div().absolute().left_0().right_0().bottom(px(40.0)).flex().justify_center().child(
            div()
                .px(px(16.0))
                .py(px(12.0))
                .rounded(px(4.0))
                .bg(color(0xFF31_3033))
                .flex()
                .items_center()
                .gap(px(16.0))
                .child(texto(texto_aviso, 14.0))
                .children(abrir)
                .child(cerrar.child(Icono::new(i::CLOSE_ROUNDED, blanco(0.7)).tam(18.0))),
        )
    }
}

/// Botón redondo de 46 con su icono de 21.
fn control(
    id: &'static str,
    icono: char,
    _ayuda: &'static str,
    accion: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .my(px(5.0))
        .size(px(46.0))
        .rounded_full()
        .bg(blanco(0.09))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(blanco(0.16)))
        .on_click(accion)
        .child(Icono::new(icono, BLANCO).tam(21.0))
}

fn aviso_vista_previa(texto_aviso: String, ancho: f32) -> Div {
    div()
        .absolute()
        .left(px(24.0))
        .top(px(24.0))
        .w(px(ancho))
        .p(px(14.0))
        .rounded(px(16.0))
        .bg(blanco(0.07))
        .border_1()
        .border_color(blanco(0.12))
        .flex()
        .items_start()
        .child(Icono::new(i::HOURGLASS_TOP_ROUNDED, blanco(0.7)).tam(18.0))
        .child(div().w(px(10.0)).flex_none())
        .child(div().flex_1().min_w_0().child(texto(texto_aviso, 12.0).color(blanco(0.7))))
}
