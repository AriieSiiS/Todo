//! Menú de una nota (`_inboxActionItems`), confirmaciones, avisos y lo que
//! se abre encima de la pantalla: categorías, imagen, archivadas, el
//! selector del día de un evento y los editores de tarea y proyecto.

use chrono::Duration;
use gpui_kit::{prelude::*, AnyElement, App, AppContext, Context, Entity, Window};
use todo_aplicacion::notas::partes;
use todo_ui_kit::aviso;
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::menu::{Ancla, Menu, Opcion};
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::{boton, iconos as i, Tema};

use super::archivadas::{DialogoArchivadas, EventoArchivadas};
use super::{cabecera, lista, MenuNotas, PantallaNotas};
use crate::editores::nota::categorias::{DialogoCategorias, EventoCategorias, PRIORIDAD};
use crate::editores::nota::imagen::{DialogoImagen, EventoImagen};
use crate::editores::proyecto::EditorProyecto;
use crate::editores::tarea::{Apertura, EditorTarea};
use crate::editores::Cerrar;

const DURACION_AVISO: std::time::Duration = std::time::Duration::from_secs(4);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Confirmar {
    Archivar(String),
    Eliminar(String),
}

pub enum Encima {
    Confirmar(Confirmar),
    Categorias(Entity<DialogoCategorias>),
    Imagen(Entity<DialogoImagen>),
    Archivadas(Entity<DialogoArchivadas>),
    Evento(Entity<SelectorFecha>),
    Tarea(Entity<EditorTarea>),
    Proyecto(Entity<EditorProyecto>),
}

/// Aviso de abajo con «Deshacer».
pub struct Aviso {
    texto: &'static str,
    deshacer: Option<Deshacer>,
}

#[derive(Clone)]
enum Deshacer {
    Restaurar(String),
    Archivar(String),
}

impl PantallaNotas {
    pub(super) fn abrir_menu(&mut self, menu: MenuNotas, ancla: Ancla, cx: &mut Context<Self>) {
        self.menu = Some((menu, ancla));
        cx.notify();
    }

    pub(super) fn cerrar_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        cx.notify();
    }

    fn quitar_encima(&mut self, cx: &mut Context<Self>) {
        self.encima = None;
        cx.notify();
    }

    pub(super) fn confirmar(&mut self, c: Confirmar, cx: &mut Context<Self>) {
        self.encima = Some(Encima::Confirmar(c));
        cx.notify();
    }

    fn avisar(&mut self, texto: &'static str, deshacer: Option<Deshacer>, cx: &mut Context<Self>) {
        self.avisos += 1;
        let numero = self.avisos;
        self.aviso = Some(Aviso { texto, deshacer });
        cx.notify();
        cx.spawn(async move |p, cx| {
            cx.background_executor().timer(DURACION_AVISO).await;
            let _ = p.update(cx, |p, cx| {
                if p.avisos == numero {
                    p.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Olvida la nota si era la elegida o la que se editaba.
    fn soltar_nota(&mut self, id: &str) {
        if self.elegida.as_deref() == Some(id) {
            self.elegida = None;
        }
        if self.editando.as_ref().is_some_and(|(e, _)| e == id) {
            self.editando = None;
        }
    }

    fn aceptar(&mut self, c: Confirmar, cx: &mut Context<Self>) {
        self.encima = None;
        match c {
            Confirmar::Archivar(id) => {
                self.guardar_directo(cx);
                self.cambiar(cx, |e| e.archivar_nota(&id));
                self.soltar_nota(&id);
                self.avisar("Nota archivada.", Some(Deshacer::Restaurar(id)), cx);
            }
            Confirmar::Eliminar(id) => {
                self.cambiar(cx, |e| e.borrar_nota(&id));
                self.soltar_nota(&id);
            }
        }
        cx.notify();
    }

    /// «Añadir categoría» de la ficha: cambia las categorías de la nota.
    pub(super) fn pedir_categorias(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(actuales) = self.datos.read(cx).espacio.nota(id).map(|n| n.categorias.clone()) else { return };
        let dialogo = cx.new(|_| DialogoCategorias::new(self.datos.clone(), actuales, PRIORIDAD));
        let id = id.to_owned();
        cx.subscribe(&dialogo, move |p: &mut Self, _, ev: &EventoCategorias, cx| {
            if let EventoCategorias::Aplicar(elegidas) = ev {
                let elegidas = elegidas.clone();
                p.cambiar(cx, |e| e.cambiar_categorias_nota(&id, elegidas));
            }
            p.quitar_encima(cx);
        })
        .detach();
        self.encima = Some(Encima::Categorias(dialogo));
        cx.notify();
    }

    /// «Imagen» del menú «/» del editor directo.
    pub(super) fn pedir_imagen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dialogo = cx.new(|cx| DialogoImagen::new(PRIORIDAD, window, cx));
        cx.subscribe_in(&dialogo, window, |p: &mut Self, _, ev: &EventoImagen, window, cx| {
            if let (EventoImagen::Elegida(fuente), Some(d)) = (ev, &p.directo) {
                d.editor.update(cx, |e, cx| e.insertar_imagen(fuente, window, cx));
            }
            p.quitar_encima(cx);
        })
        .detach();
        self.encima = Some(Encima::Imagen(dialogo));
        cx.notify();
    }

    pub(super) fn abrir_archivadas(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dialogo = cx.new(|cx| DialogoArchivadas::new(self.datos.clone(), window, cx));
        cx.subscribe(&dialogo, |p: &mut Self, _, ev: &EventoArchivadas, cx| match ev {
            EventoArchivadas::Restaurada(id) => p.avisar("Nota restaurada en Notas.", Some(Deshacer::Archivar(id.clone())), cx),
            EventoArchivadas::Cerrar => p.quitar_encima(cx),
        })
        .detach();
        self.encima = Some(Encima::Archivadas(dialogo));
        cx.notify();
    }

    /// `_createTaskFromNote`: el editor de tareas con el título y el resto.
    fn crear_tarea(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(nota) = self.datos.read(cx).espacio.nota(id) else { return };
        let (titulo, cuerpo) = partes(&nota.contenido);
        let apertura = Apertura { titulo: Some(titulo), descripcion: cuerpo, dia: nota.programada.as_ref().map(|p| p.dia()), ..Apertura::default() };
        let editor = cx.new(|cx| EditorTarea::new(self.datos.clone(), apertura, window, cx));
        cx.subscribe(&editor, |p: &mut Self, _, _: &Cerrar, cx| p.quitar_encima(cx)).detach();
        self.encima = Some(Encima::Tarea(editor));
        cx.notify();
    }

    /// `_createProjectFromNote`.
    fn crear_proyecto(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(nota) = self.datos.read(cx).espacio.nota(id) else { return };
        let (titulo, cuerpo) = partes(&nota.contenido);
        let editor = cx.new(|cx| {
            let mut e = EditorProyecto::new(self.datos.clone(), None, window, cx);
            e.rellenar(&titulo, cuerpo.as_deref().unwrap_or_default(), cx);
            e
        });
        cx.subscribe(&editor, |p: &mut Self, _, _: &Cerrar, cx| p.quitar_encima(cx)).detach();
        self.encima = Some(Encima::Proyecto(editor));
        cx.notify();
    }

    /// `_createEventFromNote`: elegir el día; el evento va a las 10:00.
    fn crear_evento(&mut self, id: &str, cx: &mut Context<Self>) {
        let espacio = &self.datos.read(cx).espacio;
        let Some(nota) = espacio.nota(id) else { return };
        let base = nota.programada.as_ref().map_or_else(|| espacio.dia_logico(), |p| p.dia());
        let hoy = espacio.ahora().date();
        let selector = cx.new(|cx| SelectorFecha::new(base, base - Duration::days(365), base + Duration::days(3650), hoy, cx));
        let id = id.to_owned();
        cx.subscribe(&selector, move |p: &mut Self, _, ev: &EventoFecha, cx| {
            p.encima = None;
            if let EventoFecha::Elegida(dia) = ev {
                let dia = *dia;
                p.cambiar(cx, |e| {
                    e.evento_de_nota(&id, dia);
                });
                p.avisar("Evento creado. La nota sigue en Notas.", None, cx);
            }
            cx.notify();
        })
        .detach();
        self.encima = Some(Encima::Evento(selector));
        cx.notify();
    }

    fn deshacer(&mut self, d: Deshacer, cx: &mut Context<Self>) {
        self.aviso = None;
        match d {
            Deshacer::Restaurar(id) => self.cambiar(cx, |e| e.restaurar_nota(&id)),
            Deshacer::Archivar(id) => self.cambiar(cx, |e| e.archivar_nota(&id)),
        }
        cx.notify();
    }

    /// Lo que se dibuja encima de la página: menús, diálogos, aviso y la
    /// copia de la tarjeta que se arrastra.
    pub(super) fn flotantes(&mut self, tema: &Tema, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let marcada = if self.con_ficha() { self.vista_elegida(cx) } else { None };
        let mut capas: Vec<AnyElement> = lista::copia(self, marcada.as_deref(), tema, cx).into_iter().collect();
        if let Some((cual, ancla)) = self.menu.clone() {
            let menu = match &cual {
                MenuNotas::Nota(id) => menu_nota(self, id, ancla, cx),
                _ => cabecera::menu(self, &cual, ancla, cx),
            };
            capas.extend(menu.map(IntoElement::into_any_element));
        }
        capas.extend(self.encima(tema, cx));
        capas.extend(self.compositor.clone().map(IntoElement::into_any_element));
        capas.extend(self.aviso_visible(cx));
        let _ = window;
        capas
    }

    fn encima(&self, tema: &Tema, cx: &mut Context<Self>) -> Option<AnyElement> {
        Some(match self.encima.as_ref()? {
            Encima::Confirmar(c) => dialogo_confirmar(c.clone(), tema, cx).into_any_element(),
            Encima::Categorias(d) => d.clone().into_any_element(),
            Encima::Imagen(d) => d.clone().into_any_element(),
            Encima::Archivadas(d) => d.clone().into_any_element(),
            Encima::Evento(d) => d.clone().into_any_element(),
            Encima::Tarea(d) => d.clone().into_any_element(),
            Encima::Proyecto(d) => d.clone().into_any_element(),
        })
    }

    fn aviso_visible(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let a = self.aviso.as_ref()?;
        let mut aviso = aviso::Aviso::new(a.texto);
        if let Some(d) = a.deshacer.clone() {
            aviso = aviso.accion("Deshacer", con_pantalla(cx, move |p, cx| p.deshacer(d.clone(), cx)));
        }
        Some(aviso.into_any_element())
    }
}

/// Acción de un menú o diálogo que actúa sobre la pantalla.
fn con_pantalla(
    cx: &Context<PantallaNotas>,
    f: impl Fn(&mut PantallaNotas, &mut Context<PantallaNotas>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let yo = cx.weak_entity();
    move |_, cx| {
        let _ = yo.update(cx, |p, cx| f(p, cx));
    }
}

/// Como `con_pantalla`, con la ventana (para abrir editores).
fn con_ventana(
    cx: &Context<PantallaNotas>,
    f: impl Fn(&mut PantallaNotas, &mut Window, &mut Context<PantallaNotas>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let yo = cx.weak_entity();
    move |w, cx| {
        let _ = yo.update(cx, |p, cx| f(p, w, cx));
    }
}

/// `_inboxActionItems`.
fn menu_nota(p: &PantallaNotas, id: &str, ancla: Ancla, cx: &Context<PantallaNotas>) -> Option<Menu> {
    let fijada = p.datos.read(cx).espacio.nota(id)?.fijada;
    let con = |f: fn(&mut PantallaNotas, &str, &mut Window, &mut Context<PantallaNotas>)| {
        let id = id.to_owned();
        con_ventana(cx, move |p, w, cx| f(p, &id, w, cx))
    };
    let (fijar, icono_fijar) = if fijada { ("Desfijar nota", i::PUSH_PIN_ROUNDED) } else { ("Fijar nota", i::PUSH_PIN_OUTLINED) };
    let opciones = vec![
        Opcion::new(fijar, con(|p, id, _, cx| p.cambiar(cx, |e| e.alternar_nota_fijada(id)))).con_icono(icono_fijar),
        Opcion::new("Editar nota", con(|p, id, w, cx| p.abrir(id, w, cx))).con_icono(i::EDIT_OUTLINED),
        Opcion::new("Crear una tarea", con(PantallaNotas::crear_tarea)).con_icono(i::TASK_ALT_ROUNDED).con_separador(),
        Opcion::new("Crear un proyecto", con(PantallaNotas::crear_proyecto)).con_icono(i::FOLDER_OPEN_ROUNDED),
        Opcion::new("Crear un evento", con(|p, id, _, cx| p.crear_evento(id, cx))).con_icono(i::CALENDAR_MONTH_ROUNDED),
        Opcion::new("Archivar", con(|p, id, _, cx| p.confirmar(Confirmar::Archivar(id.to_owned()), cx))).con_icono(i::INVENTORY_2_OUTLINED).con_separador(),
        Opcion::new("Eliminar", con(|p, id, _, cx| p.confirmar(Confirmar::Eliminar(id.to_owned()), cx))).con_icono(i::DELETE_OUTLINE_ROUNDED),
    ];
    Some(Menu::new(opciones, ancla, con_pantalla(cx, |p, cx| p.cerrar_menu(cx))))
}

/// «Archivar nota» o «Eliminar nota».
fn dialogo_confirmar(c: Confirmar, tema: &Tema, cx: &Context<PantallaNotas>) -> Dialogo {
    let (titulo, texto, boton_ok) = match &c {
        Confirmar::Archivar(_) => ("Archivar nota", "La nota dejará de aparecer en Notas.", "Archivar"),
        Confirmar::Eliminar(_) => ("Eliminar nota", "Esta nota se eliminará definitivamente.", "Eliminar"),
    };
    let cancelar = boton::texto("cancelar-confirmar-nota", "Cancelar", tema).on_click(cx.listener(|p, _, _, cx| p.quitar_encima(cx)));
    let aceptar = crate::editores::nota::relleno("aceptar-confirmar-nota", boton_ok, tema).on_click(cx.listener(move |p, _, _, cx| p.aceptar(c.clone(), cx)));
    Dialogo::new(titulo, dialogo::texto(texto, tema), con_pantalla(cx, |p, cx| p.quitar_encima(cx))).accion(cancelar).accion(aceptar)
}
