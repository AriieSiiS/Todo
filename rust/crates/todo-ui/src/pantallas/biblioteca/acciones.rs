//! Menú del botón derecho de una obra (`_showLibraryContextMenu`), la
//! confirmación de borrar y la valoración al completar.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, AppContext, Context, Div, Entity, Pixels, Point, WeakEntity, Window};
use todo_aplicacion::biblioteca::{progreso, textos};
use todo_aplicacion::Espacio;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca, TipoMedio};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::menu::{Ancla, Menu, Opcion};
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::editor::{EditorObra, Guardado, Modo};
use super::{comun, PantallaBiblioteca};
use crate::editores::Cerrar;

const PRIORIDAD: usize = 14;

/// Valoración que se está escribiendo y su error.
pub struct Valorar {
    pub id: String,
    pub campo: Entity<Campo>,
    pub error: Option<&'static str>,
}

type Yo = WeakEntity<PantallaBiblioteca>;
type Accion = fn(&mut PantallaBiblioteca, &str, &mut Window, &mut Context<PantallaBiblioteca>);

/// Opción que actúa sobre la pantalla y cierra el menú.
fn opcion(
    yo: &Yo,
    texto: impl Into<gpui_kit::SharedString>,
    icono: char,
    accion: impl Fn(&mut PantallaBiblioteca, &mut Window, &mut Context<PantallaBiblioteca>) + 'static,
) -> Opcion {
    let yo = yo.clone();
    Opcion::new(texto, move |window, cx| {
        let _ = yo.update(cx, |p, cx| {
            p.menu_obra = None;
            accion(p, window, cx);
            cx.notify();
        });
    })
    .con_icono(icono)
}

/// `_libraryCanStart`: pendiente y que no sea una película.
fn se_puede_empezar(e: &ElementoBiblioteca) -> bool {
    e.estado == EstadoBiblioteca::Pendiente && (e.tipo != TipoBiblioteca::PeliSerie || e.ficha.medio == Some(TipoMedio::Serie))
}

/// Opciones de la obra (empezar, completar, valorar, progreso, editar y
/// borrar) y, tras una raya, las de añadir.
fn opciones(e: &ElementoBiblioteca, tipos: &[TipoBiblioteca], yo: &Yo) -> Vec<Opcion> {
    let id = Rc::<str>::from(e.id.as_str());
    let mut lista = vec![opcion(yo, "Abrir páginas", i::DESCRIPTION_OUTLINED, |p, _, cx| p.avisar("Las páginas siguen en la app de siempre.", cx))];
    let con_id = |f: Accion| {
        let id = id.clone();
        move |p: &mut PantallaBiblioteca, window: &mut Window, cx: &mut Context<PantallaBiblioteca>| f(p, &id, window, cx)
    };
    if e.estado != EstadoBiblioteca::Pendiente {
        lista.push(opcion(
            yo,
            "Poner en pendientes",
            i::SCHEDULE_ROUNDED,
            con_id(|p, id, window, cx| p.cambiar_estado(id, EstadoBiblioteca::Pendiente, window, cx)),
        ));
    }
    if se_puede_empezar(e) {
        lista.push(opcion(
            yo,
            "Marcar como en curso",
            i::PLAY_ARROW_ROUNDED,
            con_id(|p, id, window, cx| p.cambiar_estado(id, EstadoBiblioteca::EnCurso, window, cx)),
        ));
    } else if e.estado != EstadoBiblioteca::Completado {
        lista.push(opcion(
            yo,
            "Marcar como completado",
            i::CHECK_CIRCLE_OUTLINE_ROUNDED,
            con_id(|p, id, window, cx| p.cambiar_estado(id, EstadoBiblioteca::Completado, window, cx)),
        ));
    }
    if e.estado == EstadoBiblioteca::Completado {
        lista.push(opcion(yo, "Cambiar/añadir valoración", i::STAR_OUTLINE_ROUNDED, con_id(|p, id, window, cx| p.editar_obra(id, true, window, cx))));
    }
    if progreso::admite_manual(e) {
        let texto = if e.tipo == TipoBiblioteca::Libro { "Marcar capítulo leído" } else { "Marcar episodio visto" };
        lista.push(opcion(yo, texto, i::ADD_TASK_ROUNDED, con_id(|p, id, _, cx| p.marcar_unidad(id, cx))));
    }
    lista.push(opcion(yo, "Editar", i::EDIT_OUTLINED, con_id(|p, id, window, cx| p.editar_obra(id, false, window, cx))));
    lista.push(opcion(yo, "Borrar", i::DELETE_OUTLINE_ROUNDED, con_id(|p, id, _, _| p.borrar = Some(id.to_owned()))));
    lista.extend(opciones_de_anadir(tipos, yo));
    lista
}

/// «Añadir juego», «Añadir libro»… (`_libraryAddMenuEntries`), tras una raya.
pub fn opciones_de_anadir(tipos: &[TipoBiblioteca], yo: &Yo) -> Vec<Opcion> {
    tipos
        .iter()
        .enumerate()
        .map(|(n, &t)| {
            let texto = format!("Añadir {}", textos::tipo_singular(t).to_lowercase());
            let o = opcion(yo, texto, comun::icono(t), move |p, window, cx| p.anadir(Some(t), EstadoBiblioteca::Pendiente, window, cx));
            if n == 0 {
                o.con_separador()
            } else {
                o
            }
        })
        .collect()
}

impl PantallaBiblioteca {
    pub(super) fn abrir_menu_obra(&mut self, id: &str, raton: Point<Pixels>, cx: &mut Context<Self>) {
        self.menu_obra = Some((id.to_owned(), Ancla::Raton(raton)));
        cx.notify();
    }

    /// Un episodio o capítulo más, con aviso y «Deshacer».
    pub(super) fn marcar_unidad(&mut self, id: &str, cx: &mut Context<Self>) {
        let mut anterior = None;
        self.cambiar(cx, |e| anterior = e.marcar_unidad(id));
        let Some(nueva) = self.datos.read(cx).espacio.obra(id).cloned() else { return };
        let texto = progreso::texto_manual(&nueva).unwrap_or_default();
        match anterior {
            None => self.avisar(format!("Ya estás en el total: {texto}"), cx),
            Some(antes) => {
                let total = nueva.progreso_total.filter(|t| *t > 0).is_some_and(|t| progreso::actual_efectivo(&nueva) >= t);
                let aviso = if total { format!("Marcado: {texto}. Has llegado al total; no se completa solo.") } else { format!("Marcado: {texto}") };
                self.avisar_con_deshacer(aviso, Rc::new(move |e: &mut Espacio| e.actualizar_obra(antes.clone())), cx);
            }
        }
    }

    /// Abre el diálogo de valorar con el campo enfocado.
    pub(super) fn pedir_valoracion(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let tema = Tema::actual(cx);
        let campo = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).pista("Ej. 4,5"));
        cx.subscribe(&campo, |p, _, ev: &EventoCampo, cx| {
            if matches!(ev, EventoCampo::Enviar) {
                p.guardar_valoracion(cx);
            }
            cx.notify();
        })
        .detach();
        campo.update(cx, |c, cx| c.enfocar(window, cx));
        self.valorar = Some(Valorar { id: id.to_owned(), campo, error: None });
        cx.notify();
    }

    fn guardar_valoracion(&mut self, cx: &mut Context<Self>) {
        let Some(v) = &mut self.valorar else { return };
        let texto = v.campo.read(cx).texto().trim().replace(',', ".");
        let Some(nota) = texto.parse::<f64>().ok().filter(|n| n.is_finite() && (0.0..=5.0).contains(n)) else {
            v.error = Some("Introduce una nota entre 0 y 5.");
            cx.notify();
            return;
        };
        let id = v.id.clone();
        self.valorar = None;
        self.cambiar(cx, |e| e.poner_valoracion(&id, Some(nota)));
    }

    /// Tras completar un libro o una película sin nota, la pide.
    pub(super) fn valorar_si_falta(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let pide = self.datos.read(cx).espacio.obra(id).is_some_and(|e| {
            let tipo = e.tipo == TipoBiblioteca::Libro || (e.tipo == TipoBiblioteca::PeliSerie && e.ficha.medio != Some(TipoMedio::Serie));
            tipo && e.estado == EstadoBiblioteca::Completado && e.valoracion.is_none()
        });
        if pide {
            self.pedir_valoracion(id, window, cx);
        }
    }

    fn confirmar_borrado(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.borrar.take() else { return };
        let propositos = self.propositos();
        self.cambiar(cx, |e| match e.proposito_de(&id).map(|g| g.id.clone()) {
            Some(g) if propositos => e.borrar_proposito(&g),
            _ if !propositos => e.borrar_obra(&id),
            _ => {}
        });
        if self.ficha.as_ref().is_some_and(|f| f.id() == id) {
            self.ficha = None;
        }
    }
}

/// Menú de la obra, confirmación de borrar y valoración, si toca.
pub fn capas(p: &PantallaBiblioteca, window: &Window, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let mut capas = Vec::new();
    let yo = cx.weak_entity();
    let espacio = &p.datos.read(cx).espacio;
    if let Some((id, ancla)) = &p.menu_obra {
        if let Some(e) = espacio.obra(id) {
            // Desde una saga abierta no se ofrece añadir otras obras.
            let tipos: Vec<TipoBiblioteca> =
                if p.colecciones.detalle.is_some() { Vec::new() } else { p.filtros[p.cual()].tipo.map_or_else(|| TipoBiblioteca::TODOS.to_vec(), |t| vec![t]) };
            let cerrar = cerrar(&yo, |p| p.menu_obra = None);
            capas.push(Menu::new(opciones(e, &tipos, &yo), *ancla, cerrar).sobre(PRIORIDAD).into_any_element());
        }
    }
    if let Some(e) = p.borrar.as_deref().and_then(|id| espacio.obra(id)) {
        capas.push(confirmar(p, e, &yo, cx));
    }
    if let Some(v) = &p.valorar {
        capas.extend(espacio.obra(&v.id).map(|e| valorar(e, v, &yo, window, cx)));
    }
    capas
}

/// Adapta un cierre de diálogo al clic de un botón.
fn clic(f: impl Fn(&mut Window, &mut App) + 'static) -> impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut App) + 'static {
    move |_, window, cx| f(window, cx)
}

fn cerrar(yo: &Yo, cambio: impl Fn(&mut PantallaBiblioteca) + 'static) -> impl Fn(&mut Window, &mut App) + 'static {
    let yo = yo.clone();
    move |_, cx| {
        let _ = yo.update(cx, |p, cx| {
            cambio(p);
            cx.notify();
        });
    }
}

/// `_confirmLibraryDelete`.
fn confirmar(p: &PantallaBiblioteca, e: &ElementoBiblioteca, yo: &Yo, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let tema = Tema::actual(cx);
    let espacio = &p.datos.read(cx).espacio;
    let (titulo, texto) = if p.propositos() {
        ("Borrar propósito", format!("¿Quieres borrar \"{}\" de tus propósitos? Su ficha seguirá en Biblioteca.", e.titulo))
    } else if espacio.estado.propositos.iter().any(|g| e.proposito.as_deref() == Some(g.id.as_str()) || g.elemento.as_deref() == Some(e.id.as_str())) {
        (
            "Borrar de la biblioteca",
            format!("¿Quieres borrar \"{}\" de la biblioteca? El propósito vinculado se conservará y volverá a crear esta obra como pendiente.", e.titulo),
        )
    } else {
        ("Borrar de la biblioteca", format!("¿Quieres borrar \"{}\" de la biblioteca?", e.titulo))
    };
    let cancelar = boton::texto("cancelar-borrar", "Cancelar", &tema).on_click(clic(cerrar(yo, |p| p.borrar = None)));
    let borrar = {
        let yo = yo.clone();
        boton::relleno_de_color("confirmar-borrar", "Borrar", argb(0xFF8F_3D35), argb(0xFFFF_FFFF)).on_click(move |_, _, cx| {
            let _ = yo.update(cx, |p, cx| p.confirmar_borrado(cx));
        })
    };
    Dialogo::new(titulo, dialogo::texto(texto, &tema), cerrar(yo, |p| p.borrar = None)).accion(cancelar).accion(borrar).prioridad(PRIORIDAD).into_any_element()
}

/// `_LibraryRatingDialog`: el título, el campo con «/ 5» y los botones.
fn valorar(e: &ElementoBiblioteca, v: &Valorar, yo: &Yo, window: &Window, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let tema = Tema::actual(cx);
    let tipo = textos::tipo_de(e).to_lowercase();
    let contenido = div()
        .w(px(340.0))
        .flex()
        .flex_col()
        .child(Texto::titulo_medio(e.titulo.clone(), tema.texto_fuerte))
        .child(div().h(px(20.0)))
        .child(campo_nota(v, &tema, window, cx));
    let ahora_no = boton::texto("valorar-ahora-no", "Ahora no", &tema).on_click(clic(cerrar(yo, |p| p.valorar = None)));
    let guardar = {
        let yo = yo.clone();
        boton::relleno("valorar-guardar", &tema).child(boton::etiqueta("Guardar valoración", tema.m3_sobre_primario)).on_click(move |_, _, cx| {
            let _ = yo.update(cx, |p, cx| p.guardar_valoracion(cx));
        })
    };
    Dialogo::new(format!("Valorar {tipo}"), contenido, cerrar(yo, |p| p.valorar = None))
        .icono(i::STAR_OUTLINE_ROUNDED)
        .accion(ahora_no)
        .accion(guardar)
        .prioridad(PRIORIDAD)
        .into_any_element()
}

/// Campo contorneado «Tu valoración … / 5» con su error debajo.
fn campo_nota(v: &Valorar, tema: &Tema, window: &Window, cx: &Context<PantallaBiblioteca>) -> Div {
    let enfocado = v.campo.read(cx).enfocado(window);
    let color = if v.error.is_some() {
        tema.peligro
    } else if enfocado {
        tema.m3_primario
    } else {
        tema.m3_contorno
    };
    let caja = div()
        .relative()
        .h(px(56.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .rounded(px(4.0))
        .border(px(if enfocado { 2.0 } else { 1.0 }))
        .border_color(color)
        .child(div().flex_1().min_w_0().child(v.campo.clone()))
        .child(Texto::cuerpo("/ 5", tema.m3_variante));
    let etiqueta = todo_ui_kit::marco::etiqueta_flotante("Tu valoración", color, tema.m3_dialogo, 8.0);
    let error = v.error.map(|t| div().pt(px(4.0)).px(px(16.0)).child(Texto::new(t, tema.peligro).tam(12.0)));
    div().flex().flex_col().child(div().relative().child(caja).child(etiqueta)).children(error)
}

impl PantallaBiblioteca {
    /// `_LibraryItemDialog` de una obra; `valorar` enfoca la nota
    /// (`_editLibraryRating`).
    pub(super) fn editar_obra(&mut self, id: &str, valorar: bool, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.abrir_editor(Modo::Obra(Some(id.to_owned())), (TipoBiblioteca::Juego, EstadoBiblioteca::Pendiente), window, cx);
        if valorar {
            editor.update(cx, |e, cx| e.enfocar_valoracion(window, cx));
        }
    }

    /// Añadir a Biblioteca o, en Propósitos, un propósito del año elegido.
    /// Sin tipo, un juego (o el que estuviera filtrado).
    pub(super) fn anadir(&mut self, tipo: Option<TipoBiblioteca>, estado: EstadoBiblioteca, window: &mut Window, cx: &mut Context<Self>) {
        let modo = if self.propositos() { Modo::Proposito } else { Modo::Obra(None) };
        self.abrir_editor(modo, (tipo.unwrap_or(TipoBiblioteca::Juego), estado), window, cx);
    }

    pub(super) fn abrir_editor(
        &mut self,
        modo: Modo,
        (tipo, estado): (TipoBiblioteca, EstadoBiblioteca),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<EditorObra> {
        let anio = self.filtros[self.cual()].anio;
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorObra::new(datos, modo, (tipo, estado, anio), window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor = None;
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&editor, window, |p, _, g: &Guardado, window, cx| {
            if g.completada {
                p.valorar_si_falta(&g.id, window, cx);
            }
        })
        .detach();
        self.editor = Some(editor.clone());
        cx.notify();
        editor
    }
}
