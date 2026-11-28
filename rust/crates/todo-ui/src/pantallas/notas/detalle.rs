//! Ficha de la nota elegida (`_InboxNoteDetail`) con su editor directo
//! (`_InboxDirectNoteEditor`): guarda medio segundo después de escribir.

use std::time::Duration;

use chrono::NaiveDateTime;

use gpui_kit::{div, prelude::*, px, AnyElement, App, AppContext, Context, Entity, Subscription, Window};
use todo_aplicacion::notas::{editada, partes, texto_editada};
use todo_dominio::organizacion::{Categoria, Nota};
use todo_ui_kit::bloques::{EditorBloques, EventoEditor, Modo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::{divisor, superficie};
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::tarjeta::{self, boton_menu};
use super::{acciones::Confirmar, PantallaNotas};
use crate::datos::Datos;

const ESPERA: Duration = Duration::from_millis(500);

/// Editor directo de la nota que se ve.
pub struct Directo {
    pub id: String,
    pub editor: Entity<EditorBloques>,
    /// Cuerpo del que salió el editor (para ver si cambió por fuera).
    fuente: String,
    /// Hay cambios sin guardar.
    sucio: bool,
    version: u64,
    _aviso: Subscription,
}

/// Cuerpo de la nota `id`, sin espacios en los extremos.
fn cuerpo(datos: &Entity<Datos>, id: &str, cx: &App) -> Option<String> {
    let nota = datos.read(cx).espacio.nota(id)?;
    Some(partes(&nota.contenido).1.unwrap_or_default().trim().to_owned())
}

/// `_saveNow`: el cuerpo del editor a la nota.
fn guardar(datos: &Entity<Datos>, editor: &Entity<EditorBloques>, id: &str, cx: &mut App) {
    let md = editor.read(cx).markdown(cx);
    datos.update(cx, |d, cx| d.cambiar(cx, |e| e.cambiar_cuerpo_nota(id, &md)));
}

impl PantallaNotas {
    /// Crea el editor de la nota elegida o, si su cuerpo cambió por fuera
    /// (p. ej. desde el panel de edición), lo recarga (`didUpdateWidget`).
    pub(super) fn preparar_directo(&mut self, elegida: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        let mismo = self.directo.as_ref().is_some_and(|d| Some(d.id.as_str()) == elegida);
        if !mismo {
            self.guardar_directo(cx);
            self.directo = elegida.and_then(|id| self.nuevo_directo(id, window, cx));
            return;
        }
        let Some(d) = self.directo.as_mut() else { return };
        let Some(entrante) = cuerpo(&self.datos, &d.id, cx) else { return };
        if entrante == d.fuente {
            return;
        }
        d.fuente = entrante.clone();
        if d.editor.read(cx).markdown(cx).trim() != entrante {
            d.sucio = false;
            d.editor.update(cx, |e, cx| e.poner_markdown(&entrante, window, cx));
        }
    }

    fn nuevo_directo(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) -> Option<Directo> {
        let fuente = cuerpo(&self.datos, id, cx)?;
        let editor = cx.new(|cx| EditorBloques::new(&fuente, Modo::Directo, "Escribe aquí…", window, cx));
        let aviso = cx.subscribe_in(&editor, window, |p: &mut Self, _, ev: &EventoEditor, window, cx| match ev {
            EventoEditor::Cambio => p.programar_guardado(cx),
            EventoEditor::PedirImagen => p.pedir_imagen(window, cx),
        });
        Some(Directo { id: id.to_owned(), editor, fuente, sucio: false, version: 0, _aviso: aviso })
    }

    /// Guarda a los 500 ms del último cambio, aunque ya no se vea la pantalla.
    fn programar_guardado(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.directo.as_mut() else { return };
        d.sucio = true;
        d.version += 1;
        let (version, id, editor, datos) = (d.version, d.id.clone(), d.editor.clone(), self.datos.clone());
        cx.spawn(async move |p, cx| {
            cx.background_executor().timer(ESPERA).await;
            // Si la pantalla ya no está, se guarda igual; si está, solo si
            // este es el último cambio y sigue sin guardar.
            let toca = p.update(cx, |p, _| match p.directo.as_mut().filter(|d| d.id == id && d.version == version && d.sucio) {
                Some(d) => {
                    d.sucio = false;
                    true
                }
                None => false,
            });
            if toca.unwrap_or(true) {
                cx.update(|cx| guardar(&datos, &editor, &id, cx));
            }
        })
        .detach();
    }

    /// Guarda ya lo pendiente (al cambiar de nota).
    pub(super) fn guardar_directo(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.directo.as_mut().filter(|d| d.sucio) else { return };
        d.sucio = false;
        let (editor, id) = (d.editor.clone(), d.id.clone());
        guardar(&self.datos, &editor, &id, cx);
    }
}

fn vacia(tema: &Tema) -> AnyElement {
    let texto = Texto::cuerpo("Selecciona una nota para verla.", tema.texto_suave);
    superficie(tema).size_full().p(px(18.0)).flex().items_center().justify_center().child(texto).into_any_element()
}

pub fn ficha(p: &PantallaNotas, elegida: Option<&str>, tema: &Tema, cx: &Context<PantallaNotas>) -> AnyElement {
    let espacio = &p.datos.read(cx).espacio;
    let Some(nota) = elegida.and_then(|id| espacio.nota(id)) else { return vacia(tema) };
    let editor = p.directo.as_ref().filter(|d| d.id == nota.id).map(|d| d.editor.clone());
    superficie(tema)
        .size_full()
        .pt(px(24.0))
        .pb(px(22.0))
        .px(px(28.0))
        .flex()
        .flex_col()
        .child(arriba(nota, tema, cx))
        .child(div().h(px(4.0)).flex_none())
        .child(cabecera(nota, espacio.ahora(), tema))
        .child(div().h(px(14.0)).flex_none())
        .child(categorias(nota, &espacio.estado.categorias, tema, cx))
        .child(div().h(px(22.0)).flex_none())
        .child(divisor(tema))
        .child(div().h(px(22.0)).flex_none())
        .child(div().flex_1().min_h_0().children(editor))
        .child(div().h(px(18.0)).flex_none())
        .child(pie(&nota.id, tema, cx))
        .into_any_element()
}

/// «Nota» o «Nota fijada» con su icono y el menú «…».
fn arriba(nota: &Nota, tema: &Tema, cx: &Context<PantallaNotas>) -> impl IntoElement {
    let (icono, etiqueta, color_icono, color_texto) = if nota.fijada {
        (i::PUSH_PIN_ROUNDED, "Nota fijada", argb(0xFFC7_7B30), argb(0xFF9A_5C22))
    } else {
        (i::DESCRIPTION_OUTLINED, "Nota", argb(0xFF60_7A5A), argb(0xFF60_7A5A))
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .child(Icono::new(icono, color_icono).tam(17.0))
        .child(div().w(px(8.0)))
        .child(Texto::new(etiqueta, color_texto).tam(13.0).peso(700))
        .child(div().flex_1())
        .child(boton_menu(&nota.id, 24.0, tema, cx))
}

/// Título grande y, a la derecha, la fecha de la última edición.
fn cabecera(nota: &Nota, ahora: NaiveDateTime, tema: &Tema) -> impl IntoElement {
    let (titulo, _) = partes(&nota.contenido);
    let fecha = div()
        .flex()
        .flex_col()
        .items_end()
        .child(Texto::new(texto_editada(editada(nota), ahora), tema.texto_fuerte).tam(13.0))
        .child(div().h(px(2.0)))
        .child(Texto::new("Última edición", tema.texto_suave).tam(12.0));
    div()
        .flex()
        .flex_none()
        .items_end()
        .child(div().flex_1().min_w_0().child(Texto::titular(titulo, tema.texto_fuerte).tam(30.0).alto(1.12).peso(800)))
        .child(div().w(px(18.0)))
        .child(fecha)
}

/// Chips de las categorías de la nota y el botón «+».
fn categorias(nota: &Nota, todas: &[Categoria], tema: &Tema, cx: &Context<PantallaNotas>) -> impl IntoElement {
    let id = nota.id.clone();
    let anadir = div()
        .id("anadir-categoria-ficha")
        .size(px(32.0))
        .rounded_full()
        .bg(tema.panel_alt)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(Icono::new(i::ADD_ROUNDED, tema.texto_fuerte).tam(18.0))
        .on_click(cx.listener(move |p, _, _, cx| p.pedir_categorias(&id, cx)));
    let chips = todas.iter().filter(|c| nota.categorias.contains(&c.id)).map(|c| tarjeta::chip(c, false).into_any_element());
    div().flex().flex_none().flex_wrap().items_center().gap(px(8.0)).children(chips).child(anadir)
}

/// «Editar nota» a la izquierda; «Archivar» y «Eliminar» a la derecha.
fn pie(id: &str, tema: &Tema, cx: &Context<PantallaNotas>) -> impl IntoElement {
    let (editar, archivar, borrar) = (id.to_owned(), id.to_owned(), id.to_owned());
    let rojo = argb(0xFF9A_4E43);
    let eliminar = div()
        .id("eliminar-nota-ficha")
        .h(px(32.0))
        .pl(px(12.0))
        .pr(px(16.0))
        .flex()
        .items_center()
        .rounded_full()
        .cursor_pointer()
        .hover(move |s| s.bg(todo_ui_kit::tema::con_alfa(rojo, 0.08)))
        .child(Icono::new(i::DELETE_OUTLINE_ROUNDED, rojo).tam(18.0))
        .child(div().w(px(8.0)))
        .child(boton::etiqueta("Eliminar", rojo))
        .on_click(cx.listener(move |p, _, _, cx| p.confirmar(Confirmar::Eliminar(borrar.clone()), cx)));
    div()
        .flex()
        .flex_none()
        .items_center()
        .child(
            boton::relleno_con_icono("editar-nota-ficha", i::EDIT_OUTLINED, "Editar nota", tema)
                .on_click(cx.listener(move |p, _, w, cx| p.abrir(&editar, w, cx))),
        )
        .child(div().flex_1())
        .child(
            boton::texto_con_icono("archivar-nota-ficha", i::INVENTORY_2_OUTLINED, "Archivar", tema)
                .on_click(cx.listener(move |p, _, _, cx| p.confirmar(Confirmar::Archivar(archivar.clone()), cx))),
        )
        .child(eliminar)
}
