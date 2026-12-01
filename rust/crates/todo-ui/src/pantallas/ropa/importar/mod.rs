//! «Importar ropa» (`_showWardrobeImports`): los lotes que prepara Codex.
//!
//! - `mod`: el diálogo, «Actualizar», «Importar lote desde carpeta»,
//!   aprobar y descartar.
//! - `lote`: la tarjeta de cada lote y «Revisar metadatos».

mod lote;

use gpui_kit::{div, prelude::*, px, App, Context, Entity, EventEmitter, PathPromptOptions, Window};
use todo_almacen::ropa_imagenes::Guardada;
use todo_almacen::{archivo, ropa_lotes, rutas};
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, dialogo, iconos as i, Tema};

use crate::datos::Datos;
use crate::editores::Cerrar;
use crate::pantallas::ropa::armario::aviso_vacio;
use crate::pantallas::ropa::rejilla::contorno_con_icono;

const ANCHO: f32 = 980.0;
const ALTO: f32 = 760.0;

pub struct Importar {
    datos: Entity<Datos>,
    revision: Option<lote::Revision>,
    /// Mientras se aprueba un lote (las imágenes se preparan aparte).
    ocupado: bool,
    aviso: Option<(String, u32)>,
}

impl EventEmitter<Cerrar> for Importar {}

impl Importar {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        Self { datos, revision: None, ocupado: false, aviso: None }
    }

    fn avisar(&mut self, texto: impl Into<String>, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |(_, n)| n + 1);
        self.aviso = Some((texto.into(), numero));
        cx.notify();
        cx.spawn(async move |yo, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = yo.update(cx, |m, cx| {
                if m.aviso.as_ref().is_some_and(|(_, n)| *n == numero) {
                    m.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// `reloadWardrobeImports`: vuelve a leer los lotes del archivo de datos.
    fn actualizar(&mut self, cx: &mut Context<Self>) {
        match archivo::leer(&rutas::archivo_estado()) {
            Ok(estado) => self.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.estado.importaciones = estado.importaciones)),
            Err(error) => self.avisar(error.to_string(), cx),
        }
    }

    /// `_importWardrobeDirectory`.
    fn importar_carpeta(&mut self, cx: &mut Context<Self>) {
        let existentes = self.datos.read(cx).espacio.estado.prendas.clone();
        cx.spawn(async move |yo, cx| {
            let opciones = PathPromptOptions { files: false, directories: true, multiple: false, prompt: Some("Seleccionar lote".into()) };
            let elegida = cx.update(|cx| cx.prompt_for_paths(opciones)).await.ok().and_then(Result::ok).flatten().and_then(|r| r.into_iter().next());
            let Some(carpeta) = elegida else { return };
            let resultado = cx.background_executor().spawn(async move { ropa_lotes::preparar_lote(&carpeta, &existentes) }).await;
            let _ = yo.update(cx, |m, cx| match resultado {
                Ok(lote) => {
                    m.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.anadir_lote(lote)));
                    m.avisar("Lote preparado para revisión.", cx);
                }
                Err(error) => m.avisar(format!("No se pudo importar el lote: {error}"), cx),
            });
        })
        .detach();
    }

    /// `_approveBatch`: guarda las imágenes y después crea las prendas.
    fn aprobar(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(lote) = self.datos.read(cx).espacio.lote(id).cloned() else { return };
        if self.ocupado {
            return;
        }
        self.ocupado = true;
        cx.notify();
        cx.spawn(async move |yo, cx| {
            let resultado = cx.background_executor().spawn({
                let lote = lote.clone();
                async move { ropa_lotes::aprobar_lote(&lote) }
            });
            let resultado = resultado.await;
            let _ = yo.update(cx, |m, cx| {
                m.ocupado = false;
                match resultado {
                    Ok(hechas) => {
                        let filas: Vec<_> = hechas.into_iter().map(|(p, Guardada { imagen, miniatura, sha })| (p, (imagen, miniatura, sha))).collect();
                        let mut cuenta = 0;
                        m.datos.update(cx, |d, cx| d.cambiar(cx, |e| cuenta = e.incorporar_lote(&lote.id, &filas)));
                        ropa_lotes::borrar_lote(&lote.id);
                        m.avisar(format!("Se añadieron {cuenta} prendas al armario."), cx);
                    }
                    Err(error) => m.avisar(format!("No se pudo aprobar el lote: {error}"), cx),
                }
            });
        })
        .detach();
    }

    /// `discardWardrobeImport`.
    fn descartar(&mut self, id: &str, cx: &mut Context<Self>) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.descartar_lote(id)));
        ropa_lotes::borrar_lote(id);
    }
}

impl Render for Importar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let contenido = div()
            .size_full()
            .bg(tema.panel)
            .rounded(px(28.0))
            .flex()
            .flex_col()
            .child(cabecera(&tema, cx))
            .child(divisor(&tema).bg(tema.borde_pagina))
            .child(cuerpo(self, &tema, cx));
        let yo = cx.weak_entity();
        let cerrar: dialogo::Accion = std::rc::Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        });
        div()
            .child(dialogo::libre("importar-ropa", (ANCHO, ALTO), contenido, (cerrar, 10)).dibujar(window, cx))
            .children(lote::revision(self, &tema, window, cx))
            .children(self.aviso.as_ref().map(|(t, _)| Aviso::new(t.clone())))
    }
}

fn cabecera(tema: &Tema, cx: &Context<Importar>) -> impl IntoElement {
    let textos = div()
        .flex_1()
        .flex()
        .flex_col()
        .child(Texto::titular("Importar ropa", tema.texto_fuerte))
        .child(div().h(px(5.0)))
        .child(Texto::cuerpo("Añade un lote desde una carpeta y revísalo antes de incorporarlo al armario.", tema.texto_suave));
    let cerrar = boton::de_icono("cerrar-importar", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|_, _, _, cx| cx.emit(Cerrar)));
    div().flex_none().flex().items_start().pt(px(22.0)).pl(px(26.0)).pr(px(18.0)).pb(px(18.0)).child(textos).child(cerrar)
}

/// `_WardrobeImportsTab`: los botones y los lotes pendientes.
fn cuerpo(m: &Importar, tema: &Tema, cx: &Context<Importar>) -> impl IntoElement {
    let actualizar = contorno_con_icono("actualizar-lotes", i::REFRESH_ROUNDED, "Actualizar", tema).on_click(cx.listener(|m, _, _, cx| m.actualizar(cx)));
    let carpeta = boton::relleno_con_icono("importar-carpeta", i::FOLDER_OPEN_ROUNDED, "Importar lote desde carpeta", tema)
        .on_click(cx.listener(|m, _, _, cx| m.importar_carpeta(cx)));
    let espacio = &m.datos.read(cx).espacio;
    let pendientes: Vec<_> = espacio.lotes_pendientes().collect();
    let lista = if pendientes.is_empty() {
        aviso_vacio(i::INVENTORY_2_OUTLINED, "No hay importaciones pendientes", "Cuando Codex prepare un lote, aparecerá aquí para revisarlo.", tema)
            .into_any_element()
    } else {
        let tarjetas = pendientes.into_iter().map(|l| lote::tarjeta(m, l, tema, cx));
        div().id("lotes").size_full().overflow_y_scroll().child(div().flex().flex_col().gap(px(12.0)).children(tarjetas)).into_any_element()
    };
    div()
        .flex_1()
        .min_h_0()
        .p(px(22.0))
        .flex()
        .flex_col()
        .child(div().flex().justify_end().child(actualizar).child(div().w(px(8.0))).child(carpeta))
        .child(div().h(px(12.0)).flex_none())
        .child(div().flex_1().min_h_0().child(lista))
}
