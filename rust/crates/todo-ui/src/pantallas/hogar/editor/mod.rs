//! «Añadir compra» y «Editar artículo» (`_HouseholdItemEditorDialog`).
//!
//! - `mod`: estado, guardado y el marco (cabecera, cuerpo y pie).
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

impl EditorObjeto {
    fn texto(campo: &Entity<Campo>, cx: &App) -> String {
        campo.read(cx).texto().to_owned()
    }

    /// Lo escrito en el formulario, listo para guardar.
    fn datos_objeto(&self, categoria: String, precio: Option<f64>, cx: &Context<Self>) -> DatosObjeto {
        DatosObjeto {
            nombre: Self::texto(&self.campos.nombre, cx),
            categoria,
            marca: Self::texto(&self.campos.marca, cx),
            modelo: Self::texto(&self.campos.modelo, cx),
            serie: Self::texto(&self.campos.serie, cx),
            ubicacion: Self::texto(&self.campos.ubicacion, cx),
            tienda: Self::texto(&self.campos.tienda, cx),
            precio,
            compra: self.compra,
            garantia: self.garantia,
            manual_web: Self::texto(&self.campos.manual_web, cx),
            etiquetas: leer_etiquetas(&Self::texto(&self.campos.etiquetas, cx)),
            notas: Self::texto(&self.campos.notas, cx),
        }
    }

    /// Copia la foto y los PDF nuevos a la carpeta de Hogar, los enlaza con
    /// el objeto `id` y cierra el editor.
    fn importar_archivos(&mut self, id: String, (nueva, manual, factura): (Option<Nueva>, Option<PathBuf>, Option<PathBuf>), cx: &mut Context<Self>) {
        cx.spawn(async move |editor, cx| {
            let clave = id.clone();
            let resultado = cx.background_executor().spawn(async move { importar(&clave, nueva, manual, factura) }).await;
            let _ = editor.update(cx, |e, cx| {
                let mut sobrantes = Vec::new();
                e.datos.update(cx, |d, cx| {
                    d.cambiar(cx, |es| {
                        if let Some((imagen, miniatura, sha)) = &resultado.imagen {
                            sobrantes.extend(es.poner_imagen_hogar(&id, imagen, miniatura, sha));
                        }
                        for (documento, ruta) in &resultado.documentos {
                            sobrantes.extend(es.poner_documento_hogar(&id, *documento, ruta));
                        }
                    })
                });
                sobrantes.iter().for_each(|r| imagenes::borrar(SECCION, r));
                if let Some(error) = resultado.error {
                    cx.emit(Aviso(format!("La ficha se guardó, pero no se pudo importar un recurso: {error}")));
                }
                e.guardando = false;
                cx.emit(Cerrar);
            });
        })
        .detach();
    }

    /// `_save`: valida, guarda la ficha y después la imagen y los PDF (en
    /// segundo plano). Si algo de eso falla, la ficha ya está guardada.
    fn guardar(&mut self, cx: &mut Context<Self>) {
        let texto_precio = Self::texto(&self.campos.precio, cx).trim().to_owned();
        let categoria = if self.editando() { self.categoria_elegida.clone() } else { Self::texto(&self.campos.categoria, cx) };
        self.errores = Errores {
            nombre: Self::texto(&self.campos.nombre, cx).trim().is_empty(),
            categoria: categoria.trim().is_empty(),
            precio: !texto_precio.is_empty() && leer_precio(&texto_precio).is_none(),
        };
        if self.errores.nombre || self.errores.categoria || self.errores.precio || self.guardando {
            cx.notify();
            return;
        }
        let datos = self.datos_objeto(categoria, leer_precio(&texto_precio), cx);
        let mut id = self.id.clone().unwrap_or_default();
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match &self.id {
                Some(actual) => e.editar_objeto_hogar(actual, &datos),
                None => id = e.crear_objeto_hogar(&datos),
            })
        });
        let (nueva, manual, factura) = (self.nueva.clone(), self.manual.clone(), self.factura.clone());
        if nueva.is_none() && manual.is_none() && factura.is_none() {
            cx.emit(Cerrar);
            return;
        }
        self.id = Some(id.clone());
        self.guardando = true;
        cx.notify();
        self.importar_archivos(id, (nueva, manual, factura), cx);
    }
}

/// Lo que se copió a la carpeta de Hogar.
struct Importado {
    imagen: Option<(String, String, String)>,
    documentos: Vec<(Documento, String)>,
    /// El primer error; lo anterior a él ya quedó guardado.
    error: Option<String>,
}

fn importar(id: &str, nueva: Option<Nueva>, manual: Option<PathBuf>, factura: Option<PathBuf>) -> Importado {
    let mut hecho = Importado { imagen: None, documentos: Vec::new(), error: None };
    if let Some(nueva) = nueva {
        match imagenes::importar(SECCION, id, &nueva.bytes) {
            Ok(g) => hecho.imagen = Some((g.imagen, g.miniatura, g.sha)),
            Err(e) => {
                hecho.error = Some(e.to_string());
                return hecho;
            }
        }
    }
    for (documento, ruta) in [(Documento::Manual, manual), (Documento::Factura, factura)] {
        let Some(ruta) = ruta else { continue };
        let copia = std::fs::read(&ruta)
            .map_err(|_| "No se encuentra el documento.".to_owned())
            .and_then(|bytes| imagenes::importar_pdf(SECCION, id, documento.carpeta(), &bytes));
        match copia {
            Ok(relativa) => hecho.documentos.push((documento, relativa)),
            Err(e) => {
                hecho.error = Some(e);
                return hecho;
            }
        }
    }
    hecho
}

impl Render for EditorObjeto {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let cuerpo = div()
            .flex_1()
            .min_h_0()
            .flex()
            .child(foto::panel(self, &tema, cx))
            .child(div().w(px(1.0)).h_full().flex_none().bg(tema.borde_pagina))
            .child(formulario::formulario(self, &tema, window, cx));
        let contenido = div()
            .size_full()
            .bg(tema.panel)
            .rounded(px(28.0))
            .flex()
            .flex_col()
            .child(cabecera(self.editando(), &tema, cx))
            .child(divisor(&tema).bg(tema.borde_pagina))
            .child(cuerpo)
            .child(divisor(&tema).bg(tema.borde_pagina))
            .child(pie(self, &tema, cx));
        let yo = cx.weak_entity();
        let cerrar: dialogo::Accion = std::rc::Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| e.cerrar(cx));
        });
        div()
            .child(dialogo::libre("editor-hogar", (ANCHO, ALTO), contenido, (cerrar, PRIORIDAD)).dibujar(window, cx))
            .children(formulario::menu(self, cx))
            .children(self.selector.as_ref().map(|(_, s)| s.clone()))
            .children(self.aviso.as_ref().map(|(t, _)| AvisoKit::new(t.clone())))
    }
}

/// Título, subtítulo y la cruz de cerrar.
fn cabecera(editando: bool, tema: &Tema, cx: &Context<EditorObjeto>) -> impl IntoElement {
    let (titulo, subtitulo) = if editando {
        ("Editar artículo", "Actualiza la ficha, sus documentos y la información de compra.")
    } else {
        ("Añadir compra", "Crea una ficha completa para guardar todo lo importante.")
    };
    let textos = div()
        .flex_1()
        .flex()
        .flex_col()
        .child(Texto::titular(titulo, tema.texto_fuerte))
        .child(div().h(px(5.0)))
        .child(Texto::cuerpo(subtitulo, tema.texto_suave));
    let cerrar = boton::de_icono("cerrar-editor-hogar", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    div().flex_none().flex().items_start().pt(px(22.0)).pl(px(26.0)).pr(px(18.0)).pb(px(18.0)).child(textos).child(cerrar)
}

/// Aviso de los documentos (al editar), «Cancelar» y guardar.
fn pie(e: &EditorObjeto, tema: &Tema, cx: &Context<EditorObjeto>) -> impl IntoElement {
    let izquierda = if e.editando() {
        div().flex_1().min_w_0().child(Texto::new("Los documentos solo se sustituyen si eliges otro archivo.", tema.texto_suave).tam(12.0).max_lineas(2))
    } else {
        div().flex_1()
    };
    let apagado = if e.guardando { 0.38 } else { 1.0 };
    let cancelar = boton::contorno("cancelar-hogar", tema)
        .opacity(apagado)
        .child(boton::etiqueta("Cancelar", tema.texto_fuerte))
        .on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    let texto = if e.editando() { "Guardar cambios" } else { "Añadir" };
    let guardar = boton::relleno_con_icono("guardar-hogar", i::CHECK_ROUNDED, texto, tema).opacity(apagado).on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
    div()
        .flex_none()
        .flex()
        .items_center()
        .pt(px(15.0))
        .px(px(22.0))
        .pb(px(17.0))
        .child(izquierda)
        .child(div().w(px(16.0)))
        .child(cancelar)
        .child(div().w(px(10.0)))
        .child(guardar)
}
