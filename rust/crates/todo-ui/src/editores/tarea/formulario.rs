//! Formulario del editor: título, categorías, proyecto, fecha y hora,
//! prioridad y duración, y repetición (`_buildTaskForm`).

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, Entity, SharedString, Window};
use todo_aplicacion::formato;
use todo_dominio::enumerados::{EstadoProyecto, PrioridadTarea, TipoRecurrencia};
use todo_ui_kit::campo::Campo;
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::segmentado::segmentado;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{chip, iconos, marco, Tema};

use super::{avisos, subtareas, Abierto, EditorTarea};
use crate::editores::etiqueta;

const DURACIONES: [i64; 5] = [15, 30, 45, 60, 90];
const REPETICIONES: [(TipoRecurrencia, &str); 6] = [
    (TipoRecurrencia::Ninguna, "Sin repetición"),
    (TipoRecurrencia::Diaria, "Diaria"),
    (TipoRecurrencia::Semanal, "Semanal"),
    (TipoRecurrencia::CadaXDias, "Cada X días"),
    (TipoRecurrencia::Mensual, "Cada X meses"),
    (TipoRecurrencia::Anual, "Anual"),
];

pub(super) fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

/// Etiqueta, 6 px y el control.
pub(super) fn seccion(texto: &'static str, control: impl IntoElement, tema: &Tema) -> Div {
    div().flex().flex_col().child(etiqueta(texto, tema)).child(hueco(6.0)).child(control)
}

/// Caja con un `Campo` dentro; el borde cambia con el foco.
pub(super) fn caja_de_campo(campo: &Entity<Campo>, icono: Option<char>, final_: Option<AnyElement>, window: &Window, cx: &Context<EditorTarea>) -> Div {
    let tema = Tema::actual(cx);
    let enfocado = campo.read(cx).enfocado(window);
    marco::campo(&tema, enfocado, icono, campo.clone(), final_)
}

pub(super) fn formulario(e: &EditorTarea, window: &mut Window, cx: &mut Context<EditorTarea>) -> Div {
    let tema = Tema::actual(cx);
    let mut f = div().flex().flex_col();
    if e.de_planta {
        f = f.child(aviso_de_planta()).child(hueco(18.0));
    }
    f.child(seccion("Título de la tarea", caja_de_campo(&e.titulo, None, None, window, cx), &tema))
        .child(hueco(18.0))
        .child(categorias(e, &tema, cx))
        .child(hueco(18.0))
        .child(seccion("Proyecto (opcional)", proyecto(e, &tema, cx), &tema))
        .child(hueco(18.0))
        .child(dos_columnas(fecha(e, &tema, cx), hora(e, &tema, cx), 12.0))
        .child(hueco(18.0))
        .child(dos_columnas(seccion("Prioridad", prioridad(e, &tema, cx), &tema), seccion("Duración estimada (opcional)", duracion(e, &tema, cx), &tema), 12.0))
        .child(hueco(18.0))
        .child(seccion("Repetición", repeticion(e, &tema, cx), &tema))
        .children(e.con_intervalo().then(|| div().child(hueco(10.0)).child(intervalo(e, &tema, window, cx))))
        .child(hueco(18.0))
        .child(subtareas::subtareas(e, &tema, cx))
        .child(hueco(18.0))
        .child(subtareas::notas(e, &tema, window, cx))
        .child(hueco(18.0))
        .child(avisos::seccion(e, &tema, cx))
}

pub(super) fn dos_columnas(a: impl IntoElement, b: impl IntoElement, separacion: f32) -> Div {
    div().flex().items_start().child(div().flex_1().min_w_0().child(a)).child(div().w(px(separacion)).flex_none()).child(div().flex_1().min_w_0().child(b))
}

/// Aviso de las rutinas de plantas.
fn aviso_de_planta() -> Div {
    div()
        .w_full()
        .p(px(14.0))
        .rounded(px(16.0))
        .bg(argb(0xFFE8_F1E4))
        .child(Texto::cuerpo("Esta rutina se gestiona desde la ficha de la planta. Aquí solo se guardarán la hora y los avisos que añadas.", argb(0xFF23_201B)))
}

fn categorias(e: &EditorTarea, tema: &Tema, cx: &mut Context<EditorTarea>) -> Div {
    let espacio = &e.datos.read(cx).espacio;
    let chips: Vec<_> = espacio
        .estado
        .categorias
        .iter()
        .filter(|c| c.activa)
        .map(|c| {
            let elegida = e.categorias.contains(&c.id);
            let id = c.id.clone();
            chip::de_color(SharedString::from(format!("categoria-{}", c.id)), c.nombre.clone(), argb(c.color), elegida, tema).on_click(cx.listener(
                move |e, _, _, cx| {
                    if !e.categorias.contains(&id) {
                        e.categorias.push(id.clone());
                    } else {
                        e.categorias.retain(|c| c != &id);
                    }
                    cx.notify();
                },
            ))
        })
        .collect();
    div().flex().flex_col().child(etiqueta("Categorías", tema)).child(hueco(8.0)).child(div().flex().flex_wrap().gap(px(chip::SEPARACION)).children(chips))
}

/// Opciones del proyecto: «Sin proyecto» y los activos.
fn opciones_proyecto(e: &EditorTarea, cx: &Context<EditorTarea>) -> (Vec<Opcion>, Vec<Option<String>>) {
    let espacio = &e.datos.read(cx).espacio;
    let mut opciones = vec![Opcion::texto("Sin proyecto")];
    let mut ids = vec![None];
    for p in espacio.estado.proyectos.iter().filter(|p| p.estado == EstadoProyecto::Activo) {
        let icono = char::from_u32(p.icono).unwrap_or(iconos::LABEL_ROUNDED);
        opciones.push(Opcion::con_icono(icono, argb(p.color), p.nombre.clone()));
        ids.push(Some(p.id.clone()));
    }
    (opciones, ids)
}

fn indice_proyecto(e: &EditorTarea, ids: &[Option<String>]) -> usize {
    ids.iter().position(|id| *id == e.proyecto).unwrap_or(0)
}

/// Campo de lista que abre el menú `abre`, mostrando `opcion` (con icono).
fn desplegable(e: &EditorTarea, abre: Abierto, (opcion, icono): (&Opcion, Option<char>), tema: &Tema, cx: &mut Context<EditorTarea>) -> impl IntoElement {
    let (id, medida) = match abre {
        Abierto::Proyecto => ("proyecto", &e.medidas.proyecto),
        Abierto::Duracion => ("duracion", &e.medidas.duracion),
        Abierto::Repeticion => ("repeticion", &e.medidas.repeticion),
    };
    desplegable::campo(id, opcion, icono, medida, tema).on_click(cx.listener(move |e, _, _, cx| e.abrir(Some(abre), cx)))
}

fn proyecto(e: &EditorTarea, tema: &Tema, cx: &mut Context<EditorTarea>) -> impl IntoElement {
    let (opciones, ids) = opciones_proyecto(e, cx);
    let actual = opciones[indice_proyecto(e, &ids)].clone();
    desplegable(e, Abierto::Proyecto, (&actual, None), tema, cx)
}

fn duracion(e: &EditorTarea, tema: &Tema, cx: &mut Context<EditorTarea>) -> impl IntoElement {
    let actual = Opcion::texto(format!("{} min", e.duracion));
    desplegable(e, Abierto::Duracion, (&actual, Some(iconos::TIMELAPSE_ROUNDED)), tema, cx)
}

fn repeticion(e: &EditorTarea, tema: &Tema, cx: &mut Context<EditorTarea>) -> impl IntoElement {
    let texto = REPETICIONES.iter().find(|(t, _)| *t == e.recurrencia).map_or("Sin repetición", |(_, s)| s);
    desplegable(e, Abierto::Repeticion, (&Opcion::texto(texto), Some(iconos::AUTORENEW_ROUNDED)), tema, cx)
}

type Abrir = fn(&mut EditorTarea, &mut Window, &mut Context<EditorTarea>);

/// `_pickerField`: etiqueta y caja con icono que abre un selector.
fn selector((id, etiqueta_, icono): (&'static str, &'static str, char), valor: String, abrir: Abrir, tema: &Tema, cx: &mut Context<EditorTarea>) -> Div {
    let caja = div()
        .id(id)
        .cursor_pointer()
        .child(marco::campo(tema, false, Some(icono), Texto::cuerpo(valor, tema.texto_fuerte).una_linea(), None))
        .on_click(cx.listener(move |e, _, window, cx| abrir(e, window, cx)));
    seccion(etiqueta_, caja, tema)
}

fn fecha(e: &EditorTarea, tema: &Tema, cx: &mut Context<EditorTarea>) -> Div {
    selector(("fecha", "Fecha", iconos::CALENDAR_TODAY_OUTLINED), formato::fecha_larga(e.fecha), EditorTarea::abrir_fecha, tema, cx)
}

fn hora(e: &EditorTarea, tema: &Tema, cx: &mut Context<EditorTarea>) -> Div {
    let momento = e.fecha.and_time(e.hora);
    let valor = if formato::tiene_hora(momento) { formato::hora(momento) } else { "Sin hora".to_owned() };
    selector(("hora", "Hora", iconos::SCHEDULE_ROUNDED), valor, EditorTarea::abrir_hora, tema, cx)
}

fn prioridad(e: &EditorTarea, tema: &Tema, cx: &mut Context<EditorTarea>) -> impl IntoElement {
    let elegida = match e.prioridad {
        PrioridadTarea::Baja => 0,
        PrioridadTarea::Media => 1,
        PrioridadTarea::Alta | PrioridadTarea::Urgente => 2,
    };
    let editor = cx.weak_entity();
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut gpui_kit::App| {
        let prioridad = [PrioridadTarea::Baja, PrioridadTarea::Media, PrioridadTarea::Alta][n];
        let _ = editor.update(cx, |e, cx| {
            e.prioridad = prioridad;
            cx.notify();
        });
    });
    segmentado("prioridad", &["Baja", "Media", "Alta"], elegida, al_elegir, tema)
}

/// Campo «Cada N días/meses» con etiqueta flotante, ayuda y error.
fn intervalo(e: &EditorTarea, tema: &Tema, window: &Window, cx: &Context<EditorTarea>) -> Div {
    let mensual = e.recurrencia == TipoRecurrencia::Mensual;
    let enfocado = e.intervalo.read(cx).enfocado(window);
    let (etiqueta_, sufijo) = if mensual { ("Número de meses", "\u{a0}meses") } else { ("Número de días", "\u{a0}días") };
    let afijo = |t: &'static str| Texto::new(t, tema.m3_variante).tam(16.0).espaciado(0.5).una_linea();
    let contenido = div().flex().items_center().child(afijo("Cada\u{a0}")).child(div().flex_1().min_w_0().child(e.intervalo.clone())).child(afijo(sufijo));
    let color_etiqueta = match (e.error_intervalo.is_some(), enfocado) {
        (true, _) => tema.peligro,
        (false, true) => tema.m3_primario,
        (false, false) => tema.m3_variante,
    };
    let mut caja = marco::campo(tema, enfocado, Some(iconos::EVENT_REPEAT_ROUNDED), contenido, None);
    if e.error_intervalo.is_some() {
        caja = caja.child(div().absolute().top_0().left_0().size_full().rounded(px(marco::RADIO)).border_1().border_color(tema.peligro));
    }
    let flotante = div()
        .absolute()
        .top(px(-9.0))
        .left(px(12.0))
        .px(px(4.0))
        .bg(tema.panel)
        .child(Texto::new(etiqueta_, color_etiqueta).tam(12.0).alto(1.5).espaciado(0.4).una_linea());
    let (ayuda, color) = match e.error_intervalo {
        Some(error) => (error, tema.peligro),
        None => ("La tarea se repetirá con este intervalo.", tema.m3_variante),
    };
    div()
        .flex()
        .flex_col()
        .child(div().relative().child(caja).child(flotante))
        .child(div().pt(px(4.0)).px(px(16.0)).child(Texto::new(ayuda, color).tam(12.0).alto(1.33).espaciado(0.4)))
}

/// Menú del desplegable abierto, dibujado encima de todo.
pub(super) fn desplegable_abierto(e: &EditorTarea, cx: &mut Context<EditorTarea>) -> Option<AnyElement> {
    let abierto = e.abierto?;
    let editor = cx.weak_entity();
    let cerrar = {
        let editor = editor.clone();
        Rc::new(move |_: &mut Window, cx: &mut gpui_kit::App| {
            let _ = editor.update(cx, |e, cx| e.abrir(None, cx));
        })
    };
    let (opciones, elegida, medida): (Vec<Opcion>, usize, &Medida) = match abierto {
        Abierto::Proyecto => {
            let (opciones, ids) = opciones_proyecto(e, cx);
            (opciones, indice_proyecto(e, &ids), &e.medidas.proyecto)
        }
        Abierto::Duracion => (
            DURACIONES.iter().map(|d| Opcion::texto(format!("{d} min"))).collect(),
            DURACIONES.iter().position(|d| *d == e.duracion).unwrap_or(1),
            &e.medidas.duracion,
        ),
        Abierto::Repeticion => (
            REPETICIONES.iter().map(|(_, t)| Opcion::texto(*t)).collect(),
            REPETICIONES.iter().position(|(t, _)| *t == e.recurrencia).unwrap_or(0),
            &e.medidas.repeticion,
        ),
    };
    let ids = opciones_proyecto(e, cx).1;
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut gpui_kit::App| {
        let ids = ids.clone();
        let _ = editor.update(cx, |e, cx| {
            match abierto {
                Abierto::Proyecto => e.proyecto = ids.get(n).cloned().flatten(),
                Abierto::Duracion => e.duracion = DURACIONES[n],
                Abierto::Repeticion => e.elegir_repeticion(REPETICIONES[n].0, cx),
            }
            cx.notify();
        });
    });
    Some(desplegable::Menu::new(opciones, elegida, medida.limites(), al_elegir, cerrar).into_any_element())
}

impl EditorTarea {
    /// Al pasar a «Cada X días» el intervalo sube a 2 como mínimo.
    fn elegir_repeticion(&mut self, tipo: TipoRecurrencia, cx: &mut Context<Self>) {
        self.recurrencia = tipo;
        if tipo == TipoRecurrencia::CadaXDias && self.leer_intervalo(cx).is_none() {
            self.intervalo.update(cx, |c, cx| c.poner_texto("2", cx));
        }
        self.error_intervalo = None;
    }
}
