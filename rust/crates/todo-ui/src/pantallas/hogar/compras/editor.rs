//! «Añadir a compras» y «Editar compra» (`_ShoppingEditor`): un
//! `AlertDialog` de 620 con el formulario desplazable.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, AppContext, Context, Div, Entity, EventEmitter, PathPromptOptions, ScrollHandle, Stateful, Window};
use todo_almacen::imagenes;
use todo_aplicacion::compras::{enlace_valido, texto_precio, DatosCompra};
use todo_aplicacion::hogar::leer_precio;
use todo_dominio::compras::{ArticuloCompra, EstadoCompra, OfertaCompra};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::casilla::casilla;
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, iconos as i, marco, Tema};

use super::SECCION;
use crate::datos::Datos;
use crate::editores::Cerrar;
use crate::pantallas::ropa::imagen::Nueva;

const ANCHO: f32 = 620.0;
const PRIORIDAD: usize = 14;
const MAXIMO_OPCIONES: usize = 25;
const OBLIGATORIO: &str = "Este campo es obligatorio.";
const ENLACE_MALO: &str = "Introduce un enlace http o https válido.";
const PRECIO_MALO: &str = "Introduce un precio válido.";

/// Aviso que se ve en la página.
pub struct AvisoEditor(pub String);

/// Campo con error de validación.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Clave {
    Nombre,
    Categoria,
    Enlace,
    Referencia,
    Objetivo,
    NombreOpcion(usize),
    EnlaceOpcion(usize),
}

pub struct EditorCompra {
    datos: Entity<Datos>,
    /// `None` hasta que se guarda por primera vez.
    id: Option<String>,
    editando: bool,
    nombre: Entity<Campo>,
    categoria: Entity<Campo>,
    subcategoria: Entity<Campo>,
    enlace: Entity<Campo>,
    tienda: Entity<Campo>,
    referencia: Entity<Campo>,
    objetivo: Entity<Campo>,
    notas: Entity<Campo>,
    investigacion: Entity<Campo>,
    /// Nombre y enlace de cada opción de compra.
    ofertas: Vec<(Entity<Campo>, Entity<Campo>)>,
    estado: EstadoCompra,
    prioritaria: bool,
    categorias: Vec<String>,
    nueva: Option<Nueva>,
    nombre_nueva: Option<String>,
    errores: Vec<(Clave, &'static str)>,
    guardando: bool,
    menu_estado: bool,
    medida_estado: Medida,
    desplazamiento: ScrollHandle,
}

impl EventEmitter<Cerrar> for EditorCompra {}
impl EventEmitter<AvisoEditor> for EditorCompra {}

/// Campo con su etiqueta flotante y, si la hay, su pista.
fn campo(
    texto: &str,
    (etiqueta, pista): (&'static str, Option<&'static str>),
    lineas: usize,
    window: &mut Window,
    cx: &mut Context<EditorCompra>,
) -> Entity<Campo> {
    let tema = Tema::actual(cx);
    let entidad = cx.new(|cx| {
        let c = Campo::new(texto, Estilo::campo(&tema), window, cx).etiqueta(etiqueta);
        let c = if lineas > 1 { c.lineas(lineas, Some(lineas)) } else { c };
        match pista {
            Some(p) => c.pista(p),
            None => c,
        }
    });
    cx.subscribe(&entidad, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
    entidad
}

/// Etiqueta y pista del campo de investigación.
const INVESTIGACION: (&str, Option<&str>) = ("Investigación y comparativas", Some("Conclusiones y enlaces que quieras conservar"));

impl EditorCompra {
    pub fn new(datos: Entity<Datos>, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let espacio = &datos.read(cx).espacio;
        let a = id.as_deref().and_then(|id| espacio.compra(id)).cloned();
        let categorias = espacio.categorias_sugeridas_compras();
        let texto = |f: fn(&ArticuloCompra) -> String| a.as_ref().map(f).unwrap_or_default();
        let categoria = a.as_ref().map_or_else(|| "Electrónica".to_owned(), |a| a.categoria.clone());
        let nombre = campo(&texto(|a| a.nombre.clone()), ("Nombre del producto o idea", None), 1, window, cx);
        let mut editor = Self {
            datos: datos.clone(),
            id: id.clone(),
            editando: id.is_some(),
            categoria: campo(&categoria, ("Categoría", None), 1, window, cx),
            subcategoria: campo(&texto(|a| a.subcategoria.clone()), ("Subcategoría", Some("Tablets, auriculares…")), 1, window, cx),
            enlace: campo(&texto(|a| a.enlace.clone()), ("Enlace de origen", Some("Amazon, tuit o página del producto")), 1, window, cx),
            tienda: campo(&texto(|a| a.tienda.clone()), ("Tienda o fuente", None), 1, window, cx),
            referencia: campo(&texto(|a| texto_precio(a.precio_referencia)), ("Precio de referencia", None), 1, window, cx),
            objetivo: campo(&texto(|a| texto_precio(a.precio_objetivo)), ("Precio objetivo", None), 1, window, cx),
            notas: campo(&texto(|a| a.notas.clone()), ("Notas", Some("Para qué lo quieres, variante, dudas…")), 3, window, cx),
            investigacion: campo(&texto(|a| a.investigacion.clone()), INVESTIGACION, 3, window, cx),
            nombre,
            ofertas: Vec::new(),
            estado: a.as_ref().map_or(EstadoCompra::Guardado, |a| a.estado),
            prioritaria: a.as_ref().is_some_and(|a| a.prioritaria),
            categorias,
            nueva: None,
            nombre_nueva: None,
            errores: Vec::new(),
            guardando: false,
            menu_estado: false,
            medida_estado: Medida::default(),
            desplazamiento: ScrollHandle::new(),
        };
        for o in a.iter().flat_map(|a| a.ofertas.iter()) {
            editor.anadir_oferta(&o.nombre, &o.enlace, window, cx);
        }
        editor
    }

    fn texto(campo: &Entity<Campo>, cx: &App) -> String {
        campo.read(cx).texto().trim().to_owned()
    }

    fn anadir_oferta(&mut self, nombre: &str, enlace: &str, window: &mut Window, cx: &mut Context<Self>) {
        let nombre = campo(nombre, ("Nombre de la opción y pack", None), 1, window, cx);
        let enlace = campo(enlace, ("Enlace de esta opción", None), 1, window, cx);
        self.ofertas.push((nombre, enlace));
    }

    /// «Añadir opción»: la primera vez se convierte el enlace en una opción.
    fn nueva_oferta(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ofertas.len() >= MAXIMO_OPCIONES {
            return;
        }
        let enlace = Self::texto(&self.enlace, cx);
        if self.ofertas.is_empty() && !enlace.is_empty() {
            let nombre = self.nombre.read(cx).texto().to_owned();
            self.anadir_oferta(&nombre, &enlace, window, cx);
        }
        self.anadir_oferta("", "", window, cx);
        cx.notify();
    }

    fn cerrar(&mut self, cx: &mut Context<Self>) {
        if !self.guardando {
            cx.emit(Cerrar);
        }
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
            let _ = editor.update(cx, |e, cx| {
                if let Some(nueva) = nueva {
                    e.nueva = Some(nueva);
                    e.nombre_nueva = ruta.file_name().map(|n| n.to_string_lossy().into_owned());
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn error(&self, clave: Clave) -> Option<&'static str> {
        self.errores.iter().find(|(c, _)| *c == clave).map(|(_, t)| *t)
    }

    /// `validator` de cada campo.
    fn validar(&mut self, cx: &App) -> bool {
        let mut errores = Vec::new();
        for (clave, campo) in [(Clave::Nombre, &self.nombre), (Clave::Categoria, &self.categoria)] {
            if Self::texto(campo, cx).is_empty() {
                errores.push((clave, OBLIGATORIO));
            }
        }
        let enlace = Self::texto(&self.enlace, cx);
        if self.ofertas.is_empty() && !enlace.is_empty() && !enlace_valido(&enlace) {
            errores.push((Clave::Enlace, ENLACE_MALO));
        }
        for (clave, campo) in [(Clave::Referencia, &self.referencia), (Clave::Objetivo, &self.objetivo)] {
            let texto = Self::texto(campo, cx);
            if !texto.is_empty() && !leer_precio(&texto).is_some_and(|p| p >= 0.0) {
                errores.push((clave, PRECIO_MALO));
            }
        }
        for (n, (nombre, enlace)) in self.ofertas.iter().enumerate() {
            if Self::texto(nombre, cx).is_empty() {
                errores.push((Clave::NombreOpcion(n), "Indica el nombre de esta opción."));
            }
            if !enlace_valido(&Self::texto(enlace, cx)) {
                errores.push((Clave::EnlaceOpcion(n), ENLACE_MALO));
            }
        }
        self.errores = errores;
        self.errores.is_empty()
    }

    fn datos_escritos(&self, cx: &App) -> DatosCompra {
        let texto = |c: &Entity<Campo>| c.read(cx).texto().to_owned();
        DatosCompra {
            nombre: texto(&self.nombre),
            categoria: texto(&self.categoria),
            subcategoria: texto(&self.subcategoria),
            enlace: texto(&self.enlace),
            ofertas: self.ofertas.iter().map(|(n, e)| OfertaCompra { nombre: texto(n), enlace: texto(e) }).collect(),
            tienda: texto(&self.tienda),
            notas: texto(&self.notas),
            investigacion: texto(&self.investigacion),
            estado: self.estado,
            prioritaria: self.prioritaria,
            precio_referencia: leer_precio(&texto(&self.referencia)),
            precio_objetivo: leer_precio(&texto(&self.objetivo)),
        }
    }

    /// `_save`: guarda la ficha y después la imagen en segundo plano.
    fn guardar(&mut self, cx: &mut Context<Self>) {
        if self.guardando || !self.validar(cx) {
            cx.notify();
            return;
        }
        let datos = self.datos_escritos(cx);
        let mut id = self.id.clone().unwrap_or_default();
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match &self.id {
                Some(actual) => e.editar_compra(actual, &datos),
                None => id = e.crear_compra(&datos),
            })
        });
        self.id = Some(id.clone());
        let Some(nueva) = self.nueva.clone() else {
            cx.emit(Cerrar);
            return;
        };
        self.guardando = true;
        cx.notify();
        cx.spawn(async move |editor, cx| {
            let clave = id.clone();
            let resultado = cx.background_executor().spawn(async move { imagenes::importar(SECCION, &clave, &nueva.bytes) }).await;
            let _ = editor.update(cx, |e, cx| {
                e.guardando = false;
                match resultado {
                    Ok(g) => {
                        let mut sobrantes = Vec::new();
                        e.datos.update(cx, |d, cx| d.cambiar(cx, |es| sobrantes = es.poner_imagen_compra(&id, (&g.imagen, &g.miniatura, &g.sha))));
                        sobrantes.iter().for_each(|r| imagenes::borrar(SECCION, r));
                        cx.emit(Cerrar);
                    }
                    Err(error) => {
                        cx.emit(AvisoEditor(format!("No se pudo completar el guardado: {error}")));
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }
}

impl Render for EditorCompra {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        // `AlertDialog` dentro de la ventana con 24 arriba y abajo: título,
        // huecos y botones ocupan unos 160.
        let alto = (f32::from(window.viewport_size().height) - 48.0 - 160.0).max(200.0);
        let contenido = formulario(self, &tema, window, cx).max_h(px(alto));
        let apagado = if self.guardando { 0.38 } else { 1.0 };
        let cancelar = boton::texto("cancelar-compra", "Cancelar", &tema).opacity(apagado).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
        let texto = if self.guardando { "Guardando…" } else { "Guardar" };
        let guardar = boton::relleno("guardar-compra", &tema)
            .opacity(apagado)
            .child(boton::etiqueta(texto, boton::tinta_relleno(&tema)))
            .on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| e.cerrar(cx));
        };
        let titulo = if self.editando { "Editar compra" } else { "Añadir a compras" };
        let dialogo = Dialogo::new(titulo, contenido, cerrar).sin_ancho_maximo().accion(cancelar).accion(guardar).prioridad(PRIORIDAD);
        div().child(dialogo).children(menu_estado(self, cx))
    }
}

fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

/// Texto de error bajo el campo (`errorText`): 12 px a 16 del borde.
fn con_error(campo: impl IntoElement, error: Option<&'static str>, tema: &Tema) -> Div {
    let texto = error.map(|t| div().pt(px(4.0)).px(px(16.0)).child(Texto::new(t, tema.peligro).tam(12.0)));
    div().flex().flex_col().child(campo).children(texto)
}

/// Dos campos en una fila con 12 de separación.
fn pareja(primero: impl IntoElement, segundo: impl IntoElement) -> Div {
    div()
        .flex()
        .items_start()
        .child(div().flex_1().min_w_0().child(primero))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(segundo))
}

fn formulario(e: &EditorCompra, tema: &Tema, window: &Window, cx: &Context<EditorCompra>) -> Stateful<Div> {
    let campo = |c: &Entity<Campo>, clave: Option<Clave>| con_error(marco::con_etiqueta(tema, c, None, window, cx), clave.and_then(|k| e.error(k)), tema);
    let precios = pareja(
        con_error(precio(&e.referencia, tema, window, cx), e.error(Clave::Referencia), tema),
        con_error(precio(&e.objetivo, tema, window, cx), e.error(Clave::Objetivo), tema),
    );
    div()
        .id("formulario-compra")
        .w(px(ANCHO))
        .overflow_y_scroll()
        .track_scroll(&e.desplazamiento)
        .flex()
        .flex_col()
        .child(campo(&e.nombre, Some(Clave::Nombre)))
        .child(hueco(14.0))
        .child(pareja(campo(&e.categoria, Some(Clave::Categoria)), campo(&e.subcategoria, None)))
        .child(hueco(6.0))
        .child(chips(e, tema, cx))
        .child(hueco(14.0))
        .children(e.ofertas.is_empty().then(|| campo(&e.enlace, Some(Clave::Enlace))))
        .child(hueco(10.0))
        .child(Texto::new("Opciones de compra", tema.texto_fuerte).peso(700))
        .children(ofertas(e, tema, window, cx))
        .child(div().flex().child(anadir_opcion(e, tema, cx)))
        .child(hueco(14.0))
        .child(campo(&e.tienda, None))
        .child(hueco(14.0))
        .child(precios)
        .child(hueco(14.0))
        .child(estado(e, tema, cx))
        .child(prioritaria(e, tema, cx))
        .child(imagen(e, tema, cx))
        .child(hueco(14.0))
        .child(campo(&e.notas, None))
        .child(hueco(14.0))
        .child(campo(&e.investigacion, None))
}

/// `ActionChip` de cada categoría: escribirla en el campo.
fn chips(e: &EditorCompra, tema: &Tema, cx: &Context<EditorCompra>) -> Div {
    let chips = e.categorias.iter().map(|c| {
        let texto = c.clone();
        chip::simple(format!("categoria-compra-{c}"), c.clone(), tema).cursor_pointer().on_click(cx.listener(move |e, _, _, cx| {
            e.categoria.update(cx, |campo, cx| campo.poner_texto(texto.clone(), cx));
        }))
    });
    // Cada chip ocupa 48 de alto aunque mida 32 (`materialTapTargetSize`).
    div().py(px(8.0)).flex().flex_wrap().gap_x(px(5.0)).gap_y(px(16.0)).children(chips)
}

/// Nombre y enlace de cada opción, con «Quitar opción».
fn ofertas(e: &EditorCompra, tema: &Tema, window: &Window, cx: &Context<EditorCompra>) -> Vec<Div> {
    let campo = |c: &Entity<Campo>, clave: Clave| con_error(marco::con_etiqueta(tema, c, None, window, cx), e.error(clave), tema);
    e.ofertas
        .iter()
        .enumerate()
        .map(|(n, (nombre, enlace))| {
            let columna = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(campo(nombre, Clave::NombreOpcion(n)))
                .child(hueco(8.0))
                .child(campo(enlace, Clave::EnlaceOpcion(n)));
            let quitar = boton::de_icono(format!("quitar-opcion-{n}"), i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(move |e, _, _, cx| {
                if n < e.ofertas.len() {
                    e.ofertas.remove(n);
                    e.errores.clear();
                }
                cx.notify();
            }));
            div().pt(px(10.0)).flex().items_start().child(columna).child(quitar)
        })
        .collect()
}

fn anadir_opcion(e: &EditorCompra, tema: &Tema, cx: &Context<EditorCompra>) -> Stateful<Div> {
    let lleno = e.ofertas.len() >= MAXIMO_OPCIONES;
    boton::texto_con_icono("anadir-opcion", i::ADD_ROUNDED, "Añadir opción", tema)
        .opacity(if lleno { 0.38 } else { 1.0 })
        .on_click(cx.listener(|e, _, window, cx| e.nueva_oferta(window, cx)))
}

/// Precio con el sufijo «€».
fn precio(campo: &Entity<Campo>, tema: &Tema, window: &Window, cx: &App) -> Div {
    let c = campo.read(cx);
    let enfocado = c.enfocado(window);
    let sufijo = Texto::new("€", tema.m3_variante).tam(16.0).into_any_element();
    let caja = marco::campo(tema, enfocado, None, campo.clone(), Some(div().pr(px(12.0)).child(sufijo).into_any_element()));
    let color = if enfocado { tema.m3_primario } else { tema.m3_variante };
    let etiqueta = c.texto_etiqueta().clone();
    let arriba = c.etiqueta_arriba(window) || !c.texto().is_empty();
    let flotante = arriba.then(|| marco::etiqueta_flotante(etiqueta, color, tema.panel, 17.0));
    div().relative().w_full().child(caja).children(flotante)
}

/// `DropdownButtonFormField` del estado.
fn estado(e: &EditorCompra, tema: &Tema, cx: &Context<EditorCompra>) -> Div {
    let abrir = cx.listener(|e, _, _, cx| {
        e.menu_estado = true;
        cx.notify();
    });
    let lista = desplegable::campo("estado-compra", &Opcion::texto(e.estado.nombre()), None, &e.medida_estado, tema).on_click(abrir);
    div().relative().w_full().child(lista).child(marco::etiqueta_flotante("Estado", tema.m3_variante, tema.panel, 17.0))
}

fn menu_estado(e: &EditorCompra, cx: &Context<EditorCompra>) -> Option<AnyElement> {
    if !e.menu_estado {
        return None;
    }
    let yo = cx.weak_entity();
    let cerrar = {
        let yo = yo.clone();
        Rc::new(move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| {
                e.menu_estado = false;
                cx.notify();
            });
        })
    };
    let opciones = EstadoCompra::TODOS.iter().map(|s| Opcion::texto(s.nombre())).collect();
    let elegida = EstadoCompra::TODOS.iter().position(|s| *s == e.estado).unwrap_or(0);
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |e, cx| {
            if let Some(s) = EstadoCompra::TODOS.get(n) {
                e.estado = *s;
            }
            e.menu_estado = false;
            cx.notify();
        });
    });
    Some(desplegable::Menu::new(opciones, elegida, e.medida_estado.limites(), al_elegir, cerrar).prioridad(PRIORIDAD + 2).into_any_element())
}

/// `CheckboxListTile` sin márgenes: el texto y la casilla a la derecha.
fn prioritaria(e: &EditorCompra, tema: &Tema, cx: &Context<EditorCompra>) -> Stateful<Div> {
    div()
        .id("compra-prioritaria")
        .h(px(56.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .child(div().flex_1().child(Texto::new("Compra prioritaria", tema.texto_fuerte).tam(16.0)))
        .child(casilla("casilla-prioritaria", e.prioritaria, None, tema))
        .on_click(cx.listener(|e, _, _, cx| {
            e.prioritaria = !e.prioritaria;
            cx.notify();
        }))
}

/// «Elegir imagen» (o el nombre del archivo) y su vista previa de 110.
fn imagen(e: &EditorCompra, tema: &Tema, cx: &Context<EditorCompra>) -> Div {
    let texto = e.nombre_nueva.clone().unwrap_or_else(|| "Elegir imagen".to_owned());
    let boton = boton::contorno_con_icono("imagen-compra", i::ADD_PHOTO_ALTERNATE_OUTLINED, texto, tema)
        .opacity(if e.guardando { 0.38 } else { 1.0 })
        .on_click(cx.listener(|e, _, _, cx| e.elegir_imagen(cx)));
    let vista = e.nueva.as_ref().map(|n| div().pt(px(8.0)).child(div().h(px(110.0)).child(n.dibujar(tema))));
    div().flex().flex_col().items_start().child(boton).children(vista)
}
