//! Editor de prendas (`_WardrobeItemEditorDialog`).
//!
//! - `mod`: estado, guardado y el marco (cabecera, cuerpo y pie).
//! - `foto`: la imagen de la izquierda y sus botones.
//! - `formulario`: los campos de la derecha.
//! - `eleccion`: «Elegir colores», «Elegir temporadas» y «Elegir ocasiones».

mod eleccion;
mod formulario;
mod foto;

use gpui_kit::{div, prelude::*, px, App, AppContext, Context, Entity, EventEmitter, FocusHandle, ScrollHandle, Window};
use todo_almacen::ropa_imagenes::{self, Guardada};
use todo_aplicacion::ropa_cambios::{nuevo_id_prenda, DatosPrenda};
use todo_aplicacion::ropa_taxonomia::{normalizar_categoria, normalizar_colores, normalizar_ocasiones, normalizar_temporadas, CATEGORIAS};
use todo_dominio::ropa::{EstadoLavado, Prenda};
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, dialogo, iconos as i, Tema};

use super::imagen::Nueva;
use crate::datos::Datos;
use crate::editores::Cerrar;
use eleccion::Eleccion;

const ANCHO: f32 = 1040.0;
const ALTO: f32 = 780.0;
pub(super) const PRIORIDAD: usize = 10;

/// El editor pide borrar la prenda (la página confirma).
pub struct Borrar(pub String);

/// Imagen que se ve en el editor.
#[derive(Clone)]
enum Foto {
    /// La guardada (ruta relativa) o ninguna.
    Guardada(String),
    Nueva(Nueva),
}

/// Lista desplegable abierta.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lista {
    Categoria,
    Lavado,
}

pub struct EditorPrenda {
    datos: Entity<Datos>,
    id: String,
    nueva: bool,
    nombre: Entity<Campo>,
    material: Entity<Campo>,
    etiqueta: Entity<Campo>,
    precio: Entity<Campo>,
    categoria: String,
    /// Categorías del desplegable (con la antigua de la prenda si no está).
    categorias: Vec<String>,
    colores: Vec<String>,
    temporadas: Vec<String>,
    ocasiones: Vec<String>,
    etiquetas: Vec<String>,
    lavado: EstadoLavado,
    favorita: bool,
    foto: Foto,
    /// Imagen que tenía la prenda al abrir el editor.
    original: String,
    quitar_imagen: bool,
    error_nombre: bool,
    error_precio: bool,
    menu: Option<Lista>,
    medida_categoria: Medida,
    medida_lavado: Medida,
    medida_material: Medida,
    /// Tras elegir una sugerencia de material no se vuelven a ver hasta escribir.
    material_elegido: bool,
    eleccion: Option<Eleccion>,
    guardando: bool,
    aviso: Option<(String, u32)>,
    foco_foto: FocusHandle,
    desplazamiento: ScrollHandle,
}

impl EventEmitter<Cerrar> for EditorPrenda {}
impl EventEmitter<Borrar> for EditorPrenda {}

impl EditorPrenda {
    pub fn new(datos: Entity<Datos>, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let prenda: Option<Prenda> = id.as_deref().and_then(|id| datos.read(cx).espacio.prenda(id).cloned());
        let p = prenda.clone().unwrap_or_default();
        let campo = |texto: String, etiqueta: &'static str, window: &mut Window, cx: &mut Context<Self>| {
            let entidad = cx.new(|cx| Campo::new(texto, Estilo::campo(&tema), window, cx).etiqueta(etiqueta));
            cx.subscribe(&entidad, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
            entidad
        };
        let nombre = campo(p.nombre.clone(), "Nombre", window, cx);
        let material = cx.new(|cx| Campo::new(p.material.clone(), Estilo::campo(&tema), window, cx).etiqueta("Material").pista("Algodón, cuero, lino…"));
        cx.subscribe(&material, |e, _, ev: &EventoCampo, cx| {
            if *ev == EventoCampo::Cambio {
                e.material_elegido = false;
            }
            cx.notify();
        })
        .detach();
        let etiqueta = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).pista("Añadir etiqueta"));
        cx.subscribe(&etiqueta, |e, _, ev: &EventoCampo, cx| {
            if *ev == EventoCampo::Enviar {
                e.anadir_etiqueta(cx);
            }
        })
        .detach();
        let precio = campo(p.precio.map(texto_precio).unwrap_or_default(), "Precio", window, cx);
        nombre.update(cx, |c, cx| c.enfocar(window, cx));
        Self::con_campos(datos, prenda, [nombre, material, etiqueta, precio], cx)
    }

    /// El editor con sus campos ya hechos y lo demás sacado de la prenda.
    fn con_campos(datos: Entity<Datos>, prenda: Option<Prenda>, [nombre, material, etiqueta, precio]: [Entity<Campo>; 4], cx: &mut Context<Self>) -> Self {
        let p = prenda.clone().unwrap_or_default();
        let categorias = todo_aplicacion::ropa_taxonomia::categorias_con_antigua(prenda.as_ref().map(|p| p.categoria.as_str()));
        let categoria = if prenda.is_some() { normalizar_categoria(&p.categoria) } else { CATEGORIAS[0].to_owned() };
        Self {
            datos,
            id: prenda.as_ref().map_or_else(nuevo_id_prenda, |p| p.id.clone()),
            nueva: prenda.is_none(),
            nombre,
            material,
            etiqueta,
            precio,
            categoria,
            categorias,
            colores: normalizar_colores(p.colores.iter().map(String::as_str)),
            temporadas: normalizar_temporadas(p.temporadas.iter().map(String::as_str)),
            ocasiones: normalizar_ocasiones(p.ocasiones.iter().map(String::as_str)),
            etiquetas: p.etiquetas.clone(),
            lavado: p.lavado,
            favorita: p.favorita,
            foto: Foto::Guardada(p.imagen.clone()),
            original: p.imagen.clone(),
            quitar_imagen: false,
            error_nombre: false,
            error_precio: false,
            menu: None,
            medida_categoria: Medida::default(),
            medida_lavado: Medida::default(),
            medida_material: Medida::default(),
            material_elegido: false,
            eleccion: None,
            guardando: false,
            aviso: None,
            foco_foto: cx.focus_handle(),
            desplazamiento: ScrollHandle::new(),
        }
    }

    fn cerrar(&mut self, cx: &mut Context<Self>) {
        if !self.guardando {
            cx.emit(Cerrar);
        }
    }

    /// `SnackBar` de 4 segundos.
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

    /// `_addTag`: sin repetir (sin mirar mayúsculas).
    fn anadir_etiqueta(&mut self, cx: &mut Context<Self>) {
        let valor = self.etiqueta.read(cx).texto().trim().to_owned();
        if valor.is_empty() {
            return;
        }
        if !self.etiquetas.iter().any(|t| t.to_lowercase() == valor.to_lowercase()) {
            self.etiquetas.push(valor);
        }
        self.etiqueta.update(cx, |c, cx| c.poner_texto("", cx));
        cx.notify();
    }

    fn poner_foto(&mut self, nueva: Nueva, cx: &mut Context<Self>) {
        self.foto = Foto::Nueva(nueva);
        self.quitar_imagen = false;
        cx.notify();
    }

    fn tiene_imagen(&self) -> bool {
        match &self.foto {
            Foto::Nueva(_) => true,
            Foto::Guardada(ruta) => !self.quitar_imagen && !ruta.is_empty(),
        }
    }

    fn elegir_imagen(&mut self, cx: &mut Context<Self>) {
        if self.guardando {
            return;
        }
        cx.spawn(async move |editor, cx| {
            let Some(resultado) = super::imagen::elegir(cx).await else { return };
            let _ = editor.update(cx, |e, cx| match resultado {
                Ok(nueva) => e.poner_foto(nueva, cx),
                Err(texto) => e.avisar(texto, cx),
            });
        })
        .detach();
    }

    fn pegar_imagen(&mut self, cx: &mut Context<Self>) {
        if self.guardando {
            return;
        }
        match super::imagen::del_portapapeles(cx) {
            Ok(nueva) => {
                self.poner_foto(nueva, cx);
                self.avisar("Imagen pegada.", cx);
            }
            Err(texto) => self.avisar(texto, cx),
        }
    }

    fn quitar_imagen(&mut self, cx: &mut Context<Self>) {
        self.foto = Foto::Guardada(self.original.clone());
        self.quitar_imagen = true;
        cx.notify();
    }
}

fn texto_precio(precio: f64) -> String {
    // Como `double.toString()` de Dart: 12.0 se escribe «12.0».
    if precio.fract() == 0.0 {
        format!("{precio:.1}")
    } else {
        precio.to_string()
    }
}

fn leer_precio(texto: &str) -> Option<f64> {
    texto.trim().replace(',', ".").parse::<f64>().ok()
}

impl EditorPrenda {
    /// `_save`: valida, guarda la imagen nueva (en segundo plano) y la ficha.
    fn guardar(&mut self, cx: &mut Context<Self>) {
        let texto_precio = self.precio.read(cx).texto().trim().to_owned();
        self.error_nombre = self.nombre.read(cx).texto().trim().is_empty();
        self.error_precio = !texto_precio.is_empty() && leer_precio(&texto_precio).is_none();
        if self.error_nombre || self.error_precio || self.guardando {
            cx.notify();
            return;
        }
        self.anadir_etiqueta(cx);
        let datos = DatosPrenda {
            nombre: self.nombre.read(cx).texto().to_owned(),
            categoria: self.categoria.clone(),
            material: self.material.read(cx).texto().to_owned(),
            colores: self.colores.clone(),
            temporadas: self.temporadas.clone(),
            ocasiones: self.ocasiones.clone(),
            etiquetas: self.etiquetas.clone(),
            lavado: self.lavado,
            favorita: self.favorita,
            precio: leer_precio(&texto_precio),
            imagen: None,
            quitar_imagen: self.quitar_imagen,
        };
        let Foto::Nueva(nueva) = self.foto.clone() else {
            self.aplicar(datos, cx);
            return;
        };
        self.guardando = true;
        cx.notify();
        let (id, categoria) = (self.id.clone(), self.categoria.clone());
        cx.spawn(async move |editor, cx| {
            let resultado = cx.background_executor().spawn(async move { ropa_imagenes::importar_prenda(&id, &nueva.bytes, &categoria) }).await;
            let _ = editor.update(cx, |e, cx| {
                e.guardando = false;
                match resultado {
                    Ok(Guardada { imagen, miniatura, sha }) => e.aplicar(DatosPrenda { imagen: Some((imagen, miniatura, sha)), ..datos }, cx),
                    Err(error) => e.avisar(format!("No se pudo guardar la prenda: {error}"), cx),
                }
            });
        })
        .detach();
    }

    fn aplicar(&mut self, datos: DatosPrenda, cx: &mut Context<Self>) {
        let id = self.id.clone();
        let mut sobrantes = Vec::new();
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| sobrantes = e.guardar_prenda(Some(&id), &datos).1));
        for ruta in sobrantes {
            ropa_imagenes::borrar(&ruta);
        }
        cx.emit(Cerrar);
    }
}

impl Render for EditorPrenda {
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
            .child(cabecera(self.nueva, &tema, cx))
            .child(divisor(&tema).bg(tema.borde_pagina))
            .child(cuerpo)
            .child(divisor(&tema).bg(tema.borde_pagina))
            .child(pie(self, &tema, cx));
        let yo = cx.weak_entity();
        let cerrar: dialogo::Accion = std::rc::Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| e.cerrar(cx));
        });
        div()
            .child(dialogo::libre("editor-prenda", (ANCHO, ALTO), contenido, (cerrar, PRIORIDAD)).dibujar(window, cx))
            .children(formulario::menus(self, &tema, window, cx))
            .children(eleccion::dialogo(self, &tema, cx))
            .children(self.aviso.as_ref().map(|(t, _)| Aviso::new(t.clone())))
    }
}

/// Título, subtítulo y la cruz de cerrar.
fn cabecera(nueva: bool, tema: &Tema, cx: &Context<EditorPrenda>) -> impl IntoElement {
    let (titulo, subtitulo) = if nueva {
        ("Añadir prenda", "Completa la ficha y añade una imagen si quieres.")
    } else {
        ("Editar prenda", "Actualiza la ficha completa sin perder de vista la prenda.")
    };
    let textos = div()
        .flex_1()
        .flex()
        .flex_col()
        .child(Texto::titular(titulo, tema.texto_fuerte))
        .child(div().h(px(5.0)))
        .child(Texto::cuerpo(subtitulo, tema.texto_suave));
    let cerrar = boton::de_icono("cerrar-editor-prenda", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    div().flex_none().flex().items_start().pt(px(22.0)).pl(px(26.0)).pr(px(18.0)).pb(px(18.0)).child(textos).child(cerrar)
}

/// «Eliminar prenda» a la izquierda; «Cancelar» y guardar a la derecha.
fn pie(e: &EditorPrenda, tema: &Tema, cx: &Context<EditorPrenda>) -> impl IntoElement {
    let borrar = (!e.nueva).then(|| {
        let id = e.id.clone();
        boton::texto_con_icono("eliminar-prenda", i::DELETE_OUTLINE_ROUNDED, "Eliminar prenda", tema).text_color(tema.peligro).on_click(cx.listener(
            move |e, _, _, cx| {
                if !e.guardando {
                    cx.emit(Borrar(id.clone()));
                }
            },
        ))
    });
    let cancelar =
        boton::contorno("cancelar-prenda", tema).child(boton::etiqueta("Cancelar", tema.texto_fuerte)).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
    let texto = if e.nueva { "Añadir prenda" } else { "Guardar cambios" };
    let guardar = boton::relleno_con_icono("guardar-prenda", i::CHECK_ROUNDED, texto, tema).on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
    div()
        .flex_none()
        .flex()
        .items_center()
        .pt(px(15.0))
        .px(px(22.0))
        .pb(px(17.0))
        .children(borrar)
        .child(div().flex_1())
        .child(cancelar)
        .child(div().w(px(10.0)))
        .child(guardar)
}
