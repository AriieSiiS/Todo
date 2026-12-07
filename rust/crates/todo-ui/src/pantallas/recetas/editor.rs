//! «Nueva receta» y «Editar receta» (`_RecipeEditorDialog`): la imagen a la
//! izquierda y el formulario a la derecha.

use std::rc::Rc;

use gpui_kit::{
    div, prelude::*, px, AnyElement, App, AppContext, Context, Div, Entity, EventEmitter, FocusHandle, KeyDownEvent, MouseButton, Stateful, Window,
};
use todo_almacen::recetas as almacen;
use todo_aplicacion::recetas::DatosReceta;
use todo_dominio::recetas::{IngredienteReceta, Receta};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::dialogo::{self, Hueco};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::{imagen, PRIORIDAD};
use crate::datos::Datos;
use crate::editores::Cerrar;
use crate::pantallas::ropa::imagen::{del_portapapeles, elegir, Nueva};

mod vista;

use vista::{cabecera, formulario, menu_categoria, panel_imagen, pie};

const ANCHO: f32 = 1120.0;
const ALTO: f32 = 820.0;
const ANCHO_IMAGEN: f32 = 390.0;

/// Texto para el aviso de la página (`SnackBar`).
pub struct AvisoEditor(pub String);

/// Campos, en el orden del formulario.
#[derive(Clone, Copy)]
enum C {
    Titulo,
    Categoria,
    Cocina,
    Descripcion,
    Raciones,
    Preparacion,
    Coccion,
    Ingredientes,
    Pasos,
    Etiquetas,
    Fuente,
}

/// Etiqueta, líneas (mínimo y máximo) y pista de cada campo.
const CAMPOS: [(&str, (usize, usize), Option<&str>); 11] = [
    ("Título", (1, 1), None),
    ("Categoría", (1, 1), Some("Cena, postre, desayuno…")),
    ("Cocina", (1, 1), Some("Canaria, italiana, asiática…")),
    ("Descripción", (2, 4), Some("Qué hace especial esta receta o cuándo prepararla…")),
    ("Raciones", (1, 1), None),
    ("Preparación (min)", (1, 1), None),
    ("Cocción (min)", (1, 1), None),
    ("Ingredientes · uno por línea", (5, 9), Some("250 g de pasta\n2 tomates maduros\n1 diente de ajo")),
    ("Preparación · un paso por línea", (5, 10), Some("Cuece la pasta.\nPrepara la salsa.\nMezcla y sirve.")),
    ("Etiquetas", (1, 1), Some("rápida, vegetariana, para invitados")),
    ("Fuente original", (1, 1), Some("https://…")),
];

/// Valores iniciales (`TextEditingController(text: …)`).
fn valores(r: Option<&Receta>) -> [String; 11] {
    let minutos = |m: i64| if m == 0 { String::new() } else { m.to_string() };
    let Some(r) = r else {
        let mut v: [String; 11] = Default::default();
        v[C::Raciones as usize] = "2".into();
        return v;
    };
    [
        r.titulo.clone(),
        r.categoria.clone(),
        r.cocina.clone(),
        r.descripcion.clone(),
        r.raciones.to_string(),
        minutos(r.minutos_preparacion),
        minutos(r.minutos_coccion),
        r.ingredientes.iter().map(|x| x.texto.as_str()).collect::<Vec<_>>().join("\n"),
        r.pasos.join("\n"),
        r.etiquetas.join(", "),
        r.fuente.clone(),
    ]
}

pub struct EditorReceta {
    datos: Entity<Datos>,
    receta: Option<Receta>,
    campos: Vec<Entity<Campo>>,
    /// Categorías del desplegable (al editar una con categoría conocida).
    categorias: Vec<String>,
    categoria: Option<String>,
    medida_categoria: Medida,
    menu_categoria: bool,
    nueva: Option<Nueva>,
    guardando: bool,
    foco_foto: FocusHandle,
}

impl EventEmitter<Cerrar> for EditorReceta {}
impl EventEmitter<AvisoEditor> for EditorReceta {}

impl EditorReceta {
    pub fn new(datos: Entity<Datos>, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let espacio = &datos.read(cx).espacio;
        let receta = id.as_deref().and_then(|id| espacio.receta(id).cloned());
        let mut categorias = espacio.categorias_recetas();
        if let Some(c) = receta.as_ref().map(|r| r.categoria.trim().to_owned()).filter(|c| !c.is_empty() && !categorias.contains(c)) {
            categorias.push(c);
            categorias.sort();
        }
        let categoria = receta.as_ref().map(|r| r.categoria.clone()).filter(|c| categorias.contains(c));
        let campos: Vec<Entity<Campo>> = valores(receta.as_ref())
            .into_iter()
            .zip(CAMPOS)
            .map(|(valor, (etiqueta, lineas, pista))| campo(valor, (etiqueta, pista), lineas, window, cx))
            .collect();
        campos[C::Titulo as usize].update(cx, |c, cx| c.enfocar(window, cx));
        Self {
            datos,
            receta,
            campos,
            categorias,
            categoria,
            medida_categoria: Medida::default(),
            menu_categoria: false,
            nueva: None,
            guardando: false,
            foco_foto: cx.focus_handle(),
        }
    }

    fn texto(&self, c: C, cx: &App) -> String {
        self.campos[c as usize].read(cx).texto().to_owned()
    }

    fn cerrar(&mut self, cx: &mut Context<Self>) {
        if !self.guardando {
            cx.emit(Cerrar);
        }
    }

    fn elegir_imagen(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |editor, cx| {
            let Some(elegida) = elegir(cx).await else { return };
            let _ = editor.update(cx, |e, cx| match elegida {
                Ok(nueva) => {
                    e.nueva = Some(nueva);
                    cx.notify();
                }
                Err(error) => cx.emit(AvisoEditor(error.to_owned())),
            });
        })
        .detach();
    }

    /// Pega la imagen y avisa «Imagen pegada.».
    fn pegar_imagen(&mut self, cx: &mut Context<Self>) {
        match del_portapapeles(cx) {
            Ok(nueva) => {
                self.nueva = Some(nueva);
                cx.emit(AvisoEditor("Imagen pegada.".into()));
                cx.notify();
            }
            Err(error) => cx.emit(AvisoEditor(error.to_owned())),
        }
    }

    fn datos_receta(&self, cx: &App) -> DatosReceta {
        let lineas = |c: C| self.texto(c, cx).lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned).collect::<Vec<_>>();
        let numero = |c: C, defecto: i64| self.texto(c, cx).trim().parse().unwrap_or(defecto);
        let categoria = self.categoria.clone().unwrap_or_else(|| self.texto(C::Categoria, cx));
        DatosReceta {
            titulo: self.texto(C::Titulo, cx),
            descripcion: self.texto(C::Descripcion, cx),
            categoria,
            cocina: self.texto(C::Cocina, cx),
            raciones: numero(C::Raciones, 1),
            minutos_preparacion: numero(C::Preparacion, 0),
            minutos_coccion: numero(C::Coccion, 0),
            ingredientes: lineas(C::Ingredientes).iter().map(|l| IngredienteReceta::nuevo(l)).collect(),
            pasos: lineas(C::Pasos),
            etiquetas: self.texto(C::Etiquetas, cx).split(',').map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()).collect(),
            fuente: self.texto(C::Fuente, cx),
            fuente_imagen: String::new(),
        }
    }

    /// Guarda la receta y después, si hay una nueva, su imagen.
    fn guardar(&mut self, cx: &mut Context<Self>) {
        if self.guardando || self.texto(C::Titulo, cx).trim().is_empty() {
            return;
        }
        let datos = self.datos_receta(cx);
        let mut id = self.receta.as_ref().map(|r| r.id.clone()).unwrap_or_default();
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match &self.receta {
                Some(r) => e.editar_receta(&r.id, datos),
                None => id = e.crear_receta(datos),
            })
        });
        let Some(nueva) = self.nueva.clone() else {
            cx.emit(Cerrar);
            return;
        };
        self.guardando = true;
        cx.notify();
        cx.spawn(async move |editor, cx| {
            let clave = id.clone();
            let copia = cx.background_executor().spawn(async move { almacen::importar(&clave, &nueva.bytes) }).await;
            let _ = editor.update(cx, |e, cx| {
                e.guardando = false;
                match copia {
                    Ok(g) => {
                        let mut sobran = Vec::new();
                        e.datos.update(cx, |d, cx| d.cambiar(cx, |es| sobran = es.poner_imagen_receta(&id, (&g.imagen, &g.miniatura, &g.sha), None)));
                        sobran.iter().for_each(|r| almacen::borrar(r));
                    }
                    Err(error) => cx.emit(AvisoEditor(format!("No se pudo importar la imagen: {error}"))),
                }
                cx.emit(Cerrar);
            });
        })
        .detach();
    }
}

fn campo(
    valor: String,
    (etiqueta, pista): (&'static str, Option<&'static str>),
    (minimo, maximo): (usize, usize),
    window: &mut Window,
    cx: &mut Context<EditorReceta>,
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

impl Render for EditorReceta {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let cuerpo = div()
            .flex_1()
            .min_h_0()
            .flex()
            .child(panel_imagen(self, &tema, cx))
            .child(div().w(px(1.0)).h_full().flex_none().bg(tema.borde_pagina))
            .child(formulario(self, &tema, window, cx));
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
        let cerrar: dialogo::Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| e.cerrar(cx));
        });
        let hueco = Hueco::con_margen(ANCHO, ALTO, 28.0, (28.0, 22.0));
        div().child(dialogo::libre("editor-receta", hueco, contenido, (cerrar, PRIORIDAD)).dibujar(window, cx)).children(menu_categoria(self, cx))
    }
}
