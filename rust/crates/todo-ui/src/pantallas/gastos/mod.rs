//! Pantalla Gastos y pagos (`expenses_page.dart`).
//!
//! - `mod`: estado, cabecera con el mes y el año, pestañas y reparto.
//! - `mensual`: «Vista mensual» y su columna lateral (resumen, últimos
//!   movimientos, filtros y exportación).
//! - `anual`: «Resumen anual» con la tabla por categoría.
//! - `listas`: «Pagos fijos», «Categorías» y «Métodos de pago».
//! - `editor`: «Nuevo gasto» y «Editar gasto».
//! - `pago_fijo`: «Nuevo pago fijo» y «Editar pago fijo».
//! - `dialogos`: menús, nombre de categoría o método y borrar un pago fijo.
//! - `formulario`: listas, interruptores y errores de los editores.
//! - `piezas`: paneles, filas y celdas comunes.

mod anual;
mod dialogos;
mod editor;
mod formulario;
mod listas;
mod mensual;
mod pago_fijo;
mod piezas;

use std::collections::HashMap;

use chrono::Datelike;
use gpui_kit::{div, prelude::*, px, App, AppContext, ClipboardItem, Context, Div, Entity, ScrollHandle, Stateful, Window};
use todo_aplicacion::gastos::{mes_anterior, mes_siguiente, nombre_mes, FiltroGastos, PestanaGastos};
use todo_aplicacion::Espacio;
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::tema::{argb, con_alfa, velo};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use crate::datos::Datos;
use crate::editores::Cerrar;
use dialogos::Nombre;
use editor::EditorGasto;
use pago_fijo::EditorPagoFijo;

/// Diálogos en 10 y sus menús en 12.
const PRIORIDAD: usize = 10;
/// Ancho mínimo para poner la columna lateral al lado (`wide`).
const ANCHO_LATERAL: f32 = 340.0;

/// Menú abierto.
#[derive(Clone, Debug, PartialEq)]
enum MenuGastos {
    Mes,
    Anio,
    Categoria,
    Metodo,
    /// «Más opciones» de un pago fijo.
    Fijo(String),
}

pub struct PantallaGastos {
    datos: Entity<Datos>,
    pestana: PestanaGastos,
    anio: i32,
    mes: u32,
    categoria: Option<String>,
    metodo: Option<String>,
    solo_recurrentes: bool,
    busqueda: Entity<Campo>,
    principal: ScrollHandle,
    lateral: ScrollHandle,
    medida_mes: Medida,
    medida_anio: Medida,
    medida_categoria: Medida,
    medida_metodo: Medida,
    /// Botón «Más opciones» de cada pago fijo.
    medidas_fijos: HashMap<String, Medida>,
    menu: Option<MenuGastos>,
    editor: Option<Entity<EditorGasto>>,
    pago: Option<Entity<EditorPagoFijo>>,
    nombre: Option<(Nombre, Entity<Campo>)>,
    /// Pago fijo por borrar.
    borrar: Option<String>,
    aviso: Option<(String, u32)>,
}

impl PantallaGastos {
    pub fn new(datos: Entity<Datos>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let tema = Tema::actual(cx);
        let busqueda = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Texto o concepto"));
        cx.subscribe(&busqueda, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        let hoy = datos.read(cx).espacio.dia_logico();
        Self {
            datos,
            pestana: PestanaGastos::Mensual,
            anio: hoy.year(),
            mes: hoy.month(),
            categoria: None,
            metodo: None,
            solo_recurrentes: false,
            busqueda,
            principal: ScrollHandle::new(),
            lateral: ScrollHandle::new(),
            medida_mes: Medida::default(),
            medida_anio: Medida::default(),
            medida_categoria: Medida::default(),
            medida_metodo: Medida::default(),
            medidas_fijos: HashMap::new(),
            menu: None,
            editor: None,
            pago: None,
            nombre: None,
            borrar: None,
            aviso: None,
        }
    }

    fn espacio<'a>(&self, cx: &'a App) -> &'a Espacio {
        &self.datos.read(cx).espacio
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    fn filtro(&self, cx: &App) -> FiltroGastos {
        FiltroGastos {
            categoria: self.categoria.clone(),
            metodo: self.metodo.clone(),
            texto: self.busqueda.read(cx).texto().to_owned(),
            solo_recurrentes: self.solo_recurrentes,
        }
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

    fn copiar(&mut self, texto: String, aviso: &str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(texto));
        self.avisar(aviso, cx);
    }

    fn mover_mes(&mut self, adelante: bool, cx: &mut Context<Self>) {
        (self.anio, self.mes) = if adelante { mes_siguiente(self.anio, self.mes) } else { mes_anterior(self.anio, self.mes) };
        cx.notify();
    }

    /// «Limpiar filtros».
    fn limpiar_filtros(&mut self, cx: &mut Context<Self>) {
        self.categoria = None;
        self.metodo = None;
        self.solo_recurrentes = false;
        self.busqueda.update(cx, |c, cx| c.poner_texto(String::new(), cx));
        cx.notify();
    }

    /// `_showExpenseDialog`: nuevo (`None`) o el que se edita.
    fn abrir_gasto(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let (datos, inicial) = (self.datos.clone(), chrono::NaiveDate::from_ymd_opt(self.anio, self.mes, 1).unwrap_or_default());
        let editor = cx.new(|cx| EditorGasto::new(datos, id, inicial, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.editor = None;
            cx.notify();
        })
        .detach();
        self.editor = Some(editor);
        cx.notify();
    }

    /// `_showFixedPaymentDialog`: nuevo (`None`) o el que se edita.
    fn abrir_pago(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let editor = cx.new(|cx| EditorPagoFijo::new(datos, id, window, cx));
        cx.subscribe(&editor, |p, _, _: &Cerrar, cx| {
            p.pago = None;
            cx.notify();
        })
        .detach();
        self.pago = Some(editor);
        cx.notify();
    }
}

impl Render for PantallaGastos {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let pestanas = self.espacio(cx).pestanas_gastos();
        if !pestanas.contains(&self.pestana) {
            self.pestana = pestanas[0];
        }
        let cuerpo = cuerpo(self, &tema, window, cx);
        let aviso = self.aviso.as_ref().map(|(texto, _)| Aviso::new(texto.clone()));
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(cabecera(self, &tema, cx))
            .child(div().h(px(16.0)).flex_none())
            .child(barra(self.pestana, &pestanas, &tema, cx))
            .child(div().h(px(16.0)).flex_none())
            .child(div().flex_1().min_h_0().child(cuerpo))
            .children(dialogos::menu(self, cx))
            .children(self.editor.clone())
            .children(self.pago.clone())
            .children(dialogos::nombre(self, &tema, window, cx))
            .children(dialogos::borrar(self, &tema, cx))
            .children(aviso)
    }
}

/// Contenido de la pestaña: la mensual con su columna al lado.
fn cuerpo(p: &mut PantallaGastos, tema: &Tema, window: &mut Window, cx: &mut Context<PantallaGastos>) -> Div {
    let principal = match p.pestana {
        PestanaGastos::Mensual => mensual::vista(p, tema, cx),
        PestanaGastos::Anual => anual::vista(p, tema, cx),
        PestanaGastos::Fijos => listas::fijos(p, tema, cx),
        PestanaGastos::Categorias => listas::categorias(p, tema, cx),
        PestanaGastos::Metodos => listas::metodos(p, tema, cx),
    };
    let principal = desplazable("gastos-principal", &p.principal).child(principal.flex_none());
    if p.pestana != PestanaGastos::Mensual {
        return div().size_full().flex().flex_col().child(principal);
    }
    let lateral = desplazable("gastos-lateral", &p.lateral).child(mensual::lateral(p, tema, window, cx).flex_none());
    div()
        .size_full()
        .flex()
        .child(div().flex_1().min_w_0().min_h_0().flex().flex_col().child(principal))
        .child(div().w(px(16.0)).flex_none())
        .child(div().w(px(ANCHO_LATERAL)).flex_none().min_h_0().flex().flex_col().child(lateral))
}

/// `ListView` sin barra de desplazamiento.
fn desplazable(id: &'static str, handle: &ScrollHandle) -> Stateful<Div> {
    div().id(id).flex_1().min_h_0().w_full().overflow_y_scroll().track_scroll(handle).flex().flex_col()
}

/// Título, descripción y, debajo a la derecha, el mes, el año y «Nuevo gasto».
fn cabecera(p: &PantallaGastos, tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let titulo = div()
        .flex()
        .flex_col()
        .child(Texto::titulo_pagina("Gastos y pagos", tema.texto_fuerte))
        .child(div().h(px(6.0)))
        .child(Texto::cuerpo("Controla tus gastos mensuales y visualiza totales, balances e historial.", tema.texto_suave));
    let nuevo = boton::accion_cabecera("gastos-nuevo", i::ADD_ROUNDED, "Nuevo gasto").on_click(cx.listener(|p, _, window, cx| p.abrir_gasto(None, window, cx)));
    let controles = div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .child(flecha("gastos-anterior", i::CHEVRON_LEFT_ROUNDED, tema).on_click(cx.listener(|p, _, _, cx| p.mover_mes(false, cx))))
        .child(selector(p, true, tema, cx))
        .child(selector(p, false, tema, cx))
        .child(flecha("gastos-siguiente", i::CHEVRON_RIGHT_ROUNDED, tema).on_click(cx.listener(|p, _, _, cx| p.mover_mes(true, cx))))
        .child(nuevo);
    div().flex_none().flex().flex_col().child(titulo).child(div().h(px(14.0))).child(div().flex().justify_end().child(controles))
}

/// `_IconShell`: `IconButton.filledTonal` sobre el panel.
fn flecha(id: &'static str, icono: char, tema: &Tema) -> Stateful<Div> {
    let (fondo, tinta) = (tema.panel, tema.texto_fuerte);
    div()
        .id(id)
        .size(px(40.0))
        .flex_none()
        .rounded_full()
        .bg(fondo)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(velo(fondo, tinta)))
        .child(Icono::new(icono, tinta))
}

/// `_HeaderSelectPill` del mes (`mes`) o del año.
fn selector(p: &PantallaGastos, mes: bool, tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let (etiqueta, valor, ancho, fondo, borde, grueso) = if mes {
        ("Mes", nombre_mes(p.mes).to_owned(), 176.0, tema.panel_alt, argb(0xFFD6_B86A), 1.4)
    } else {
        ("Año", p.anio.to_string(), 142.0, tema.panel, argb(0xFFE2_D1BD), 1.0)
    };
    let tinta = tema.texto_fuerte;
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(etiqueta, tema.texto_suave).tam(12.0).alto(1.0))
        .child(div().h(px(5.0)))
        .child(Texto::new(valor, tema.texto_fuerte).tam(19.0).peso(800).alto_natural().una_linea());
    let caja = div()
        .id(if mes { "gastos-mes" } else { "gastos-anio" })
        .w(px(ancho))
        .pt(px(9.0))
        .pb(px(10.0))
        .pl(px(18.0))
        .pr(px(12.0))
        .rounded(px(22.0))
        .bg(fondo)
        .border(px(grueso))
        .border_color(borde)
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(move |s| s.bg(velo(fondo, tinta)))
        .child(textos)
        .child(Icono::new(i::KEYBOARD_ARROW_DOWN_ROUNDED, argb(0xFF6E_675C)))
        .on_click(cx.listener(move |p, _, _, cx| {
            p.menu = Some(if mes { MenuGastos::Mes } else { MenuGastos::Anio });
            cx.notify();
        }));
    let medida = if mes { &p.medida_mes } else { &p.medida_anio };
    div().relative().child(caja).child(medida.capa())
}

/// Pestañas (`_ExpenseTabs`): `ChoiceChip` con su icono, verde al elegirla.
fn barra(actual: PestanaGastos, pestanas: &[PestanaGastos], tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let chips = pestanas.iter().map(|&pestana| {
        chip_pestana(pestana, pestana == actual, tema).on_click(cx.listener(move |p, _, _, cx| {
            p.pestana = pestana;
            p.menu = None;
            cx.notify();
        }))
    });
    div().flex_none().flex().items_center().gap(px(8.0)).children(chips)
}

fn icono_pestana(p: PestanaGastos) -> char {
    match p {
        PestanaGastos::Mensual => i::TABLE_CHART_ROUNDED,
        PestanaGastos::Anual => i::BAR_CHART_ROUNDED,
        PestanaGastos::Fijos => i::AUTORENEW_ROUNDED,
        PestanaGastos::Categorias => i::CATEGORY_ROUNDED,
        PestanaGastos::Metodos => i::CREDIT_CARD_ROUNDED,
    }
}

fn chip_pestana(p: PestanaGastos, elegida: bool, tema: &Tema) -> Stateful<Div> {
    let (fondo, tinta) = if elegida { (argb(0xFF7C_9164), argb(0xFFFF_FFFF)) } else { (con_alfa(tema.texto_fuerte, 0.0), tema.texto_fuerte) };
    let icono = if elegida { i::CHECK_ROUNDED } else { icono_pestana(p) };
    let raton = if elegida { velo(fondo, tinta) } else { con_alfa(tinta, 0.08) };
    div()
        .id(p.id())
        .h(px(34.0))
        .pl(px(8.0))
        .pr(px(16.0))
        .flex()
        .flex_none()
        .items_center()
        .rounded(px(16.0))
        .bg(fondo)
        .border_1()
        .border_color(argb(0xFFE3_D5C4))
        .cursor_pointer()
        .hover(move |s| s.bg(raton))
        .child(Icono::new(icono, if elegida { tinta } else { tema.m3_primario }).tam(17.0))
        .child(div().w(px(8.0)))
        .child(Texto::boton(p.texto(), tinta).peso(700).una_linea())
}
