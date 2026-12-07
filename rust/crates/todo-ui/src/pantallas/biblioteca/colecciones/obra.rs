//! Ficha de una obra del catálogo (`_ColeccionObraDialog`), con el aspecto
//! de la de Biblioteca: título; la portada con sus datos, el estado
//! y la fecha prevista; y abajo Cerrar, Quitar, el enlace, Anterior /
//! Siguiente y Ver o Añadir. Las flechas del teclado pasan de obra (del
//! último se vuelve al primero).

use std::rc::Rc;

use chrono::NaiveTime;
use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, KeyDownEvent, Stateful, Window};
use todo_aplicacion::biblioteca::colecciones::{dia_de_salida, es_tomo, estado_obra, estado_tomo, obra_en_biblioteca};
use todo_aplicacion::biblioteca::{ficha, textos};
use todo_aplicacion::Espacio;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::EstadoBiblioteca;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Ancla, Medida, Menu, Opcion};
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, dialogo, globo, iconos as i, Tema};

use super::super::editor::Modo;
use super::super::ficha_pie::{secundario, verde};
use super::super::ficha_ui::linea_con;
use super::super::{comun, PantallaBiblioteca};
use super::catalogo;

const ANCHO: f32 = 1040.0;
pub const PRIORIDAD: usize = 8;

/// La obra abierta y la lista por la que se pasa.
pub struct ObraAbierta {
    pub lista: Rc<Vec<ElementoBiblioteca>>,
    pub indice: usize,
    /// Se abrió desde las quitadas: el botón la recupera.
    pub quitada: bool,
    pub menu_estado: Option<Ancla>,
}

impl ObraAbierta {
    pub fn new(lista: Rc<Vec<ElementoBiblioteca>>, indice: usize, quitada: bool) -> Self {
        Self { lista, indice, quitada, menu_estado: None }
    }

    fn obra(&self) -> Option<&ElementoBiblioteca> {
        self.lista.get(self.indice)
    }
}

pub fn dialogo(p: &PantallaBiblioteca, window: &mut Window, cx: &Context<PantallaBiblioteca>) -> Option<AnyElement> {
    let a = p.colecciones.detalle.as_ref()?.obra.as_ref()?;
    let obra = a.obra()?;
    let e = &p.datos.read(cx).espacio;
    let tema = Tema::actual(cx);
    let contenido = div()
        .track_focus(&p.foco_ficha)
        .on_key_down(cx.listener(|p, ev: &KeyDownEvent, _, cx| match ev.keystroke.key.as_str() {
            "left" => p.mover_obra(-1, true, cx),
            "right" => p.mover_obra(1, true, cx),
            _ => {}
        }))
        .size_full()
        .flex()
        .flex_col()
        .child(cabecera(obra, &tema, cx))
        .child(divisor(&tema))
        .child(cuerpo(obra, e, &tema, cx))
        .child(divisor(&tema))
        .child(pie(a, obra, e, cx));
    let yo = cx.weak_entity();
    let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.cerrar_obra(cx));
    });
    let alto = 640f32.min(f32::from(window.viewport_size().height) - 60.0);
    let hueco = dialogo::Hueco::con_margen(ANCHO, alto, 18.0, (36.0, 30.0));
    Some(dialogo::libre("coleccion-obra", hueco, contenido, (cerrar, PRIORIDAD)).dibujar(window, cx))
}

/// Icono del tipo y título.
fn cabecera(obra: &ElementoBiblioteca, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let titulo = Texto::new(comun::titulo_obra(obra).to_owned(), tema.texto_fuerte)
        .tam(23.0)
        .alto(1.2)
        .peso(800)
        .max_lineas(2)
        .seleccionable(format!("titulo-coleccion-{}", obra.id));
    div()
        .flex_none()
        .pl(px(28.0))
        .pr(px(24.0))
        .pt(px(22.0))
        .pb(px(18.0))
        .flex()
        .items_center()
        .child(Icono::new(comun::icono(obra.tipo), comun::color(obra.tipo)).tam(30.0))
        .child(div().w(px(14.0)).flex_none())
        .child(div().flex_1().min_w_0().flex().items_center().gap(px(8.0)).child(div().min_w_0().child(titulo)).children(comun::chapa_entrega(obra, false, cx)))
}

/// La portada de 244 × 366 y los datos, como en Biblioteca pero sin el
/// progreso de lectura.
fn cuerpo(obra: &ElementoBiblioteca, e: &Espacio, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let enlazada = obra_en_biblioteca(e, obra);
    let fuente = enlazada.and_then(|f| f.portada.as_deref()).or(obra.portada.as_deref());
    let portada = div().w(px(244.0)).h(px(366.0)).flex_none().rounded(px(10.0)).overflow_hidden().child(comun::portada_de(fuente, obra.tipo, 34.0, 10.0));
    let mut columna = div().flex_1().min_w_0().flex().flex_col();
    let ficha = enlazada.unwrap_or(obra);
    for (etiqueta, valor) in ficha::campos(ficha, None).into_iter().filter(|(c, _)| *c != "Progreso" && (*c != "Capítulos" || es_tomo(obra))) {
        let valor = if etiqueta == "Estado" { selector_estado(obra, estado_obra(e, obra), cx).into_any_element() } else { texto(etiqueta, valor, tema) };
        columna = columna.child(linea_con(etiqueta, valor, tema)).child(div().h(px(6.0)));
    }
    if let Some(fecha) = catalogo().fecha_prevista(obra) {
        columna = columna.child(linea_con("Fecha prevista de salida", fecha_prevista(obra, fecha, e, cx), tema)).child(div().h(px(6.0)));
    }
    let fila = div().flex().items_start().child(portada).child(div().w(px(24.0)).flex_none()).child(columna);
    let lista = div().id("coleccion-obra-cuerpo").absolute().inset_0().overflow_y_scroll().px(px(28.0)).py(px(18.0)).child(fila);
    div().relative().flex_1().min_h_0().child(lista).into_any_element()
}

fn texto(id: &'static str, valor: String, tema: &Tema) -> AnyElement {
    Texto::new(if valor.is_empty() { "-".into() } else { valor }, tema.texto_fuerte).tam(14.0).peso(700).max_lineas(2).seleccionable(id).into_any_element()
}

/// Fecha prevista y campana de aviso a las 10:00 cuando el día es exacto.
fn fecha_prevista(obra: &ElementoBiblioteca, fecha: &str, e: &Espacio, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let tema = Tema::actual(cx);
    let titulo = format!("Sale «{}»", obra.titulo);
    let creado = e.estado.tareas.iter().any(|t| t.titulo == titulo);
    let dia = dia_de_salida(fecha).filter(|d| d.and_time(NaiveTime::MIN) > e.ahora());
    let boton = dia.map(|dia| {
        if creado {
            return div()
                .id("coleccion-aviso-creado")
                .size(px(28.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(Icono::new(i::NOTIFICATIONS_ACTIVE_ROUNDED, tema.acento).tam(18.0))
                .tooltip(globo::de("Aviso creado"));
        }
        let descripcion = format!("Fecha prevista de salida de {}.", obra.titulo);
        let titulo = titulo.clone();
        boton::de_icono_tam("coleccion-obra-aviso", i::NOTIFICATIONS_NONE_ROUNDED, tema.acento, 18.0)
            .size(px(28.0))
            .tooltip(globo::de("Avisarme ese día"))
            .on_click(cx.listener(move |p, _, _, cx| {
                let cuando = dia.and_time(NaiveTime::from_hms_opt(10, 0, 0).unwrap_or(NaiveTime::MIN));
                p.cambiar(cx, |e| {
                    e.crear_tarea_simple(&titulo, &descripcion, cuando);
                });
            }))
    });
    let texto = Texto::new(if fecha.is_empty() { "-".to_owned() } else { fecha.to_owned() }, tema.texto_fuerte).tam(14.0).peso(700);
    div().flex().items_center().gap(px(6.0)).child(div().min_w_0().child(texto.seleccionable("fecha-prevista"))).children(boton).into_any_element()
}

/// `_ColeccionEstadoSelector`: pastilla con el estado (o «Sin añadir») que
/// abre el menú de estados.
fn selector_estado(obra: &ElementoBiblioteca, estado: Option<EstadoBiblioteca>, cx: &Context<PantallaBiblioteca>) -> Div {
    let tema = Tema::actual(cx);
    let (fondo, tinta) = match estado {
        Some(EstadoBiblioteca::Pendiente) => (argb(0xFFEC_EFF3), argb(0xFF68_7384)),
        Some(EstadoBiblioteca::EnCurso) => (argb(0xFFFF_EFD9), argb(0xFFC7_7721)),
        Some(EstadoBiblioteca::Completado) => (argb(0xFFDC_ECCF), argb(0xFF4E_703B)),
        None => (tema.panel, tema.texto_suave),
    };
    let rotulo = if es_tomo(obra) { estado_tomo(estado) } else { estado.map_or("Sin añadir", |s| textos::estado_singular(Some(s))) };
    let medida = Medida::default();
    let capa = medida.capa();
    let mut pastilla = div()
        .id("coleccion-estado-selector")
        .relative()
        .pl(px(10.0))
        .pr(px(4.0))
        .py(px(1.0))
        .flex()
        .items_center()
        .rounded_full()
        .bg(fondo)
        .cursor_pointer()
        .child(Texto::new(rotulo, tinta).tam(13.0).alto(1.2).peso(700))
        .child(Icono::new(i::ARROW_DROP_DOWN_ROUNDED, tinta).tam(18.0))
        .child(capa)
        .on_click(cx.listener(move |p, _, _, cx| p.con_obra(cx, |a| a.menu_estado = Some(medida.ancla()))));
    if estado.is_none() {
        pastilla = pastilla.border_1().border_color(tema.borde_panel);
    }
    div().flex().child(pastilla)
}

/// Cerrar, Quitar o Recuperar, el enlace, Anterior / Siguiente y la acción
/// verde.
fn pie(a: &ObraAbierta, obra: &ElementoBiblioteca, e: &Espacio, cx: &Context<PantallaBiblioteca>) -> Div {
    let tema = Tema::actual(cx);
    let cerrar = secundario("coleccion-obra-cerrar", (None, None), "Cerrar", &tema).on_click(cx.listener(|p, _, _, cx| p.cerrar_obra(cx)));
    let enlace = ficha::enlace_externo(obra.enlace.as_deref()).map(|enlace| {
        let rotulo = ficha::nombre_ficha_externa(obra.tipo);
        secundario("coleccion-obra-enlace", (Some((i::OPEN_IN_NEW_ROUNDED, 18.0)), None), rotulo, &tema)
            .tooltip(globo::de(format!("Abrir en {rotulo}")))
            .on_click(move |_, _, cx| cx.open_url(&enlace))
    });
    let editar = obra.clone();
    let editar = secundario("coleccion-obra-editar", (Some((i::EDIT_OUTLINED, 18.0)), None), "Editar", &tema)
        .tooltip(globo::de("Editar portada y datos"))
        .on_click(cx.listener(move |p, _, window, cx| {
            p.cerrar_obra(cx);
            p.editar_obra_coleccion(&editar, window, cx);
        }));
    div()
        .flex_none()
        .pl(px(28.0))
        .pr(px(28.0))
        .pt(px(16.0))
        .pb(px(18.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .child(cerrar)
        .child(quitar(a, obra, &tema, cx))
        .children(enlace)
        .child(div().flex_1())
        .children(anterior_siguiente(a, &tema, cx))
        .child(accion(obra, e, cx))
        .child(editar)
}

/// «Quitar» de la colección o, si ya está quitada, «Recuperar».
fn quitar(a: &ObraAbierta, obra: &ElementoBiblioteca, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Stateful<Div> {
    let (icono, rotulo, ayuda) = if a.quitada {
        (i::UNDO_ROUNDED, "Recuperar", "Recuperar en la colección")
    } else {
        (i::VISIBILITY_OFF_OUTLINED, "Quitar", "Quitar de la colección")
    };
    let quitar = obra.clone();
    secundario("coleccion-obra-quitar", (Some((icono, 18.0)), None), rotulo, tema).tooltip(globo::de(ayuda)).on_click(cx.listener(move |p, _, _, cx| {
        p.cerrar_obra(cx);
        p.alternar_obra(&quitar, cx);
    }))
}

/// «Anterior» y «Siguiente», si hay obra antes o después.
fn anterior_siguiente(a: &ObraAbierta, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Vec<Stateful<Div>> {
    let mut botones = Vec::new();
    if a.indice > 0 {
        let anterior = secundario("coleccion-obra-anterior", (Some((i::CHEVRON_LEFT_ROUNDED, 20.0)), None), "Anterior", tema);
        botones.push(anterior.px(px(24.0)).on_click(cx.listener(|p, _, _, cx| p.mover_obra(-1, false, cx))));
    }
    if a.indice + 1 < a.lista.len() {
        let siguiente = secundario("coleccion-obra-siguiente", (None, Some((i::CHEVRON_RIGHT_ROUNDED, 20.0))), "Siguiente", tema);
        botones.push(siguiente.px(px(24.0)).on_click(cx.listener(|p, _, _, cx| p.mover_obra(1, false, cx))));
    }
    botones
}

/// La acción verde: «Ver en Biblioteca» si ya está, si no «Añadir a Biblioteca».
fn accion(obra: &ElementoBiblioteca, e: &Espacio, cx: &Context<PantallaBiblioteca>) -> Stateful<Div> {
    if let Some(item) = obra_en_biblioteca(e, obra) {
        let id = item.id.clone();
        return verde("coleccion-obra-accion", i::LOCAL_LIBRARY_ROUNDED, "Ver en Biblioteca").on_click(cx.listener(move |p, _, window, cx| {
            p.cerrar_obra(cx);
            p.abrir_ficha(&id, Rc::from([id.clone()]), window, cx);
        }));
    }
    let anadir = obra.clone();
    verde("coleccion-obra-accion", i::ADD_ROUNDED, "Añadir a Biblioteca")
        .on_click(cx.listener(move |p, _, window, cx| p.estado_obra_coleccion(&anadir, (EstadoBiblioteca::Pendiente, true), window, cx)))
}

impl PantallaBiblioteca {
    pub(super) fn abrir_obra_coleccion(&mut self, abierta: ObraAbierta, window: &mut Window, cx: &mut Context<Self>) {
        self.con_detalle(cx, |d| d.obra = Some(abierta));
        window.focus(&self.foco_ficha, cx);
    }

    fn cerrar_obra(&mut self, cx: &mut Context<Self>) {
        self.con_detalle(cx, |d| d.obra = None);
    }

    fn con_obra(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut ObraAbierta)) {
        self.con_detalle(cx, |d| {
            if let Some(a) = &mut d.obra {
                cambio(a);
            }
        });
    }

    /// Anterior o Siguiente; con las flechas, del último se pasa al primero.
    fn mover_obra(&mut self, paso: isize, ciclico: bool, cx: &mut Context<Self>) {
        self.con_obra(cx, |a| {
            let total = a.lista.len() as isize;
            let nuevo = a.indice as isize + paso;
            if ciclico && total >= 2 {
                a.indice = nuevo.rem_euclid(total) as usize;
            } else if (0..total).contains(&nuevo) {
                a.indice = nuevo as usize;
            }
            a.menu_estado = None;
        });
    }

    /// `_editarObraColeccion`: la obra que ya está en Biblioteca se edita en
    /// su ficha; si no, se guardan los cambios como propios del catálogo.
    pub(super) fn editar_obra_coleccion(&mut self, obra: &ElementoBiblioteca, window: &mut Window, cx: &mut Context<Self>) {
        let enlazada = obra_en_biblioteca(&self.datos.read(cx).espacio, obra).map(|i| i.id.clone());
        if let Some(id) = enlazada {
            self.editar_obra(&id, false, window, cx);
            return;
        }
        let Some(id) = self.colecciones.detalle.as_ref().map(|d| d.id.clone()) else { return };
        let clave = obra.claves_catalogo.first().cloned().unwrap_or_else(|| format!("{id}/{}", obra.id));
        self.abrir_editor(Modo::Catalogo { clave, obra: Box::new(obra.clone()) }, (obra.tipo, obra.estado), window, cx);
    }
}

/// El menú de la pastilla: los tres estados, con la marca en el actual.
pub fn capas(p: &PantallaBiblioteca, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let Some(a) = p.colecciones.detalle.as_ref().and_then(|d| d.obra.as_ref()) else { return Vec::new() };
    let (Some(ancla), Some(obra)) = (a.menu_estado, a.obra()) else { return Vec::new() };
    let actual = estado_obra(&p.datos.read(cx).espacio, obra);
    let tomo = es_tomo(obra);
    let yo = cx.weak_entity();
    let opciones = EstadoBiblioteca::TODOS.iter().map(|&s| {
        let (yo, obra) = (yo.clone(), obra.clone());
        let rotulo = if tomo { estado_tomo(Some(s)) } else { textos::estado_singular(Some(s)) };
        Opcion::new(rotulo, move |window, cx| {
            let _ = yo.update(cx, |p, cx| {
                p.con_obra(cx, |a| a.menu_estado = None);
                p.estado_obra_coleccion(&obra, (s, true), window, cx);
            });
        })
        .marcada(Some(s) == actual)
    });
    let opciones: Vec<Opcion> = opciones.collect();
    let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
        let _ = yo.update(cx, |p, cx| p.con_obra(cx, |a| a.menu_estado = None));
    };
    let alto = match ancla {
        Ancla::Boton(b) => f32::from(b.size.height),
        Ancla::Raton(_) => 0.0,
    };
    vec![Menu::new(opciones, ancla, cerrar).desplazado(alto + 2.0, None).sobre(PRIORIDAD + 2).into_any_element()]
}
