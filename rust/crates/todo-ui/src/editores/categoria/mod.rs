//! Editor de categorías (`_CategoryEditorDialog` de `category_editor.dart`).
//!
//! - `mod`: estado, guardado y marco del diálogo.
//! - `formulario`: nombre, descripción, icono y color.
//! - `lateral`: «Resumen» y «Vista previa».

mod formulario;
mod lateral;

use gpui_kit::{
    anchored, deferred, div, point, prelude::*, px, AppContext, Context, Div, Entity, EventEmitter, FocusHandle, KeyDownEvent, MouseButton, ScrollHandle,
    Window,
};
use todo_aplicacion::categorias::DatosCategoria;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::VELO;
use todo_ui_kit::icono::Simbolo;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::{boton, iconos, Tema};

use crate::datos::Datos;
use crate::editores::piezas;
use crate::editores::selector_color::{tinta_rellena, ColorElegido, SelectorColor};
use crate::editores::{selector_icono, Cerrar};

const COLOR_INICIAL: u32 = 0xFF9A_AF7E;
const ICONO_INICIAL: Simbolo = Simbolo::material(iconos::SPA_OUTLINED);
/// Por debajo de este ancho el lateral va debajo del formulario.
const ANCHO_AMPLIO: f32 = 980.0;

pub struct EditorCategoria {
    datos: Entity<Datos>,
    foco: FocusHandle,
    /// Categoría que se edita; `None` para una nueva.
    categoria: Option<String>,
    nombre: Entity<Campo>,
    descripcion: Entity<Campo>,
    color: u32,
    icono: Simbolo,
    elegir_icono: bool,
    selector_color: Option<Entity<SelectorColor>>,
    desplazamiento: ScrollHandle,
}

impl EventEmitter<Cerrar> for EditorCategoria {}

impl EditorCategoria {
    pub fn new(datos: Entity<Datos>, categoria: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let guardada = categoria.as_deref().and_then(|id| datos.read(cx).espacio.estado.categoria(id).cloned());
        let (nombre, descripcion) = guardada.as_ref().map_or((String::new(), String::new()), |c| (c.nombre.clone(), c.descripcion.clone()));
        let estilo = Estilo::campo(&tema);
        let nombre = cx.new(|cx| Campo::new(nombre, estilo, window, cx).pista("Autocuidado"));
        let descripcion =
            cx.new(|cx| Campo::new(descripcion, estilo, window, cx).lineas(3, Some(4)).pista("Rutinas y tareas para sentirme bien y cuidar de mí."));
        for campo in [&nombre, &descripcion] {
            cx.subscribe(campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
            cx.observe(campo, |_, _, cx| cx.notify()).detach();
        }
        let foco = cx.focus_handle();
        window.focus(&foco, cx);
        Self {
            datos,
            foco,
            color: guardada.as_ref().map_or(COLOR_INICIAL, |c| c.color),
            icono: guardada.as_ref().map_or(ICONO_INICIAL, |c| Simbolo::guardado(c.icono, iconos::LABEL_ROUNDED)),
            categoria,
            nombre,
            descripcion,
            elegir_icono: false,
            selector_color: None,
            desplazamiento: ScrollHandle::new(),
        }
    }

    fn cerrar(&mut self, cx: &mut Context<Self>) {
        cx.emit(Cerrar);
    }

    fn poner_icono(&mut self, icono: Simbolo, cx: &mut Context<Self>) {
        self.icono = icono;
        cx.notify();
    }

    fn poner_color(&mut self, color: u32, cx: &mut Context<Self>) {
        self.color = color;
        cx.notify();
    }

    fn abrir_selector_icono(&mut self, cx: &mut Context<Self>) {
        self.elegir_icono = true;
        cx.notify();
    }

    fn abrir_selector_color(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let inicial = self.color;
        let selector = cx.new(|cx| SelectorColor::new(inicial, "Elegir color", "Escoge un color para esta categoría.", window, cx));
        cx.subscribe_in(&selector, window, |e, _, ColorElegido(color), window, cx| {
            if let Some(color) = color {
                e.color = *color;
            }
            e.selector_color = None;
            window.focus(&e.foco, cx);
            cx.notify();
        })
        .detach();
        self.selector_color = Some(selector);
        cx.notify();
    }

    /// `_save`: sin nombre no hace nada. `seguir` es el botón secundario:
    /// en una nueva vacía el formulario; al editar, cierra igual.
    fn guardar(&mut self, seguir: bool, cx: &mut Context<Self>) {
        let nombre = self.nombre.read(cx).texto().trim().to_owned();
        if nombre.is_empty() {
            return;
        }
        let datos =
            DatosCategoria { nombre, descripcion: self.descripcion.read(cx).texto().trim().to_owned(), color: self.color, icono: self.icono.codigo as u32 };
        let id = self.categoria.clone();
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match id {
                Some(id) => e.actualizar_categoria(&id, datos),
                None => {
                    e.crear_categoria(datos);
                }
            })
        });
        if seguir && self.categoria.is_none() {
            self.nombre.update(cx, |c, cx| c.poner_texto("", cx));
            self.descripcion.update(cx, |c, cx| c.poner_texto("", cx));
            self.color = COLOR_INICIAL;
            self.icono = ICONO_INICIAL;
            cx.notify();
            return;
        }
        self.cerrar(cx);
    }

    /// Cuántas tareas tiene (5 de ejemplo en una nueva).
    /// Esc cierra el selector de icono o, si no está, el editor.
    fn escape(&mut self, cx: &mut Context<Self>) {
        if self.elegir_icono {
            self.elegir_icono = false;
            cx.notify();
        } else {
            self.cerrar(cx);
        }
    }

    fn selector_icono(&self, tema: &Tema, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        self.elegir_icono.then(|| {
            let yo = cx.entity();
            selector_icono::dialogo(tema, move |icono, _, cx| {
                yo.update(cx, |e, cx| {
                    e.elegir_icono = false;
                    if let Some(icono) = icono {
                        e.icono = icono;
                    }
                    cx.notify();
                })
            })
        })
    }

    fn tareas(&self, cx: &Context<Self>) -> usize {
        match &self.categoria {
            Some(id) => self.datos.read(cx).espacio.tareas_de_categoria(id).len(),
            None => 5,
        }
    }
}

impl Render for EditorCategoria {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ventana = window.viewport_size();
        let ancho = (f32::from(ventana.width) - 64.0).min(1180.0);
        let alto = f32::from(ventana.height) - 44.0;
        let panel = panel(self, (ancho, alto), &tema, window, cx);
        let barrera = div()
            .id("barrera-categoria")
            .track_focus(&self.foco)
            .on_key_down(cx.listener(|e, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    e.escape(cx);
                }
            }))
            .w(ventana.width)
            .h(ventana.height)
            .bg(con_alfa(argb(0xFF00_0000), VELO))
            .occlude()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(22.0))
            .on_mouse_down(MouseButton::Left, cx.listener(|e, _, _, cx| e.cerrar(cx)))
            .child(panel);
        div()
            .absolute()
            .child(deferred(anchored().position(point(px(0.0), px(0.0))).child(barrera)).with_priority(10))
            .children(self.selector_icono(&tema, cx))
            .children(self.selector_color.clone())
    }
}

/// La tarjeta del editor: cabecera, contenido con desplazamiento y pie.
fn panel(e: &mut EditorCategoria, (ancho, alto): (f32, f32), tema: &Tema, window: &mut Window, cx: &mut Context<EditorCategoria>) -> gpui_kit::Stateful<Div> {
    let nueva = e.categoria.is_none();
    let cuerpo = cuerpo(e, ancho - 56.0 >= ANCHO_AMPLIO, tema, window, cx);
    let contenido = div().id("contenido-categoria").flex_1().min_h_0().overflow_y_scroll().track_scroll(&e.desplazamiento).child(cuerpo);
    let cerrar = piezas::boton_cerrar("cerrar-categoria", tema).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    let titulo = if nueva { "Nueva categoría" } else { "Editar categoría" };
    let cabecera = piezas::cabecera(titulo, "Crea una categoría permanente para organizar tareas, rutinas y proyectos.", cerrar, tema);
    div()
        .id("editor-categoria")
        .w(px(ancho))
        .h(px(alto))
        // 22/24/28 de Flutter menos el borde, que aquí ocupa sitio.
        .pt(px(21.0))
        .pb(px(23.0))
        .px(px(27.0))
        .bg(tema.panel)
        .border_1()
        .border_color(argb(0xFFE2_D5C4))
        .rounded(px(30.0))
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .flex()
        .flex_col()
        .child(cabecera)
        .child(div().h(px(18.0)).flex_none())
        .child(contenido)
        .child(div().h(px(22.0)).flex_none())
        .child(pie(nueva, tema, cx))
}

/// Formulario y columna lateral: lado a lado si cabe, si no uno encima.
fn cuerpo(e: &EditorCategoria, amplio: bool, tema: &Tema, window: &mut Window, cx: &mut Context<EditorCategoria>) -> Div {
    let formulario = formulario::formulario(e, tema, window, cx);
    let lateral = lateral::lateral(e, tema, cx);
    if amplio {
        div()
            .flex()
            .items_start()
            .child(div().flex_1().min_w_0().child(formulario))
            .child(div().w(px(22.0)).flex_none())
            .child(div().w(px(340.0)).flex_none().child(lateral))
    } else {
        div().flex().flex_col().child(formulario).child(div().h(px(18.0))).child(lateral)
    }
}

/// `_dialogFooter`: Cancelar a la izquierda; el secundario y el principal a la derecha.
fn pie(nueva: bool, tema: &Tema, cx: &mut Context<EditorCategoria>) -> impl IntoElement {
    let (principal, secundario) = if nueva { ("Guardar categoría", "Guardar y crear otra") } else { ("Guardar cambios", "Guardar y seguir") };
    div()
        .flex()
        .items_center()
        .child(
            boton::contorno("cancelar-categoria", tema).child(boton::etiqueta("Cancelar", tema.texto_fuerte)).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx))),
        )
        .child(div().flex_1())
        .child(
            boton::contorno("seguir-categoria", tema)
                .child(boton::etiqueta(secundario, tema.texto_fuerte))
                .on_click(cx.listener(|e, _, _, cx| e.guardar(true, cx))),
        )
        .child(div().w(px(12.0)).flex_none())
        .child(
            boton::relleno_de_color("guardar-categoria", principal, tema.acento, tinta_rellena(tema)).on_click(cx.listener(|e, _, _, cx| e.guardar(false, cx))),
        )
}
