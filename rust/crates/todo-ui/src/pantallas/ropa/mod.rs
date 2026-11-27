//! Pantalla Ropa (`wardrobe_page.dart`).
//!
//! - `armario`: búsqueda, píldoras de categorías y la rejilla de prendas.
//! - `conjuntos`: la pestaña de conjuntos y sus diálogos.
//! - `detalle`: la ficha de una prenda.
//! - `editor`: añadir o editar una prenda.
//! - `planificador`, `lavanderia`, `maletas` y `estadisticas`: esas pestañas.
//! - `importar`: los lotes de ropa preparados por Codex.
//! - `acciones`: abrir y cerrar diálogos, avisos, confirmaciones y renders.
//! - `imagen`: dónde están las imágenes y cómo se pintan.
//! - `rejilla`: la rejilla de prendas que comparten varias pestañas.
//!
//! Las imágenes de Flutter se leen de `Documents\Todo\wardrobe` sin
//! tocarlas; las nuevas se guardan en `Documents\Todo-rust\wardrobe`.

mod acciones;
mod armario;
mod conjuntos;
mod detalle;
mod editor;
mod estadisticas;
pub(super) mod imagen;
mod importar;
mod lavanderia;
mod maletas;
mod planificador;
mod rejilla;

use std::cell::RefCell;
use std::collections::HashMap;

use gpui_kit::{div, prelude::*, px, Context, Div, Entity, UniformListScrollHandle, Window};
use todo_aplicacion::ropa::FiltroArmario;
use todo_aplicacion::Espacio;
use todo_dominio::ropa::EstadoLavado;
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::visor::Visor;
use todo_ui_kit::{boton, iconos as i, pagina, pestanas, Tema};

use crate::datos::Datos;
use conjuntos::editar::EditarConjunto;
use conjuntos::nuevo::NuevoConjunto;
use editor::EditorPrenda;
use importar::Importar;
use maletas::Maletas;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pestana {
    Armario,
    Conjuntos,
    Planificador,
    Lavanderia,
    Maletas,
    Estadisticas,
}

impl Pestana {
    fn de_id(id: &str) -> Option<Self> {
        match id {
            "wardrobe" => Some(Self::Armario),
            "outfits" => Some(Self::Conjuntos),
            "planner" => Some(Self::Planificador),
            "laundry" => Some(Self::Lavanderia),
            "packing" => Some(Self::Maletas),
            "stats" => Some(Self::Estadisticas),
            _ => None,
        }
    }

    fn texto(self) -> &'static str {
        match self {
            Self::Armario => "Armario",
            Self::Conjuntos => "Conjuntos",
            Self::Planificador => "Planificador",
            Self::Lavanderia => "Lavandería",
            Self::Maletas => "Maletas",
            Self::Estadisticas => "Estadísticas",
        }
    }
}

/// Lo que se va a borrar cuando se confirme.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Confirmar {
    Prenda(String),
    Conjunto(String),
}

pub struct PantallaRopa {
    datos: Entity<Datos>,
    pestana: Pestana,
    busqueda: Entity<Campo>,
    filtro: FiltroArmario,
    rejilla: UniformListScrollHandle,
    /// Zona de la rejilla del Armario y de la de conjuntos (se miden al pintar).
    ancho: Medida,
    medida_conjuntos: Medida,
    /// Prenda cuya ficha está abierta.
    detalle: Option<String>,
    /// Zoom de la imagen de la ficha.
    visor: Visor,
    /// Conjunto que se está viendo.
    conjunto: Option<String>,
    editor: Option<Entity<EditorPrenda>>,
    nuevo_conjunto: Option<Entity<NuevoConjunto>>,
    editar_conjunto: Option<Entity<EditarConjunto>>,
    confirmar: Option<Confirmar>,
    aviso: Option<(String, u32)>,
    planificar: Option<planificador::Planificar>,
    /// Grupos de Lavandería abiertos o cerrados por el usuario.
    lavado_abiertos: HashMap<String, bool>,
    /// Botón «Cambiar estado» de cada prenda (para colgar su menú).
    medidas_lavado: RefCell<HashMap<String, Medida>>,
    menu_lavado: Option<String>,
    maletas: Entity<Maletas>,
    importar: Option<Entity<Importar>>,
}

impl PantallaRopa {
    pub fn new(datos: Entity<Datos>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let tema = Tema::actual(cx);
        let busqueda = cx
            .new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Buscar en el armario").pista("Pantalón beige, zapatillas, camiseta granate…"));
        cx.subscribe(&busqueda, |p, campo, ev: &EventoCampo, cx| {
            if *ev == EventoCampo::Cambio {
                p.filtro.consulta = campo.read(cx).texto().to_owned();
                cx.notify();
            }
        })
        .detach();
        let maletas = cx.new(|cx| Maletas::new(datos.clone(), window, cx));
        Self {
            datos,
            pestana: Pestana::Armario,
            busqueda,
            filtro: FiltroArmario::default(),
            rejilla: UniformListScrollHandle::new(),
            ancho: Medida::default(),
            medida_conjuntos: Medida::default(),
            detalle: None,
            visor: Visor::default(),
            conjunto: None,
            editor: None,
            nuevo_conjunto: None,
            editar_conjunto: None,
            confirmar: None,
            aviso: None,
            planificar: None,
            lavado_abiertos: HashMap::new(),
            medidas_lavado: RefCell::new(HashMap::new()),
            menu_lavado: None,
            maletas,
            importar: None,
        }
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    fn lavado_abierto(&self, estado: EstadoLavado) -> bool {
        self.lavado_abiertos.get(estado.texto()).copied().unwrap_or(estado != EstadoLavado::Disponible)
    }
}

impl Render for PantallaRopa {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let pestanas: Vec<Pestana> = self.datos.read(cx).espacio.pestanas_ropa().into_iter().filter_map(Pestana::de_id).collect();
        if !pestanas.contains(&self.pestana) {
            self.pestana = pestanas.first().copied().unwrap_or(Pestana::Armario);
        }
        let cuerpo = match self.pestana {
            Pestana::Armario => armario::vista(self, &tema, window, cx),
            Pestana::Conjuntos => conjuntos::vista(self, &tema, window, cx),
            Pestana::Planificador => planificador::vista(self, &tema, cx),
            Pestana::Lavanderia => lavanderia::vista(self, &tema, cx),
            Pestana::Estadisticas => estadisticas::vista(self, &tema, cx),
            Pestana::Maletas => self.maletas.clone().into_any_element(),
        };
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(cabecera(&tema, cx))
            .child(div().h(px(6.0)).flex_none())
            .child(barra(self.pestana, &pestanas, &tema, cx))
            .child(div().h(px(8.0)).flex_none())
            .child(div().flex_1().min_h_0().child(cuerpo))
            .children(self.detalle.as_deref().and_then(|id| detalle::dialogo(self, id, &tema, window, cx)))
            .children(self.conjunto.as_deref().and_then(|id| conjuntos::ver::dialogo(self, id, &tema, window, cx)))
            .children(self.editor.clone())
            .children(self.importar.clone())
            .children(self.nuevo_conjunto.clone())
            .children(self.editar_conjunto.clone())
            .children(planificador::dialogo(self, &tema, cx))
            .children(lavanderia::menu(self, cx))
            .children(self.confirmar.as_ref().map(|c| acciones::confirmacion(c, &tema, cx)))
            .children(self.aviso.as_ref().map(|(t, _)| Aviso::new(t.clone())))
    }
}

/// Título con «Importar» y «Añadir prenda».
fn cabecera(tema: &Tema, cx: &Context<PantallaRopa>) -> Div {
    let importar =
        boton::secundario_cabecera("importar-ropa", i::FILE_DOWNLOAD_OUTLINED, "Importar", tema).on_click(cx.listener(|p, _, _, cx| p.abrir_importar(cx)));
    let anadir =
        boton::accion_cabecera("anadir-prenda", i::ADD_ROUNDED, "Añadir prenda").on_click(cx.listener(|p, _, window, cx| p.abrir_editor(None, window, cx)));
    let botones = div().flex().items_center().child(importar).child(div().w(px(10.0))).child(anadir);
    pagina::cabecera("Ropa", botones, tema)
}

fn barra(actual: Pestana, pestanas: &[Pestana], tema: &Tema, cx: &Context<PantallaRopa>) -> Div {
    pestanas::barra(pestanas.iter().map(|&p| {
        pestanas::pestana(p.texto(), p.texto(), p == actual, tema).on_click(cx.listener(move |pantalla, _, _, cx| {
            pantalla.pestana = p;
            cx.notify();
        }))
    }))
}
