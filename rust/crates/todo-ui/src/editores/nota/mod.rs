//! Editor de notas: el diálogo «Nueva nota» / «Editar nota»
//! (`_QuickNoteComposerDialog`) y el panel «Editando nota» de Notas
//! (`_InboxNoteInlineEditor`), que comparten casi todo.
//!
//! - `vista`: marco del diálogo y del panel, filas y pie.
//! - `barra`: barra de formato y menús (emoji, estilo de texto, plantillas).
//! - `categorias`: diálogo «Categorías de la nota».
//! - `imagen`: diálogo «Añadir imagen».
//! - `plantillas`: Ideas, Reunión, Compras y Diario.

mod barra;
pub mod categorias;
pub mod imagen;
mod plantillas;
mod vista;

use gpui_kit::{prelude::*, px, AppContext, Context, Div, Entity, EventEmitter, FocusHandle, SharedString, Stateful, Window};
use todo_aplicacion::notas::partes;
use todo_aplicacion::notas_cambios::DatosNota;
use todo_ui_kit::bloques::{EditorBloques, EventoEditor, Modo};
use todo_ui_kit::campo::{Campo, Estilo};
use todo_ui_kit::menu::Ancla;
use todo_ui_kit::{boton, Tema};

use crate::datos::Datos;
pub use crate::editores::Cerrar;
use categorias::{DialogoCategorias, EventoCategorias};
use imagen::{DialogoImagen, EventoImagen};

/// Marcador del párrafo vacío en el editor compacto. Diferencia: en
/// Flutter sale en inglés (`slashPlaceHolder` no está traducido).
const PISTA_CUERPO: &str = "Escribe / para insertar un bloque o empieza a escribir";

/// Diálogo encima de todo o panel dentro de Notas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Forma {
    Dialogo,
    Panel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuNota {
    Emoji,
    Estilo,
    Plantillas,
}

/// Lo que se abre encima del editor.
enum Encima {
    Categorias(Entity<DialogoCategorias>),
    Imagen(Entity<DialogoImagen>),
    /// Confirmar «Aplicar plantilla» (el tipo elegido).
    Plantilla(&'static str),
}

pub struct EditorNota {
    datos: Entity<Datos>,
    forma: Forma,
    /// Nota que se edita; `None` para una nueva.
    nota: Option<String>,
    foco: FocusHandle,
    titulo: Entity<Campo>,
    cuerpo: Entity<EditorBloques>,
    emoji: String,
    fijada: bool,
    categorias: Vec<String>,
    menu: Option<(MenuNota, Ancla)>,
    encima: Option<Encima>,
}

impl EventEmitter<Cerrar> for EditorNota {}

impl EditorNota {
    pub fn new(datos: Entity<Datos>, nota: Option<String>, forma: Forma, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let guardada = nota.as_deref().and_then(|id| datos.read(cx).espacio.nota(id).cloned());
        let (titulo, cuerpo) = guardada.as_ref().map_or((String::new(), None), |n| partes(&n.contenido));
        let titulo = cx.new(|cx| {
            let campo = Campo::new(titulo, estilo_titulo(forma, &tema), window, cx).pista("Título de la nota");
            if forma == Forma::Panel {
                campo.lineas(1, Some(2))
            } else {
                campo
            }
        });
        cx.observe(&titulo, |_, _, cx| cx.notify()).detach();
        let cuerpo = cx.new(|cx| EditorBloques::new(cuerpo.as_deref().unwrap_or_default(), Modo::Compacto, PISTA_CUERPO, window, cx));
        cx.subscribe_in(&cuerpo, window, |e: &mut Self, _, ev: &EventoEditor, window, cx| match ev {
            EventoEditor::PedirImagen => e.pedir_imagen(window, cx),
            EventoEditor::Cambio => cx.notify(),
        })
        .detach();
        titulo.update(cx, |c, cx| c.enfocar(window, cx));
        Self {
            datos,
            forma,
            foco: cx.focus_handle(),
            emoji: guardada.as_ref().and_then(|n| n.emoji.clone()).unwrap_or_default(),
            fijada: guardada.as_ref().is_some_and(|n| n.fijada),
            categorias: guardada.map(|n| n.categorias).unwrap_or_default(),
            nota,
            titulo,
            cuerpo,
            menu: None,
            encima: None,
        }
    }

    fn cerrar(&mut self, cx: &mut Context<Self>) {
        cx.emit(Cerrar);
    }

    /// `_save`: sin título ni contenido no hace nada.
    fn guardar(&mut self, cx: &mut Context<Self>) {
        let cuerpo = self.cuerpo.read(cx).markdown(cx);
        let Some(contenido) = DatosNota::contenido_de(self.titulo.read(cx).texto(), &cuerpo) else { return };
        let datos = DatosNota { contenido, emoji: self.emoji.clone(), fijada: self.fijada, categorias: self.categorias.clone() };
        let nota = self.nota.clone();
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match &nota {
                Some(id) => e.editar_nota(id, &datos),
                None => {
                    e.crear_nota(&datos);
                }
            })
        });
        self.cerrar(cx);
    }

    fn abrir_menu(&mut self, menu: MenuNota, ancla: Ancla, cx: &mut Context<Self>) {
        self.menu = Some((menu, ancla));
        cx.notify();
    }

    fn cerrar_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        cx.notify();
    }

    fn quitar_encima(&mut self, cx: &mut Context<Self>) {
        self.encima = None;
        cx.notify();
    }

    fn pedir_categorias(&mut self, cx: &mut Context<Self>) {
        let dialogo = cx.new(|_| DialogoCategorias::new(self.datos.clone(), self.categorias.clone(), categorias::PRIORIDAD));
        cx.subscribe(&dialogo, |e: &mut Self, _, ev: &EventoCategorias, cx| {
            if let EventoCategorias::Aplicar(elegidas) = ev {
                e.categorias = elegidas.clone();
            }
            e.quitar_encima(cx);
        })
        .detach();
        self.encima = Some(Encima::Categorias(dialogo));
        cx.notify();
    }

    fn pedir_imagen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dialogo = cx.new(|cx| DialogoImagen::new(categorias::PRIORIDAD, window, cx));
        cx.subscribe_in(&dialogo, window, |e: &mut Self, _, ev: &EventoImagen, window, cx| {
            if let EventoImagen::Elegida(fuente) = ev {
                e.cuerpo.update(cx, |c, cx| c.insertar_imagen(fuente, window, cx));
            }
            e.quitar_encima(cx);
        })
        .detach();
        self.encima = Some(Encima::Imagen(dialogo));
        cx.notify();
    }

    fn quitar_categoria(&mut self, id: &str, cx: &mut Context<Self>) {
        self.categorias.retain(|c| c != id);
        cx.notify();
    }

    /// Esc cierra lo de encima o, si no hay nada, el diálogo.
    fn escape(&mut self, cx: &mut Context<Self>) {
        if self.menu.is_some() {
            self.cerrar_menu(cx);
        } else if self.encima.is_some() {
            self.quitar_encima(cx);
        } else {
            self.cerrar(cx);
        }
    }
}

/// Título: 22 en negrita en el diálogo; 25 en extranegrita (altura 1,15) en el panel.
fn estilo_titulo(forma: Forma, tema: &Tema) -> Estilo {
    let mut estilo = Estilo::campo(tema);
    estilo.espaciado = 0.0;
    match forma {
        Forma::Dialogo => {
            estilo.tam = 22.0;
            estilo.peso = 700;
        }
        Forma::Panel => {
            estilo.tam = 25.0;
            estilo.alto = 1.15;
            estilo.peso = 800;
        }
    }
    estilo
}

/// `FilledButton` con texto.
pub(crate) fn relleno(id: impl Into<SharedString>, texto: impl Into<SharedString>, tema: &Tema) -> Stateful<Div> {
    let tinta = if tema.oscuro { tema.m3_sobre_primario } else { todo_ui_kit::tema::argb(0xFFFF_FFFF) };
    boton::relleno(id, tema).px(px(18.0)).child(boton::etiqueta(texto, tinta))
}
