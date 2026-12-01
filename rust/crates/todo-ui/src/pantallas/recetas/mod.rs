//! Pantalla Recetas (`recipes_page.dart`): el recetario y los menús
//! semanales, con la ficha de cada receta, su editor y las listas de la
//! compra que salen de ellas.
//!
//! - `lista`: búsqueda, píldoras de categoría y la rejilla de recetas.
//! - `ficha`: la receta abierta, con «Crear compra», «Planificar cocina»,
//!   «Editar receta» y «Archivar receta».
//! - `editor`: «Nueva receta» y «Editar receta».
//! - `menus`: la rejilla de menús semanales.
//! - `semana`: el menú abierto, qué comprar de él y su lista.
//! - `planificador`: «Editar planificación semanal» y «Elegir …».
//! - `dialogos`: «Nueva lista de la compra» e «Importar receta de internet».
//! - `importar`: importar de una dirección o de un archivo JSON.
//! - `imagen`: las imágenes, su reserva y la insignia negra.

mod dialogos;
mod editor;
mod ficha;
mod imagen;
mod importar;
mod lista;
mod menus;
mod planificador;
mod semana;

use gpui_kit::{div, prelude::*, px, AppContext, Context, Div, Entity, ScrollHandle, UniformListScrollHandle, Window};
use todo_dominio::enumerados::Seccion;
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::{boton, iconos as i, pagina, pestanas, Tema};

use crate::datos::Datos;
use crate::editores::Cerrar;
use dialogos::Pequeno;
use editor::EditorReceta;
use semana::{DetalleMenu, EventoSemana};

/// «Todas» en las píldoras de categoría.
const TODAS: &str = "Todas";

/// Dibujo: la ficha, el editor, el menú abierto y los diálogos pequeños en
/// 10 (sus menús en 12); el planificador en 14 y «Elegir …» en 16.
const PRIORIDAD: usize = 10;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pestana {
    Recetas,
    Menus,
}

impl Pestana {
    fn de(id: &str) -> Self {
        if id == "menus" {
            Self::Menus
        } else {
            Self::Recetas
        }
    }

    fn texto(self) -> &'static str {
        match self {
            Self::Recetas => "Recetas",
            Self::Menus => "Menús semanales",
        }
    }
}

/// Aviso abajo: el texto y si lleva «Ver en Hoy».
struct AvisoRecetas {
    texto: String,
    ver_en_hoy: bool,
    numero: u32,
}

pub struct PantallaRecetas {
    datos: Entity<Datos>,
    pestana: Pestana,
    busqueda: Entity<Campo>,
    categoria: String,
    favoritas: bool,
    rejilla: UniformListScrollHandle,
    medida: Medida,
    menus: ScrollHandle,
    medida_menus: Medida,
    medida_importar: Medida,
    menu_importar: bool,
    importando: bool,
    /// Receta abierta y su menú «…».
    ficha: Option<String>,
    medida_mas: Medida,
    menu_mas: bool,
    editor: Option<Entity<EditorReceta>>,
    semana: Option<Entity<DetalleMenu>>,
    pequeno: Option<Pequeno>,
    aviso: Option<AvisoRecetas>,
}

impl PantallaRecetas {
    pub fn new(datos: Entity<Datos>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let tema = Tema::actual(cx);
        let busqueda = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Buscar recetas").pista("Pasta, vegetariana, tomate, cena…"));
        cx.subscribe(&busqueda, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        Self {
            datos,
            pestana: Pestana::Recetas,
            busqueda,
            categoria: TODAS.to_owned(),
            favoritas: false,
            rejilla: UniformListScrollHandle::new(),
            medida: Medida::default(),
            menus: ScrollHandle::new(),
            medida_menus: Medida::default(),
            medida_importar: Medida::default(),
            menu_importar: false,
            importando: false,
            ficha: None,
            medida_mas: Medida::default(),
            menu_mas: false,
            editor: None,
            semana: None,
            pequeno: None,
            aviso: None,
        }
    }

    /// `SnackBar` de cuatro segundos.
    fn avisar(&mut self, texto: String, ver_en_hoy: bool, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |a| a.numero + 1);
        self.aviso = Some(AvisoRecetas { texto, ver_en_hoy, numero });
        cx.notify();
        cx.spawn(async move |pantalla, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = pantalla.update(cx, |p, cx| {
                if p.aviso.as_ref().is_some_and(|a| a.numero == numero) {
                    p.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// `_createTask`: crea la tarea y avisa con «Ver en Hoy», o el error.
    fn crear_tarea(&mut self, compra: bool, crear: impl FnOnce(&mut todo_aplicacion::Espacio) -> Result<String, String>, cx: &mut Context<Self>) {
        let mut hecho = Err(String::new());
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| hecho = crear(e)));
        match hecho {
            Ok(id) => {
                let titulo = self.datos.read(cx).espacio.estado.tarea(&id).map(|t| t.titulo.clone()).unwrap_or_default();
                let texto =
                    if compra { format!("Lista creada: {titulo}. Aparecerá en Compra al sincronizar el móvil.") } else { format!("Tarea creada: {titulo}") };
                self.avisar(texto, true, cx);
            }
            Err(error) => self.avisar(error, false, cx),
        }
    }

    /// `_showRecipeEditor`: nueva (`None`) o la que se edita.
    fn abrir_editor(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorReceta::new(datos, id, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor = None;
            cx.notify();
        })
        .detach();
        cx.subscribe(&editor, |p, _, aviso: &editor::AvisoEditor, cx| p.avisar(aviso.0.clone(), false, cx)).detach();
        self.editor = Some(editor);
        cx.notify();
    }

    /// `_showWeeklyMenuDetail`.
    fn abrir_menu(&mut self, id: String, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let detalle = cx.new(|cx| DetalleMenu::new(datos, id, cx));
        cx.subscribe(&detalle, |p, _, evento: &EventoSemana, cx| {
            p.semana = None;
            match evento {
                EventoSemana::Cerrar => {}
                EventoSemana::AbrirReceta(r) => p.ficha = Some(r.clone()),
                EventoSemana::Comprar(menu, elegidas) => {
                    let (menu, elegidas) = (menu.clone(), elegidas.clone());
                    p.crear_tarea(true, |e| e.comprar_menu(&menu, &elegidas), cx);
                }
            }
            cx.notify();
        })
        .detach();
        self.semana = Some(detalle);
        cx.notify();
    }

    fn ir_a_hoy(&mut self, cx: &mut Context<Self>) {
        self.aviso = None;
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.poner_seccion(Seccion::Hoy)));
    }
}

impl PantallaRecetas {
    /// El aviso de abajo, con «Ver en Hoy» si viene de añadir a la lista.
    fn aviso(&self, cx: &Context<Self>) -> Option<Aviso> {
        self.aviso.as_ref().map(|a| {
            let aviso = Aviso::new(a.texto.clone());
            if a.ver_en_hoy {
                let yo = cx.weak_entity();
                aviso.accion("Ver en Hoy", move |_, cx| {
                    let _ = yo.update(cx, |p, cx| p.ir_a_hoy(cx));
                })
            } else {
                aviso
            }
        })
    }
}

impl Render for PantallaRecetas {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let ids = self.datos.read(cx).espacio.pestanas_recetas();
        let pestanas: Vec<Pestana> = ids.iter().map(|id| Pestana::de(id)).collect();
        if !pestanas.contains(&self.pestana) {
            self.pestana = pestanas[0];
        }
        let cuerpo = match self.pestana {
            Pestana::Recetas => lista::vista(self, &tema, window, cx),
            Pestana::Menus => menus::vista(self, &tema, window, cx),
        };
        let ficha = self.ficha.clone().and_then(|id| ficha::dialogo(self, &id, &tema, window, cx));
        let aviso = self.aviso(cx);
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(cabecera(self, &tema, cx))
            .child(div().h(px(6.0)).flex_none())
            .child(barra(self.pestana, &pestanas, &tema, cx))
            .child(div().h(px(8.0)).flex_none())
            .child(div().flex_1().min_h_0().child(cuerpo))
            .children(importar::menu(self, cx))
            .children(ficha)
            .children(ficha::menu(self, cx))
            .children(self.editor.clone())
            .children(self.semana.clone())
            .children(dialogos::dibujar(self, &tema, window, cx))
            .children(aviso)
    }
}

/// «Lista de la compra», «Importar» (con su menú) y «Añadir receta».
fn cabecera(p: &PantallaRecetas, tema: &Tema, cx: &Context<PantallaRecetas>) -> Div {
    let lista = boton::secundario_cabecera("recetas-lista-compra", i::SHOPPING_CART_OUTLINED, "Lista de la compra", tema)
        .on_click(cx.listener(|p, _, window, cx| p.abrir_lista(window, cx)));
    let texto = if p.importando { "Importando…" } else { "Importar" };
    let importar = boton::secundario_cabecera("recetas-importar", i::FILE_DOWNLOAD_OUTLINED, texto, tema).on_click(cx.listener(|p, _, _, cx| {
        if !p.importando {
            p.menu_importar = true;
            cx.notify();
        }
    }));
    let importar = div().relative().child(importar).child(p.medida_importar.capa());
    let anadir =
        boton::accion_cabecera("recetas-anadir", i::ADD_ROUNDED, "Añadir receta").on_click(cx.listener(|p, _, window, cx| p.abrir_editor(None, window, cx)));
    let botones = div().flex().items_center().child(lista).child(div().w(px(10.0))).child(importar).child(div().w(px(10.0))).child(anadir);
    pagina::cabecera("Recetas", botones, tema)
}

fn barra(actual: Pestana, pestanas: &[Pestana], tema: &Tema, cx: &Context<PantallaRecetas>) -> Div {
    pestanas::barra(pestanas.iter().map(|&p| {
        pestanas::pestana(p.texto(), p.texto(), p == actual, tema).on_click(cx.listener(move |pantalla, _, _, cx| {
            pantalla.pestana = p;
            cx.notify();
        }))
    }))
}
