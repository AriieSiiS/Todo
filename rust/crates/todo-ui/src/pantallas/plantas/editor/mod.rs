//! «Añadir planta» y «Editar planta» (`_PlantEditorDialog`).
//!
//! - `mod`: estado, guardado y el marco (cabecera, imagen, cuerpo y pie).
//! - `formulario`: los campos de la derecha y los desplegables abiertos.
//! - `rutinas`: las tarjetas de «Rutinas automáticas».

mod formulario;
mod rutinas;

use chrono::{Duration, NaiveDate};
use gpui_kit::{
    div, prelude::*, px, App, AppContext, Context, Div, Entity, EventEmitter, FocusHandle, KeyDownEvent, MouseButton, ScrollHandle, Stateful, Window,
};
use todo_almacen::imagenes;
use todo_aplicacion::plantas::{leer_fuentes, rutina_de, BorradorRutina, DatosPlanta};
use todo_dominio::enumerados::{SeguridadGatos, TipoCuidado, TipoRecurrencia};
use todo_dominio::plantas::{Cuidados, Planta, RutinaPlanta};
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::{self, Hueco};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::{imagen, PRIORIDAD, SECCION};
use crate::datos::Datos;
use crate::editores::Cerrar;
use crate::pantallas::ropa::imagen::{del_portapapeles, elegir, Nueva};

const ANCHO: f32 = 1180.0;
const ALTO: f32 = 860.0;
const ANCHO_IMAGEN: f32 = 360.0;

/// Campos de texto de la ficha, en el orden de `_fields`.
#[derive(Clone, Copy)]
enum C {
    Nombre,
    Comun,
    Cientifico,
    Cultivar,
    Ubicacion,
    Descripcion,
    Luz,
    Riego,
    Humedad,
    Temperatura,
    Sustrato,
    Abonado,
    Poda,
    Propagacion,
    Trasplante,
    Problemas,
    NotasSeguridad,
    Fuentes,
    Etiquetas,
    Notas,
}

/// Etiqueta, líneas y pista de cada campo.
const CAMPOS: [(&str, usize, Option<&str>); 20] = [
    ("Nombre", 1, None),
    ("Nombre común", 1, None),
    ("Nombre científico", 1, None),
    ("Cultivar o variedad", 1, None),
    ("Ubicación", 1, None),
    ("Descripción", 3, None),
    ("Luz", 2, None),
    ("Riego", 2, None),
    ("Humedad", 2, None),
    ("Temperatura", 2, None),
    ("Sustrato", 2, None),
    ("Abonado", 2, None),
    ("Poda", 2, None),
    ("Propagación", 2, None),
    ("Trasplante", 2, None),
    ("Problemas frecuentes", 3, None),
    ("Información y precauciones", 3, None),
    ("Fuentes", 3, Some("Título | https://fuente.example\nUna fuente por línea")),
    ("Etiquetas", 1, Some("interior, fácil, segura")),
    ("Notas", 4, None),
];

/// Valores iniciales de los campos (vacíos al añadir).
fn valores(p: Option<&Planta>) -> [String; 20] {
    let Some(p) = p else { return Default::default() };
    let c = &p.cuidados;
    [
        &p.nombre,
        &p.nombre_comun,
        &p.nombre_cientifico,
        &p.cultivar,
        &p.ubicacion,
        &p.descripcion,
        &c.luz,
        &c.riego,
        &c.humedad,
        &c.temperatura,
        &c.sustrato,
        &c.abonado,
        &c.poda,
        &c.propagacion,
        &c.trasplante,
        &c.problemas,
        &p.notas_seguridad,
        &todo_aplicacion::plantas::escribir_fuentes(&p.fuentes),
        &p.etiquetas.join(", "),
        &p.notas,
    ]
    .map(String::clone)
}

/// Desplegable abierto.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Menu {
    Seguridad,
    Tipo(usize),
    Frecuencia(usize),
}

/// Fecha que se está eligiendo.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fecha {
    Adquirida,
    Rutina(usize),
}

/// Una rutina mientras se edita (`_PlantRoutineDraft`).
struct Borrador {
    id: Option<String>,
    tipo: TipoCuidado,
    titulo: Entity<Campo>,
    instrucciones: Entity<Campo>,
    primera: NaiveDate,
    frecuencia: TipoRecurrencia,
    intervalo: Entity<Campo>,
    meses: Entity<Campo>,
    activa: bool,
    medida_tipo: Medida,
    medida_frecuencia: Medida,
    /// «Escribe un título».
    sin_titulo: bool,
}

pub struct EditorPlanta {
    datos: Entity<Datos>,
    /// `None` al añadir (hasta que se guarda).
    id: Option<String>,
    editando: bool,
    campos: Vec<Entity<Campo>>,
    seguridad: SeguridadGatos,
    medida_seguridad: Medida,
    adquirida: Option<NaiveDate>,
    rutinas: Vec<Borrador>,
    menu: Option<Menu>,
    selector: Option<Entity<SelectorFecha>>,
    /// Imagen guardada (ruta relativa) y la nueva sin guardar.
    imagen: String,
    nueva: Option<Nueva>,
    sin_nombre: bool,
    guardando: bool,
    aviso: Option<(String, u32)>,
    foco_foto: FocusHandle,
    desplazamiento: ScrollHandle,
}

impl EventEmitter<Cerrar> for EditorPlanta {}

impl EditorPlanta {
    pub fn new(datos: Entity<Datos>, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let planta = id.as_deref().and_then(|id| datos.read(cx).espacio.planta(id).cloned());
        let campos = valores(planta.as_ref())
            .into_iter()
            .zip(CAMPOS)
            .map(|(valor, (etiqueta, lineas, pista))| campo(valor, (etiqueta, pista), (lineas, lineas), window, cx))
            .collect();
        let rutinas = planta.as_ref().map(|p| p.rutinas.iter().map(|r| borrador(Some(r), window, cx)).collect()).unwrap_or_default();
        Self {
            datos,
            editando: id.is_some(),
            id,
            campos,
            seguridad: planta.as_ref().map(|p| p.seguridad).unwrap_or_default(),
            medida_seguridad: Medida::default(),
            adquirida: planta.as_ref().and_then(|p| p.adquirida.as_ref().map(|f| f.dia())),
            rutinas,
            menu: None,
            selector: None,
            imagen: planta.as_ref().map(|p| p.imagen.clone()).unwrap_or_default(),
            nueva: None,
            sin_nombre: false,
            guardando: false,
            aviso: None,
            foco_foto: cx.focus_handle(),
            desplazamiento: ScrollHandle::new(),
        }
    }

    fn campo(&self, c: C) -> &Entity<Campo> {
        &self.campos[c as usize]
    }

    fn texto(&self, c: C, cx: &App) -> String {
        self.campo(c).read(cx).texto().trim().to_owned()
    }

    fn cerrar(&mut self, cx: &mut Context<Self>) {
        if !self.guardando {
            cx.emit(Cerrar);
        }
    }

    /// `SnackBar` de cuatro segundos dentro del editor.
    fn avisar(&mut self, texto: String, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |(_, n)| n + 1);
        self.aviso = Some((texto, numero));
        cx.notify();
        cx.spawn(async move |editor, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = editor.update(cx, |e, cx| {
                if e.aviso.as_ref().is_some_and(|(_, n)| *n == numero) {
                    e.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn elegir_imagen(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |editor, cx| {
            let Some(elegida) = elegir(cx).await else { return };
            let _ = editor.update(cx, |e, cx| match elegida {
                Ok(nueva) => {
                    e.nueva = Some(nueva);
                    cx.notify();
                }
                Err(error) => e.avisar(error.to_owned(), cx),
            });
        })
        .detach();
    }

    fn pegar_imagen(&mut self, cx: &mut Context<Self>) {
        match del_portapapeles(cx) {
            Ok(nueva) => {
                self.nueva = Some(nueva);
                cx.notify();
            }
            Err(error) => self.avisar(error.to_owned(), cx),
        }
    }

    fn anadir_rutina(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let nueva = borrador(None, window, cx);
        self.rutinas.push(nueva);
        cx.notify();
    }

    /// `showDatePicker`: la adquisición entre 1950 y 2100; la primera fecha
    /// de una rutina desde hace un año.
    fn abrir_fecha(&mut self, cual: Fecha, cx: &mut Context<Self>) {
        let hoy = self.datos.read(cx).espacio.ahora().date();
        let ultima = NaiveDate::from_ymd_opt(2100, 1, 1).unwrap_or(hoy);
        let (actual, primera) = match cual {
            Fecha::Adquirida => (self.adquirida.unwrap_or(hoy), NaiveDate::from_ymd_opt(1950, 1, 1).unwrap_or(hoy)),
            Fecha::Rutina(n) => (self.rutinas.get(n).map_or(hoy, |r| r.primera), hoy - Duration::days(365)),
        };
        let selector = cx.new(|cx| SelectorFecha::new(actual.clamp(primera, ultima), primera, ultima, hoy, cx));
        cx.subscribe(&selector, move |e, _, evento: &EventoFecha, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                match cual {
                    Fecha::Adquirida => e.adquirida = Some(*dia),
                    Fecha::Rutina(n) => {
                        if let Some(r) = e.rutinas.get_mut(n) {
                            r.primera = *dia;
                        }
                    }
                }
            }
            e.selector = None;
            cx.notify();
        })
        .detach();
        self.selector = Some(selector);
        cx.notify();
    }
}

/// Campo de texto con su etiqueta y sus líneas (mínimo, máximo).
fn campo<T: 'static>(
    valor: String,
    (etiqueta, pista): (&'static str, Option<&'static str>),
    (minimo, maximo): (usize, usize),
    window: &mut Window,
    cx: &mut Context<T>,
) -> Entity<Campo> {
    let tema = Tema::actual(cx);
    let entidad = cx.new(|cx| {
        let c = Campo::new(valor, Estilo::campo(&tema), window, cx).lineas(minimo, Some(maximo)).etiqueta(etiqueta);
        match pista {
            Some(p) => c.pista(p),
            None => c,
        }
    });
    cx.subscribe(&entidad, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
    entidad
}

/// Borrador de una rutina guardada, o uno nuevo (riego cada 7 días desde hoy).
fn borrador(rutina: Option<&RutinaPlanta>, window: &mut Window, cx: &mut Context<EditorPlanta>) -> Borrador {
    let hoy = chrono::Local::now().date_naive();
    let texto = |f: fn(&RutinaPlanta) -> String| rutina.map(f).unwrap_or_default();
    let meses = texto(|r| r.recurrencia.meses_activos.iter().map(i64::to_string).collect::<Vec<_>>().join(", "));
    let intervalo = rutina.map_or_else(|| "7".to_owned(), |r| r.recurrencia.intervalo.to_string());
    Borrador {
        id: rutina.map(|r| r.id.clone()),
        tipo: rutina.map_or(TipoCuidado::Riego, |r| r.tipo),
        titulo: campo(texto(|r| r.titulo.clone()), ("Título de la tarea", None), (1, 1), window, cx),
        instrucciones: campo(texto(|r| r.instrucciones.clone()), ("Instrucciones", None), (2, 3), window, cx),
        primera: rutina.map_or(hoy, |r| r.primera.dia()),
        frecuencia: rutina.map_or(TipoRecurrencia::CadaXDias, |r| r.recurrencia.tipo),
        intervalo: campo(intervalo, ("Intervalo", None), (1, 1), window, cx),
        meses: campo(meses, ("Meses activos opcionales", Some("4, 5, 6, 7, 8, 9")), (1, 1), window, cx),
        activa: rutina.is_none_or(|r| r.activa),
        medida_tipo: Medida::default(),
        medida_frecuencia: Medida::default(),
        sin_titulo: false,
    }
}

impl EditorPlanta {
    /// `_save`: valida, guarda la ficha (y sus tareas) y después la imagen
    /// en segundo plano. Si la imagen falla, la ficha ya está guardada.
    fn guardar(&mut self, cx: &mut Context<Self>) {
        if self.guardando {
            return;
        }
        self.sin_nombre = self.texto(C::Nombre, cx).is_empty();
        for r in &mut self.rutinas {
            r.sin_titulo = r.titulo.read(cx).texto().trim().is_empty();
        }
        if self.sin_nombre || self.rutinas.iter().any(|r| r.sin_titulo) {
            cx.notify();
            return;
        }
        let datos = self.datos_planta(cx);
        let mut id = self.id.clone().unwrap_or_default();
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match &self.id {
                Some(actual) => e.editar_planta(actual, datos),
                None => id = e.crear_planta(datos),
            })
        });
        self.id = Some(id.clone());
        let Some(nueva) = self.nueva.clone() else {
            cx.emit(Cerrar);
            return;
        };
        self.guardando = true;
        cx.notify();
        self.guardar_imagen(id, nueva, cx);
    }

    /// Copia la imagen nueva en segundo plano y cierra; si falla, avisa.
    fn guardar_imagen(&mut self, id: String, nueva: Nueva, cx: &mut Context<Self>) {
        cx.spawn(async move |editor, cx| {
            let clave = id.clone();
            let copia = cx.background_executor().spawn(async move { imagenes::importar(SECCION, &clave, &nueva.bytes) }).await;
            let _ = editor.update(cx, |e, cx| {
                e.guardando = false;
                match copia {
                    Ok(g) => {
                        let mut sobran = Vec::new();
                        e.datos.update(cx, |d, cx| d.cambiar(cx, |es| sobran = es.poner_imagen_planta(&id, &g.imagen, &g.miniatura, &g.sha)));
                        sobran.iter().for_each(|r| imagenes::borrar(SECCION, r));
                        cx.emit(Cerrar);
                    }
                    Err(error) => e.avisar(format!("No se pudo guardar la imagen: {error}"), cx),
                }
            });
        })
        .detach();
    }

    fn datos_planta(&self, cx: &App) -> DatosPlanta {
        let t = |c: C| self.texto(c, cx);
        let rutinas = self.rutinas.iter().map(|r| rutina(r, cx)).collect();
        DatosPlanta {
            nombre: t(C::Nombre),
            nombre_comun: t(C::Comun),
            nombre_cientifico: t(C::Cientifico),
            cultivar: t(C::Cultivar),
            ubicacion: t(C::Ubicacion),
            adquirida: self.adquirida,
            descripcion: t(C::Descripcion),
            cuidados: Cuidados {
                luz: t(C::Luz),
                riego: t(C::Riego),
                humedad: t(C::Humedad),
                temperatura: t(C::Temperatura),
                sustrato: t(C::Sustrato),
                abonado: t(C::Abonado),
                poda: t(C::Poda),
                propagacion: t(C::Propagacion),
                trasplante: t(C::Trasplante),
                problemas: t(C::Problemas),
            },
            seguridad: self.seguridad,
            notas_seguridad: t(C::NotasSeguridad),
            fuentes: leer_fuentes(&t(C::Fuentes)),
            rutinas,
            etiquetas: t(C::Etiquetas).split(',').map(|e| e.trim().to_owned()).filter(|e| !e.is_empty()).collect(),
            notas: t(C::Notas),
        }
    }
}

impl Render for EditorPlanta {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let cuerpo = div()
            .flex_1()
            .min_h_0()
            .flex()
            .child(panel_imagen(self, &tema, cx))
            .child(div().w(px(1.0)).h_full().flex_none().bg(tema.borde_pagina))
            .child(formulario::formulario(self, &tema, window, cx));
        let contenido = div()
            .size_full()
            .bg(tema.panel)
            .flex()
            .flex_col()
            .child(cabecera(self, &tema, cx))
            .child(divisor(&tema).bg(tema.borde_pagina))
            .child(cuerpo)
            .child(divisor(&tema).bg(tema.borde_pagina))
            .child(pie(self, &tema, cx));
        let yo = cx.weak_entity();
        let cerrar: dialogo::Accion = std::rc::Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| e.cerrar(cx));
        });
        let hueco = Hueco::con_margen(ANCHO, ALTO, 28.0, (28.0, 22.0));
        div()
            .child(dialogo::libre("editor-planta", hueco, contenido, (cerrar, PRIORIDAD)).dibujar(window, cx))
            .children(formulario::menu(self, cx))
            .children(self.selector.clone())
            .children(self.aviso.as_ref().map(|(t, _)| Aviso::new(t.clone())))
    }
}

/// Título, subtítulo y la cruz de cerrar.
fn cabecera(e: &EditorPlanta, tema: &Tema, cx: &Context<EditorPlanta>) -> Div {
    let titulo = if e.editando { "Editar planta" } else { "Añadir planta" };
    let textos = div()
        .flex_1()
        .flex()
        .flex_col()
        .child(Texto::titular(titulo, tema.texto_fuerte))
        .child(Texto::cuerpo("La ficha genera y mantiene sus tareas de cuidado automáticamente.", tema.texto_suave));
    let cerrar = boton::de_icono("cerrar-editor-planta", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    div().flex_none().flex().items_center().pt(px(20.0)).pl(px(26.0)).pr(px(16.0)).pb(px(16.0)).child(textos).child(cerrar)
}

/// `_imagePanel`: la vista previa y «Elegir imagen» y «Pegar imagen»; Ctrl+V
/// pega tras pulsar en la zona.
fn panel_imagen(e: &EditorPlanta, tema: &Tema, cx: &Context<EditorPlanta>) -> Stateful<Div> {
    let vista = match &e.nueva {
        Some(nueva) => nueva.dibujar(tema),
        None if !e.imagen.is_empty() => imagen::contenida(&e.imagen),
        None => imagen::pendiente().into_any_element(),
    };
    let elegir =
        boton::contorno_icono_tinta("elegir-imagen-planta", i::IMAGE_OUTLINED, "Elegir imagen", tema).on_click(cx.listener(|e, _, _, cx| e.elegir_imagen(cx)));
    let pegar = boton::contorno_icono_tinta("pegar-imagen-planta", i::CONTENT_PASTE_ROUNDED, "Pegar imagen", tema)
        .on_click(cx.listener(|e, _, _, cx| e.pegar_imagen(cx)));
    let botones = div().flex().flex_wrap().justify_center().gap(px(8.0)).child(elegir).child(pegar);
    div()
        .id("imagen-planta")
        .track_focus(&e.foco_foto)
        .w(px(ANCHO_IMAGEN))
        .flex_none()
        .h_full()
        .bg(argb(0xFFE8_EFE3))
        .p(px(20.0))
        .flex()
        .flex_col()
        .on_mouse_down(MouseButton::Left, cx.listener(|e, _, window, cx| window.focus(&e.foco_foto, cx)))
        .on_key_down(cx.listener(|e, ev: &KeyDownEvent, _, cx| {
            if ev.keystroke.key == "v" && ev.keystroke.modifiers.control {
                cx.stop_propagation();
                e.pegar_imagen(cx);
            }
        }))
        .child(div().flex_1().min_h_0().child(vista))
        .child(div().h(px(14.0)).flex_none())
        .child(botones)
}

/// «Cancelar» y «Guardar cambios» o «Añadir planta», a la derecha.
fn pie(e: &EditorPlanta, tema: &Tema, cx: &Context<EditorPlanta>) -> Div {
    let apagado = if e.guardando { 0.38 } else { 1.0 };
    let cancelar = boton::contorno("cancelar-planta", tema)
        .opacity(apagado)
        .child(boton::etiqueta("Cancelar", tema.texto_fuerte))
        .on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    let texto = if e.editando { "Guardar cambios" } else { "Añadir planta" };
    let guardar = boton::relleno_con_icono("guardar-planta", i::CHECK_ROUNDED, texto, tema).opacity(apagado).on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
    div().flex_none().flex().items_center().justify_end().pt(px(12.0)).px(px(20.0)).pb(px(16.0)).child(cancelar).child(div().w(px(10.0))).child(guardar)
}

/// La rutina que queda con lo escrito en su borrador.
fn rutina(r: &Borrador, cx: &App) -> RutinaPlanta {
    let (titulo, instrucciones) = (r.titulo.read(cx).texto().to_owned(), r.instrucciones.read(cx).texto().to_owned());
    let (intervalo, meses) = (r.intervalo.read(cx).texto().to_owned(), r.meses.read(cx).texto().to_owned());
    rutina_de(&BorradorRutina {
        id: r.id.clone(),
        tipo: r.tipo,
        titulo: &titulo,
        instrucciones: &instrucciones,
        primera: r.primera,
        frecuencia: r.frecuencia,
        intervalo: &intervalo,
        meses: &meses,
        activa: r.activa,
    })
}
