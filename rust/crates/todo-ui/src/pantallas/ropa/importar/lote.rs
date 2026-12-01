//! Tarjeta de un lote (`_ImportBatchCard`) y «Revisar metadatos»
//! (`_showEditImportItem`).

use gpui_kit::{div, prelude::*, px, AnyElement, App, AppContext, Context, Entity, Window};
use todo_aplicacion::ropa_cambios::separar_etiquetas;
use todo_dominio::ropa::{LoteImportacion, PrendaImportada};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::lista::Fila;
use todo_ui_kit::superficie::{borde_de_color, divisor};
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::Importar;

pub(super) struct Revision {
    lote: String,
    prenda: String,
    nombre: Entity<Campo>,
    categoria: Entity<Campo>,
    etiquetas: Entity<Campo>,
}

impl Importar {
    fn revisar(&mut self, lote: &str, p: &PrendaImportada, window: &mut Window, cx: &mut Context<Self>) {
        let tema = Tema::actual(cx);
        let mut campo = |texto: &str, etiqueta: &'static str| {
            let campo = cx.new(|cx| Campo::new(texto, Estilo::campo(&tema), window, cx).etiqueta(etiqueta));
            cx.subscribe(&campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
            campo
        };
        let nombre = campo(&p.nombre, "Nombre");
        let categoria = campo(&p.categoria, "Categoría");
        let etiquetas = campo(&p.etiquetas.join(", "), "Etiquetas");
        self.revision = Some(Revision { lote: lote.to_owned(), prenda: p.id.clone(), nombre, categoria, etiquetas });
        cx.notify();
    }

    fn cerrar_revision(&mut self, cx: &mut Context<Self>) {
        self.revision = None;
        cx.notify();
    }

    fn guardar_revision(&mut self, cx: &mut Context<Self>) {
        let Some(r) = self.revision.take() else { return };
        let (nombre, categoria) = (r.nombre.read(cx).texto().to_owned(), r.categoria.read(cx).texto().to_owned());
        let etiquetas = separar_etiquetas(r.etiquetas.read(cx).texto());
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.revisar_prenda_importada((&r.lote, &r.prenda), &nombre, &categoria, etiquetas)));
    }
}

/// Nombre y recuento, «Descartar» y «Aprobar lote», y una fila por prenda.
pub(super) fn tarjeta(m: &Importar, lote: &LoteImportacion, tema: &Tema, cx: &Context<Importar>) -> impl IntoElement {
    let errores = lote.prendas.iter().filter(|p| !p.errores.is_empty()).count();
    let duplicadas = lote.prendas.iter().filter(|p| p.duplicada.is_some()).count();
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::titulo_grande(lote.nombre.clone(), tema.texto_fuerte))
        .child(Texto::cuerpo(format!("{} prendas · {errores} con errores · {duplicadas} duplicadas", lote.prendas.len()), tema.texto_fuerte));
    let id = lote.id.clone();
    let descartar = boton::texto(format!("descartar-{}", lote.id), "Descartar", tema).on_click(cx.listener(move |m, _, _, cx| m.descartar(&id, cx)));
    let tinta = if tema.oscuro { tema.m3_sobre_primario } else { argb(0xFFFF_FFFF) };
    let id = lote.id.clone();
    let bloqueado = errores > 0 || m.ocupado;
    let aprobar = boton::relleno_de_color(format!("aprobar-{}", lote.id), "Aprobar lote", tema.acento, tinta)
        .when(bloqueado, |b| b.opacity(0.38).cursor_default())
        .when(!bloqueado, |b| b.on_click(cx.listener(move |m, _, _, cx| m.aprobar(&id, cx))));
    let arriba = div().flex().items_center().child(textos).child(descartar).child(div().w(px(8.0))).child(aprobar);
    let filas = lote.prendas.iter().map(|p| fila(&lote.id, p, tema, cx));
    div()
        .relative()
        .rounded(px(18.0))
        .bg(tema.panel)
        .p(px(16.0))
        .flex()
        .flex_col()
        .child(arriba)
        .child(div().py(px(11.5)).child(divisor(tema)))
        .children(filas)
        .child(borde_de_color(tema.borde_panel, 18.0))
}

fn fila(lote: &str, p: &PrendaImportada, tema: &Tema, cx: &Context<Importar>) -> impl IntoElement {
    let icono = if !p.errores.is_empty() {
        i::ERROR_OUTLINE_ROUNDED
    } else if p.duplicada.is_some() {
        i::COPY_ROUNDED
    } else {
        i::CHECK_CIRCLE_OUTLINE_ROUNDED
    };
    let mut subtitulo = p.categoria.clone();
    if !p.errores.is_empty() {
        subtitulo.push_str(&format!(" · {}", p.errores.join(" ")));
    }
    if p.duplicada.is_some() {
        subtitulo.push_str(" · Duplicado exacto");
    }
    let (lote, prenda) = (lote.to_owned(), p.clone());
    let editar = boton::de_icono(format!("revisar-{}-{}", lote, p.id), i::EDIT_OUTLINED, tema.m3_variante)
        .on_click(cx.listener(move |m, _, window, cx| m.revisar(&lote, &prenda, window, cx)));
    Fila::new(p.nombre.clone()).subtitulo(subtitulo).inicio(Icono::new(icono, tema.m3_variante)).fin(editar).sin_margen().dibujar(tema)
}

/// «Revisar metadatos»: nombre, categoría y etiquetas separadas por comas.
pub(super) fn revision(m: &Importar, tema: &Tema, window: &mut Window, cx: &mut Context<Importar>) -> Option<AnyElement> {
    let r = m.revision.as_ref()?;
    let contenido = div()
        .w(px(420.0))
        .flex()
        .flex_col()
        .child(marco::con_etiqueta(tema, &r.nombre, None, window, cx))
        .child(div().h(px(8.0)))
        .child(marco::con_etiqueta(tema, &r.categoria, None, window, cx))
        .child(div().h(px(8.0)))
        .child(marco::con_etiqueta(tema, &r.etiquetas, None, window, cx));
    let yo = cx.weak_entity();
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |m, cx| m.cerrar_revision(cx));
    };
    let cancelar = boton::texto("cancelar-revision", "Cancelar", tema).on_click(cx.listener(|m, _, _, cx| m.cerrar_revision(cx)));
    let tinta = if tema.oscuro { tema.m3_sobre_primario } else { argb(0xFFFF_FFFF) };
    let guardar = boton::relleno_de_color("guardar-revision", "Guardar", tema.acento, tinta).on_click(cx.listener(|m, _, _, cx| m.guardar_revision(cx)));
    Some(Dialogo::new("Revisar metadatos", contenido, cerrar).prioridad(20).accion(cancelar).accion(guardar).into_any_element())
}
