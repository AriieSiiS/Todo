//! «Nuevo pago fijo» y «Editar pago fijo» (`_FixedPaymentDialog`): un
//! `AlertDialog` de 520 con nombre, importe, categoría, método,
//! frecuencia, próxima fecha y el aviso.

use chrono::{Duration, NaiveDate};
use gpui_kit::{div, prelude::*, px, AnyElement, App, AppContext, Context, Div, Entity, EventEmitter, Stateful, Window};
use todo_aplicacion::gastos::{fecha_corta, leer_importe, texto_aviso, DatosPagoFijo, OPCIONES_AVISO};
use todo_dominio::gastos::FrecuenciaPago;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::formulario::{campo_lista, con_error, con_etiqueta, hueco, menu_lista, PRIORIDAD_EDITOR};
use crate::datos::Datos;
use crate::editores::Cerrar;

const OBLIGATORIO: &str = "Este campo es obligatorio.";
const IMPORTE_MALO: &str = "Introduce un importe válido.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lista {
    Categoria,
    Metodo,
    Frecuencia,
    Aviso,
}

impl Lista {
    fn indice(self) -> usize {
        self as usize
    }
}

pub struct EditorPagoFijo {
    datos: Entity<Datos>,
    id: Option<String>,
    nombre: Entity<Campo>,
    importe: Entity<Campo>,
    intervalo: Entity<Campo>,
    categoria: Option<String>,
    metodo: Option<String>,
    frecuencia: FrecuenciaPago,
    proximo: NaiveDate,
    antelacion: i64,
    errores: (Option<&'static str>, Option<&'static str>),
    lista: Option<Lista>,
    medidas: [Medida; 4],
    selector: Option<Entity<SelectorFecha>>,
}

impl EventEmitter<Cerrar> for EditorPagoFijo {}

fn campo(texto: &str, etiqueta: &'static str, window: &mut Window, cx: &mut Context<EditorPagoFijo>) -> Entity<Campo> {
    let tema = Tema::actual(cx);
    let entidad = cx.new(|cx| Campo::new(texto, Estilo::campo(&tema), window, cx).etiqueta(etiqueta));
    cx.subscribe(&entidad, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
    entidad
}

impl EditorPagoFijo {
    pub fn new(datos: Entity<Datos>, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let e = &datos.read(cx).espacio;
        let p = id.as_deref().and_then(|id| e.pago_fijo(id)).cloned();
        let hoy = e.ahora().date();
        let categoria = p.as_ref().map_or_else(|| e.estado.categorias_gasto.first().map(|c| c.id.clone()), |p| Some(p.categoria.clone()));
        let metodo = p.as_ref().map_or_else(|| e.estado.metodos_pago.first().map(|m| m.id.clone()), |p| p.metodo.clone());
        let importe = p.as_ref().map(|p| format!("{:.2}", p.importe).replace('.', ",")).unwrap_or_default();
        Self {
            nombre: campo(&p.as_ref().map(|p| p.nombre.clone()).unwrap_or_default(), "Nombre", window, cx),
            importe: campo(&importe, "Importe", window, cx),
            intervalo: campo(&p.as_ref().and_then(|p| p.intervalo.clone()).unwrap_or_default(), "Cada cuántos días", window, cx),
            frecuencia: p.as_ref().map_or(FrecuenciaPago::Mensual, |p| p.frecuencia),
            proximo: p.as_ref().map_or(hoy, |p| p.proximo.dia()),
            antelacion: p.as_ref().map_or(3, |p| p.dias_aviso()),
            datos,
            id,
            categoria,
            metodo,
            errores: (None, None),
            lista: None,
            medidas: Default::default(),
            selector: None,
        }
    }

    fn abrir_fecha(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let hoy = self.datos.read(cx).espacio.ahora().date();
        let (primera, ultima, inicial) = (hoy - Duration::days(365), hoy + Duration::days(3650), self.proximo);
        let selector = cx.new(|cx| SelectorFecha::new(inicial, primera, ultima, hoy, cx));
        cx.subscribe_in(&selector, window, |e, _, evento: &EventoFecha, _, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                e.proximo = *dia;
            }
            e.selector = None;
            cx.notify();
        })
        .detach();
        self.selector = Some(selector);
        cx.notify();
    }

    /// `_save`: hace falta nombre, importe y categoría.
    fn guardar(&mut self, cx: &mut Context<Self>) {
        let nombre = self.nombre.read(cx).texto().trim().to_owned();
        let importe = leer_importe(self.importe.read(cx).texto());
        self.errores = (nombre.is_empty().then_some(OBLIGATORIO), importe.is_none().then_some(IMPORTE_MALO));
        let (Some(importe), Some(categoria), false) = (importe, self.categoria.clone(), nombre.is_empty()) else {
            cx.notify();
            return;
        };
        let datos = DatosPagoFijo {
            nombre,
            importe,
            categoria,
            metodo: self.metodo.clone(),
            frecuencia: self.frecuencia,
            intervalo: self.intervalo.read(cx).texto().to_owned(),
            proximo: self.proximo,
            antelacion: self.antelacion,
        };
        let id = self.id.clone();
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match &id {
                Some(id) => e.editar_pago_fijo(id, &datos),
                None => {
                    e.crear_pago_fijo(&datos);
                }
            })
        });
        cx.emit(Cerrar);
    }

    /// Opciones de cada lista, con su valor como texto.
    fn opciones(&self, lista: Lista, cx: &App) -> Vec<(Option<String>, String)> {
        let e = &self.datos.read(cx).espacio;
        match lista {
            Lista::Categoria => e.estado.categorias_gasto.iter().map(|c| (Some(c.id.clone()), c.nombre.clone())).collect(),
            Lista::Metodo => {
                std::iter::once((None, "Sin método".to_owned())).chain(e.estado.metodos_pago.iter().map(|m| (Some(m.id.clone()), m.nombre.clone()))).collect()
            }
            Lista::Frecuencia => FrecuenciaPago::TODOS.iter().map(|f| (Some(f.texto().to_owned()), f.nombre().to_owned())).collect(),
            Lista::Aviso => {
                let mut dias: Vec<i64> = OPCIONES_AVISO.to_vec();
                if !dias.contains(&self.antelacion) {
                    dias.push(self.antelacion);
                    dias.sort_unstable();
                }
                dias.into_iter().map(|d| (Some(d.to_string()), texto_aviso(d))).collect()
            }
        }
    }

    fn valor(&self, lista: Lista) -> Option<String> {
        match lista {
            Lista::Categoria => self.categoria.clone(),
            Lista::Metodo => self.metodo.clone(),
            Lista::Frecuencia => Some(self.frecuencia.texto().to_owned()),
            Lista::Aviso => Some(self.antelacion.to_string()),
        }
    }

    fn poner(&mut self, lista: Lista, valor: Option<String>) {
        match lista {
            Lista::Categoria => self.categoria = valor,
            Lista::Metodo => self.metodo = valor,
            Lista::Frecuencia => self.frecuencia = FrecuenciaPago::desde_texto(valor.as_deref().unwrap_or_default()),
            Lista::Aviso => self.antelacion = valor.and_then(|v| v.parse().ok()).unwrap_or(self.antelacion),
        }
    }
}

impl Render for EditorPagoFijo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let alto = (f32::from(window.viewport_size().height) - 48.0 - 160.0).max(200.0);
        let contenido = formulario(self, &tema, window, cx).max_h(px(alto));
        let cancelar = boton::texto("fijo-cancelar", "Cancelar", &tema).on_click(cx.listener(|_, _, _, cx| cx.emit(Cerrar)));
        let texto = if self.id.is_some() { "Guardar" } else { "Crear" };
        let guardar =
            boton::relleno("fijo-guardar", &tema).child(boton::etiqueta(texto, boton::tinta_relleno(&tema))).on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        };
        let titulo = if self.id.is_some() { "Editar pago fijo" } else { "Nuevo pago fijo" };
        let dialogo = Dialogo::new(titulo, contenido, cerrar).sin_ancho_maximo().accion(cancelar).accion(guardar).prioridad(PRIORIDAD_EDITOR);
        div().child(dialogo).children(menu(self, cx)).children(self.selector.clone())
    }
}

fn formulario(e: &EditorPagoFijo, tema: &Tema, window: &Window, cx: &Context<EditorPagoFijo>) -> Stateful<Div> {
    let personalizada = (e.frecuencia == FrecuenciaPago::Personalizada)
        .then(|| div().flex().flex_col().child(hueco(12.0)).child(marco::con_etiqueta(tema, &e.intervalo, None, window, cx)));
    let fecha = boton::contorno_con_icono("fijo-fecha", i::CALENDAR_MONTH_ROUNDED, format!("Próxima fecha: {}", fecha_corta(e.proximo)), tema)
        .on_click(cx.listener(|e, _, window, cx| e.abrir_fecha(window, cx)));
    div()
        .id("formulario-pago-fijo")
        // Hueco para la etiqueta flotante del primer campo, que sobresale.
        .pt(px(8.0))
        .w(px(520.0))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .child(con_error(marco::con_etiqueta(tema, &e.nombre, None, window, cx), e.errores.0, tema))
        .child(hueco(12.0))
        .child(con_error(marco::con_etiqueta(tema, &e.importe, None, window, cx), e.errores.1, tema))
        .child(hueco(12.0))
        .child(lista(e, Lista::Categoria, tema, cx))
        .child(hueco(12.0))
        .child(lista(e, Lista::Metodo, tema, cx))
        .child(hueco(12.0))
        .child(lista(e, Lista::Frecuencia, tema, cx))
        .children(personalizada)
        .child(hueco(12.0))
        .child(div().flex().justify_center().child(fecha))
        .child(hueco(12.0))
        .child(lista(e, Lista::Aviso, tema, cx))
}

fn lista(e: &EditorPagoFijo, lista: Lista, tema: &Tema, cx: &Context<EditorPagoFijo>) -> Div {
    let (id, etiqueta) = match lista {
        Lista::Categoria => ("fijo-categoria", "Categoría"),
        Lista::Metodo => ("fijo-metodo", "Método"),
        Lista::Frecuencia => ("fijo-frecuencia", "Frecuencia"),
        Lista::Aviso => ("fijo-aviso", "Avisarme"),
    };
    let actual = e.valor(lista);
    let texto = e.opciones(lista, cx).into_iter().find(|(id, _)| *id == actual).map(|(_, n)| n).unwrap_or_default();
    let campo = campo_lista(id, texto, &e.medidas[lista.indice()], tema).on_click(cx.listener(move |e, _, _, cx| {
        e.lista = Some(lista);
        cx.notify();
    }));
    con_etiqueta(campo, etiqueta, tema)
}

fn menu(e: &EditorPagoFijo, cx: &Context<EditorPagoFijo>) -> Option<AnyElement> {
    let lista = e.lista?;
    let opciones = e.opciones(lista, cx);
    let actual = e.valor(lista);
    let elegida = opciones.iter().position(|(id, _)| *id == actual).unwrap_or(0);
    let nombres = opciones.iter().map(|(_, n)| n.clone()).collect();
    let ids: Vec<Option<String>> = opciones.into_iter().map(|(id, _)| id).collect();
    Some(menu_lista(
        (nombres, elegida),
        &e.medidas[lista.indice()],
        cx,
        move |e: &mut EditorPagoFijo, n| e.poner(lista, ids.get(n).cloned().flatten()),
        |e| e.lista = None,
    ))
}
