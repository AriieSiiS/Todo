//! Ficha de una caja (`_MiniKitDetail`): la cabecera con la foto y cinco
//! pestañas.
//!
//! - `heroe`: la cabecera.
//! - `resumen`: giro de 360°, diagrama del proceso, paleta y notas.
//! - `montaje` y `pintura`: los pasos con su lista y su navegación (`pasos`).
//! - `figuras`: el avance de cada figura.
//! - `galeria`: tus fotos y la referencia oficial.
//! - `fotos`: el visor de fotos a pantalla completa.
//! - `dialogos`: añadir pintura y añadir o editar un paso.
//! - `acciones`: abrir y cerrar diálogos, menús, confirmaciones y avisos.

mod acciones;
mod dialogos;
mod figuras;
mod fotos;
mod galeria;
mod heroe;
mod montaje;
mod pasos;
mod pintura;
mod resumen;

use std::cell::RefCell;
use std::collections::HashMap;

use gpui_kit::{div, prelude::*, px, AppContext, Context, Entity, EventEmitter, FocusHandle, Window};
use todo_dominio::miniaturas::CajaMiniaturas;
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::{pestanas, Tema};

use super::giro::Giro;
use crate::datos::Datos;
use acciones::{Abierto, MenuAbierto};
use fotos::VisorFotos;

pub enum EventoFicha {
    Volver,
    Editar,
    Eliminar,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pestana {
    Resumen,
    Montaje,
    Pintura,
    Figuras,
    Galeria,
}

pub struct Ficha {
    datos: Entity<Datos>,
    caja: String,
    pestana: Pestana,
    paso_pintura: usize,
    paso_montaje: usize,
    giro_resumen: Entity<Giro>,
    giro_pintura: Entity<Giro>,
    /// Zona de la cabecera (para colocar su foto).
    heroe: Medida,
    /// Botones de «Más opciones» y «Marcar todas» (para colgar sus menús).
    boton_paso: Medida,
    boton_todas: Medida,
    botones_figura: RefCell<HashMap<String, Medida>>,
    abierto: Option<Abierto>,
    menu: Option<MenuAbierto>,
    visor: Option<VisorFotos>,
    foco: FocusHandle,
    importando: bool,
    aviso: Option<(String, u32)>,
}

impl EventEmitter<EventoFicha> for Ficha {}

/// Primer paso sin hacer; si están todos hechos, el último.
fn primer_pendiente(hechos: impl Iterator<Item = bool>) -> usize {
    let mut indice = 0;
    for hecho in hechos {
        if !hecho {
            return indice;
        }
        indice += 1;
    }
    indice.saturating_sub(1)
}

impl Ficha {
    pub fn new(datos: Entity<Datos>, caja: String, _: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let (paso_pintura, paso_montaje) = datos
            .read(cx)
            .espacio
            .caja(&caja)
            .map(|c| (primer_pendiente(c.guia.iter().map(|p| p.hecho)), primer_pendiente(c.montaje.iter().map(|p| p.hecho))))
            .unwrap_or_default();
        let giro_resumen = cx.new(|cx| Giro::new(datos.clone(), caja.clone(), "Vista 360° oficial", cx));
        let giro_pintura = cx.new(|cx| Giro::new(datos.clone(), caja.clone(), "Así queda pintada", cx));
        Self {
            datos,
            caja,
            pestana: Pestana::Resumen,
            paso_pintura,
            paso_montaje,
            giro_resumen,
            giro_pintura,
            heroe: Medida::default(),
            boton_paso: Medida::default(),
            boton_todas: Medida::default(),
            botones_figura: RefCell::new(HashMap::new()),
            abierto: None,
            menu: None,
            visor: None,
            foco: cx.focus_handle(),
            importando: false,
            aviso: None,
        }
    }

    pub fn caja(&self) -> &str {
        &self.caja
    }

    fn datos_caja(&self, cx: &Context<Self>) -> Option<CajaMiniaturas> {
        self.datos.read(cx).espacio.caja(&self.caja).cloned()
    }

    fn ir(&mut self, pestana: Pestana, cx: &mut Context<Self>) {
        self.pestana = pestana;
        cx.notify();
    }
}

impl Render for Ficha {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let Some(caja) = self.datos_caja(cx) else { return div() };
        self.paso_pintura = self.paso_pintura.min(caja.guia.len().saturating_sub(1));
        self.paso_montaje = self.paso_montaje.min(caja.montaje.len().saturating_sub(1));
        let cuerpo = match self.pestana {
            Pestana::Resumen => resumen::vista(self, &caja, &tema, cx),
            Pestana::Montaje => montaje::vista(self, &caja, &tema, cx),
            Pestana::Pintura => pintura::vista(self, &caja, &tema, cx),
            Pestana::Figuras => figuras::vista(self, &caja, &tema, cx),
            Pestana::Galeria => galeria::vista(self, &caja, &tema, cx),
        };
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(heroe::vista(self, &caja, cx))
            .child(div().h(px(14.0)).flex_none())
            .child(barra(self.pestana, &caja, &tema, cx))
            .child(div().h(px(14.0)).flex_none())
            .child(div().flex_1().min_h_0().child(cuerpo))
            .children(self.dibujar_menu(&caja, cx))
            .children(self.dibujar_visor(&caja, window, cx))
            .children(self.dibujar_abierto(&tema, cx))
            .children(self.aviso.as_ref().map(|(t, _)| Aviso::new(t.clone())))
    }
}

/// `TabBar` con el número de pasos hechos en Montaje y Pintura.
fn barra(actual: Pestana, caja: &CajaMiniaturas, tema: &Tema, cx: &mut Context<Ficha>) -> gpui_kit::Div {
    let montaje = if caja.montaje.is_empty() { "Montaje".to_owned() } else { format!("Montaje {}/{}", caja.montaje_hecho(), caja.montaje.len()) };
    let pintura = if caja.guia.is_empty() { "Pintura".to_owned() } else { format!("Pintura {}/{}", caja.guia_hecha(), caja.guia.len()) };
    let galeria = if caja.fotos.is_empty() { "Galería".to_owned() } else { format!("Galería · {} tuyas", caja.fotos.len()) };
    let pestanas_ = [
        (Pestana::Resumen, "mini-resumen", "Resumen".to_owned()),
        (Pestana::Montaje, "mini-montaje", montaje),
        (Pestana::Pintura, "mini-pintura", pintura),
        (Pestana::Figuras, "mini-figuras", format!("Figuras {}", caja.figuras.len())),
        (Pestana::Galeria, "mini-galeria", galeria),
    ];
    pestanas::barra(
        pestanas_
            .into_iter()
            .map(|(p, id, texto)| pestanas::pestana(id, texto, p == actual, tema).pr(px(28.0)).on_click(cx.listener(move |f, _, _, cx| f.ir(p, cx)))),
    )
}
