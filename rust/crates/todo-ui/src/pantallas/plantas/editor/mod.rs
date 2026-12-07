//! «Añadir planta» y «Editar planta» (`_PlantEditorDialog`).
//!
//! - `mod`: estado y acciones del editor.
//! - `piezas`: campos de texto y borradores de rutina.
//! - `guardar`: guardar la ficha, la imagen y las rutinas.
//! - `vista`: el marco (cabecera, imagen, cuerpo y pie).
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

mod guardar;
mod piezas;
mod vista;

use piezas::{borrador, campo};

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
