//! «Añadir compra» y «Editar artículo» (`_HouseholdItemEditorDialog`).
//!
//! - `mod`: estado y acciones del editor.
//! - `guardar`: guardar el artículo y copiar sus archivos.
//! - `vista`: el marco (cabecera, cuerpo y pie).
//! - `foto`: la imagen de la izquierda, «Elegir imagen» y «Pegar imagen».
//! - `formulario`: los campos de la derecha, las fechas y los PDF.

mod formulario;
mod foto;

use std::path::PathBuf;

use chrono::{Duration, NaiveDate};
use gpui_kit::{div, prelude::*, px, App, AppContext, Context, Entity, EventEmitter, FocusHandle, PathPromptOptions, ScrollHandle, Window};
use todo_almacen::imagenes;
use todo_aplicacion::hogar::{leer_etiquetas, leer_precio, DatosObjeto, Documento};
use todo_ui_kit::aviso::Aviso as AvisoKit;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, dialogo, iconos as i, Tema};

use super::imagen::SECCION;
use crate::datos::Datos;
use crate::editores::Cerrar;
use crate::pantallas::ropa::imagen::Nueva;

mod guardar;
mod vista;

const ANCHO: f32 = 1120.0;
const ALTO: f32 = 820.0;
const PRIORIDAD: usize = 10;

/// Aviso que se ve en la página después de cerrar el editor.
pub struct Aviso(pub String);

/// Fecha que se está eligiendo.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fecha {
    Compra,
    Garantia,
}

pub struct EditorObjeto {
    datos: Entity<Datos>,
    /// `None` al añadir.
    id: Option<String>,
    campos: Campos,
    /// Categoría elegida al editar y las de la lista.
    categoria_elegida: String,
    categorias: Vec<String>,
    compra: Option<NaiveDate>,
    garantia: Option<NaiveDate>,
    selector: Option<(Fecha, Entity<SelectorFecha>)>,
    /// Imagen guardada (ruta relativa) y la nueva sin guardar.
    imagen: String,
    nueva: Option<Nueva>,
    nombre_nueva: Option<String>,
    manual: Option<PathBuf>,
    factura: Option<PathBuf>,
    tiene_manual: bool,
    tiene_factura: bool,
    errores: Errores,
    menu_categoria: bool,
    medida_categoria: Medida,
    guardando: bool,
    aviso: Option<(String, u32)>,
    foco_foto: FocusHandle,
    desplazamiento: ScrollHandle,
}

#[derive(Default)]
struct Errores {
    nombre: bool,
    categoria: bool,
    precio: bool,
}

/// Los campos de texto del editor.
struct Campos {
    nombre: Entity<Campo>,
    /// Campo de texto al añadir; al editar se elige de la lista.
    categoria: Entity<Campo>,
    marca: Entity<Campo>,
    modelo: Entity<Campo>,
    serie: Entity<Campo>,
    ubicacion: Entity<Campo>,
    tienda: Entity<Campo>,
    precio: Entity<Campo>,
    manual_web: Entity<Campo>,
    etiquetas: Entity<Campo>,
    notas: Entity<Campo>,
}

impl Campos {
    fn new(o: Option<&todo_dominio::hogar::ObjetoHogar>, window: &mut Window, cx: &mut Context<EditorObjeto>) -> Self {
        let tema = Tema::actual(cx);
        let texto = |f: fn(&todo_dominio::hogar::ObjetoHogar) -> String| o.map(f).unwrap_or_default();
        let mut campo = |texto: &str, etiqueta: &'static str, pista: Option<&'static str>, cx: &mut Context<EditorObjeto>| {
            let entidad = cx.new(|cx| {
                let c = Campo::new(texto, Estilo::campo(&tema), window, cx).etiqueta(etiqueta);
                match pista {
                    Some(p) => c.pista(p),
                    None => c,
                }
            });
            cx.subscribe(&entidad, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
            entidad
        };
        let nombre = campo(&texto(|o| o.nombre.clone()), "Nombre", None, cx);
        let categoria = campo(&texto(|o| o.categoria.clone()), "Categoría", None, cx);
        let marca = campo(&texto(|o| o.marca.clone()), "Marca", None, cx);
        let modelo = campo(&texto(|o| o.modelo.clone()), "Modelo", None, cx);
        let serie = campo(&texto(|o| o.serie.clone()), "Número de serie", None, cx);
        let ubicacion = campo(&texto(|o| o.ubicacion.clone()), "Ubicación", Some("Cocina, salón, despacho…"), cx);
        let tienda = campo(&texto(|o| o.tienda.clone()), "Tienda", None, cx);
        let precio = campo(&texto(|o| o.precio.map(|p| format!("{p:.2}")).unwrap_or_default()), "Precio", None, cx);
        let manual_web = campo(&texto(|o| o.manual_web.clone()), "Fuente oficial del manual", Some("https://fabricante.com/manual.pdf"), cx);
        let etiquetas = campo(&texto(|o| o.etiquetas.join(", ")), "Etiquetas", Some("wifi, bajo consumo, mantenimiento anual"), cx);
        let notas = cx.new(|cx| {
            Campo::new(texto(|o| o.notas.clone()), Estilo::campo(&tema), window, cx)
                .etiqueta("Notas")
                .pista("Accesorios, consumibles, incidencias o cuidados…")
                .lineas(3, Some(5))
        });
        cx.subscribe(&notas, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        Self { nombre, categoria, marca, modelo, serie, ubicacion, tienda, precio, manual_web, etiquetas, notas }
    }
}

impl EventEmitter<Cerrar> for EditorObjeto {}
impl EventEmitter<Aviso> for EditorObjeto {}

impl EditorObjeto {
    pub fn new(datos: Entity<Datos>, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let objeto = id.as_deref().and_then(|id| datos.read(cx).espacio.objeto_hogar(id).cloned());
        let categorias = datos.read(cx).espacio.categorias_editor_hogar(objeto.as_ref().map(|o| o.categoria.as_str()));
        let o = objeto.as_ref();
        let texto = |f: fn(&todo_dominio::hogar::ObjetoHogar) -> String| o.map(f).unwrap_or_default();
        let campos = Campos::new(o, window, cx);
        campos.nombre.update(cx, |c, cx| c.enfocar(window, cx));
        Self {
            datos,
            id,
            campos,
            categoria_elegida: texto(|o| o.categoria.clone()),
            categorias,
            compra: o.and_then(|o| o.compra.as_ref().map(|f| f.dia())),
            garantia: o.and_then(|o| o.garantia.as_ref().map(|f| f.dia())),
            selector: None,
            imagen: texto(|o| o.imagen.clone()),
            nueva: None,
            nombre_nueva: None,
            manual: None,
            factura: None,
            tiene_manual: o.is_some_and(|o| o.tiene_manual()),
            tiene_factura: o.is_some_and(|o| o.tiene_factura()),
            errores: Errores::default(),
            menu_categoria: false,
            medida_categoria: Medida::default(),
            guardando: false,
            aviso: None,
            foco_foto: cx.focus_handle(),
            desplazamiento: ScrollHandle::new(),
        }
    }

    fn editando(&self) -> bool {
        self.id.is_some()
    }

    fn cerrar(&mut self, cx: &mut Context<Self>) {
        if !self.guardando {
            cx.emit(Cerrar);
        }
    }

    /// `SnackBar` de 4 segundos dentro del editor.
    fn avisar(&mut self, texto: impl Into<String>, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |(_, n)| n + 1);
        self.aviso = Some((texto.into(), numero));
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
        if self.guardando {
            return;
        }
        let opciones = PathPromptOptions { files: true, directories: false, multiple: false, prompt: None };
        let respuesta = cx.prompt_for_paths(opciones);
        cx.spawn(async move |editor, cx| {
            let Some(ruta) = respuesta.await.ok().and_then(Result::ok).flatten().and_then(|r| r.into_iter().next()) else { return };
            let extension = ruta.extension().and_then(|e| e.to_str()).map(str::to_lowercase).unwrap_or_default();
            let nueva = ["png", "jpg", "jpeg", "webp"].contains(&extension.as_str()).then(|| std::fs::read(&ruta).ok().and_then(Nueva::new)).flatten();
            let _ = editor.update(cx, |e, cx| match nueva {
                Some(nueva) => {
                    e.nueva = Some(nueva);
                    e.nombre_nueva = ruta.file_name().map(|n| n.to_string_lossy().into_owned());
                    cx.notify();
                }
                None => e.avisar("El archivo seleccionado no es una imagen.", cx),
            });
        })
        .detach();
    }

    fn pegar_imagen(&mut self, cx: &mut Context<Self>) {
        if self.guardando {
            return;
        }
        match crate::pantallas::ropa::imagen::del_portapapeles(cx) {
            Ok(nueva) => {
                self.nueva = Some(nueva);
                self.nombre_nueva = None;
                self.avisar("Imagen pegada.", cx);
            }
            Err(texto) => self.avisar(texto, cx),
        }
    }

    fn elegir_pdf(&mut self, documento: Documento, cx: &mut Context<Self>) {
        if self.guardando {
            return;
        }
        let opciones = PathPromptOptions { files: true, directories: false, multiple: false, prompt: None };
        let respuesta = cx.prompt_for_paths(opciones);
        cx.spawn(async move |editor, cx| {
            let Some(ruta) = respuesta.await.ok().and_then(Result::ok).flatten().and_then(|r| r.into_iter().next()) else { return };
            if !ruta.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("pdf")) {
                return;
            }
            let _ = editor.update(cx, |e, cx| {
                match documento {
                    Documento::Manual => e.manual = Some(ruta),
                    Documento::Factura => e.factura = Some(ruta),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// `showDatePicker` entre 1990 y dentro de diez años.
    fn abrir_fecha(&mut self, cual: Fecha, cx: &mut Context<Self>) {
        let hoy = self.datos.read(cx).espacio.ahora().date();
        let primera = NaiveDate::from_ymd_opt(1990, 1, 1).unwrap_or(hoy);
        let ultima = hoy + Duration::days(3650);
        let actual = match cual {
            Fecha::Compra => self.compra,
            Fecha::Garantia => self.garantia,
        };
        let inicial = actual.unwrap_or(hoy).clamp(primera, ultima);
        let selector = cx.new(|cx| SelectorFecha::new(inicial, primera, ultima, hoy, cx));
        cx.subscribe(&selector, move |e, _, evento: &EventoFecha, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                e.poner_fecha(cual, Some(*dia));
            }
            e.selector = None;
            cx.notify();
        })
        .detach();
        self.selector = Some((cual, selector));
        cx.notify();
    }

    fn poner_fecha(&mut self, cual: Fecha, dia: Option<NaiveDate>) {
        match cual {
            Fecha::Compra => self.compra = dia,
            Fecha::Garantia => self.garantia = dia,
        }
    }
}
