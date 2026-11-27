//! Pantalla Hogar (`household_page.dart`).
//!
//! - `inventario`: búsqueda, píldoras de categorías y la rejilla de artículos.
//! - `ficha`: la ficha de un artículo, con su menú «Archivar».
//! - `editor`: «Añadir compra» y «Editar artículo».
//! - `qr`: la pestaña de códigos QR, el QR con flores y su ampliación.
//! - `gemelo`: la pestaña del gemelo 3D (un WebView con el visor web).
//! - `imagen`: dónde están las imágenes y cómo se pintan.
//!
//! Los archivos de Flutter se leen de `Documents\Todo\household` sin
//! tocarlos; los nuevos se guardan en `Documents\Todo-rust\household`.
//! Compras queda fuera de la migración por ahora.

mod editor;
mod ficha;
mod gemelo;
mod imagen;
mod inventario;
mod qr;

use gpui_kit::{div, prelude::*, px, Context, Div, Entity, UniformListScrollHandle, Window};
use todo_aplicacion::hogar::TODOS;
use todo_aplicacion::Espacio;
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::visor::Visor;
use todo_ui_kit::{boton, iconos as i, pagina, pestanas, Tema};

use crate::datos::Datos;
use crate::editores::Cerrar;
use editor::EditorObjeto;
use gemelo::Gemelo;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pestana {
    Inventario,
    Compras,
    Gemelo,
    Qr,
}

impl Pestana {
    fn de_id(id: &str) -> Option<Self> {
        match id {
            "inventory" => Some(Self::Inventario),
            "shopping" => Some(Self::Compras),
            "twin" => Some(Self::Gemelo),
            "qr" => Some(Self::Qr),
            _ => None,
        }
    }

    fn texto(self) -> &'static str {
        match self {
            Self::Inventario => "Inventario",
            Self::Compras => "Compras",
            Self::Gemelo => "Gemelo 3D",
            Self::Qr => "Códigos QR",
        }
    }
}

pub struct PantallaHogar {
    datos: Entity<Datos>,
    pestana: Pestana,
    busqueda: Entity<Campo>,
    categoria: String,
    rejilla: UniformListScrollHandle,
    /// Zona de la rejilla del inventario y de la de QR (se miden al pintar).
    medida: Medida,
    medida_qr: Medida,
    rejilla_qr: UniformListScrollHandle,
    /// Artículo cuya ficha está abierta, con el zoom de su imagen.
    ficha: Option<String>,
    visor: Visor,
    /// Botón «Más opciones» de la ficha y si su menú está abierto.
    boton_mas: Medida,
    menu_ficha: bool,
    archivar: Option<String>,
    /// QR ampliado.
    qr: Option<String>,
    editor: Option<Entity<EditorObjeto>>,
    aviso: Option<(String, u32)>,
    /// Solo existe mientras se ve su pestaña (al salir se cierra el visor).
    gemelo: Option<Entity<Gemelo>>,
}

impl PantallaHogar {
    pub fn new(datos: Entity<Datos>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let tema = Tema::actual(cx);
        let busqueda = cx.new(|cx| {
            Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Buscar en el hogar").pista("Lavadora, Bosch, cocina, modelo o número de serie…")
        });
        cx.subscribe(&busqueda, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        Self {
            datos,
            pestana: Pestana::Inventario,
            busqueda,
            categoria: TODOS.to_owned(),
            rejilla: UniformListScrollHandle::new(),
            medida: Medida::default(),
            medida_qr: Medida::default(),
            rejilla_qr: UniformListScrollHandle::new(),
            ficha: None,
            visor: Visor::default(),
            boton_mas: Medida::default(),
            menu_ficha: false,
            archivar: None,
            qr: None,
            editor: None,
            aviso: None,
            gemelo: None,
        }
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    /// `SnackBar` de 4 segundos.
    fn avisar(&mut self, texto: impl Into<String>, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |(_, n)| n + 1);
        self.aviso = Some((texto.into(), numero));
        cx.notify();
        cx.spawn(async move |pantalla, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = pantalla.update(cx, |p, cx| {
                if p.aviso.as_ref().is_some_and(|(_, n)| *n == numero) {
                    p.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn abrir_ficha(&mut self, id: &str, cx: &mut Context<Self>) {
        self.ficha = Some(id.to_owned());
        self.visor = Visor::default();
        cx.notify();
    }

    fn cerrar_ficha(&mut self, cx: &mut Context<Self>) {
        self.ficha = None;
        self.menu_ficha = false;
        cx.notify();
    }

    fn ver_qr(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        self.qr = id;
        cx.notify();
    }

    /// Editor de artículo: nuevo (`None`) o el que se edita.
    fn abrir_editor(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.ficha = None;
        self.menu_ficha = false;
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorObjeto::new(datos, id, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor = None;
            cx.notify();
        })
        .detach();
        cx.subscribe(&editor, |p, _, aviso: &editor::Aviso, cx| p.avisar(aviso.0.clone(), cx)).detach();
        self.editor = Some(editor);
        cx.notify();
    }

    fn archivar_confirmado(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.archivar.take() {
            self.cambiar(cx, |e| e.archivar_objeto_hogar(&id));
            self.ficha = None;
        }
        cx.notify();
    }
}

impl Render for PantallaHogar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let pestanas: Vec<Pestana> = self.datos.read(cx).espacio.pestanas_hogar().into_iter().filter_map(Pestana::de_id).collect();
        if !pestanas.contains(&self.pestana) {
            self.pestana = pestanas.first().copied().unwrap_or(Pestana::Inventario);
        }
        if self.pestana != Pestana::Gemelo {
            self.gemelo = None;
        }
        let cuerpo = match self.pestana {
            Pestana::Inventario => inventario::vista(self, &tema, window, cx),
            Pestana::Qr => qr::vista(self, &tema, window, cx),
            Pestana::Gemelo => {
                let gemelo = self.gemelo.get_or_insert_with(|| cx.new(Gemelo::new)).clone();
                let encima = self.editor.is_some() || self.ficha.is_some() || self.qr.is_some();
                gemelo.update(cx, |g, _| g.ocultar(encima));
                gemelo.into_any_element()
            }
            Pestana::Compras => pendiente(self.pestana, &tema).into_any_element(),
        };
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(cabecera(self.pestana, &tema, cx))
            .child(div().h(px(6.0)).flex_none())
            .child(barra(self.pestana, &pestanas, &tema, cx))
            .child(div().h(px(8.0)).flex_none())
            .child(div().flex_1().min_h_0().child(cuerpo))
            .children(self.ficha.clone().and_then(|id| ficha::dialogo(self, &id, &tema, window, cx)))
            .children(ficha::menu(self, &tema, cx))
            .children(self.qr.clone().and_then(|id| qr::ampliado(self, &id, &tema, cx)))
            .children(self.editor.clone())
            .children(self.archivar.is_some().then(|| ficha::confirmacion(&tema, cx)))
            .children(self.aviso.as_ref().map(|(t, _)| Aviso::new(t.clone())))
    }
}

/// Título con «Añadir compra» (o «Añadir a compras» en Compras).
fn cabecera(pestana: Pestana, tema: &Tema, cx: &Context<PantallaHogar>) -> Div {
    let boton = if pestana == Pestana::Compras {
        boton::accion_cabecera("anadir-compras", i::ADD_ROUNDED, "Añadir a compras")
            .on_click(cx.listener(|p, _, _, cx| p.avisar("Compras todavía no está en la versión nueva.", cx)))
    } else {
        boton::accion_cabecera("anadir-compra", i::ADD_ROUNDED, "Añadir compra").on_click(cx.listener(|p, _, window, cx| p.abrir_editor(None, window, cx)))
    };
    pagina::cabecera("Hogar", boton, tema)
}

fn barra(actual: Pestana, pestanas: &[Pestana], tema: &Tema, cx: &Context<PantallaHogar>) -> Div {
    pestanas::barra(pestanas.iter().map(|&p| {
        pestanas::pestana(p.texto(), p.texto(), p == actual, tema).on_click(cx.listener(move |pantalla, _, _, cx| {
            pantalla.pestana = p;
            cx.notify();
        }))
    }))
}

/// Pestañas que todavía no están en la versión nueva.
fn pendiente(pestana: Pestana, tema: &Tema) -> Div {
    let texto = format!("{} todavía no está en la versión nueva.", pestana.texto());
    div().size_full().flex().items_center().justify_center().child(Texto::cuerpo(texto, tema.texto_suave))
}
