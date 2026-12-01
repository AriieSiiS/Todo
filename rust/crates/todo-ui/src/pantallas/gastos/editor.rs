//! «Nuevo gasto» y «Editar gasto» (`_ExpenseEditorDialog`): un
//! `AlertDialog` de 620 con fecha, importe, concepto, categoría, método,
//! proyecto, nota y si es recurrente.

use chrono::{Datelike, NaiveDate};
use gpui_kit::{div, prelude::*, px, AnyElement, App, AppContext, Context, Div, Entity, EventEmitter, Window};
use todo_aplicacion::gastos::{fecha_corta, leer_importe, texto_importe, DatosGasto};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::formulario::{campo_lista, con_error, con_etiqueta, fila_interruptor, hueco, menu_lista, PRIORIDAD_EDITOR};
use crate::datos::Datos;
use crate::editores::Cerrar;

const IMPORTE_MALO: &str = "Introduce un importe mayor que cero.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lista {
    Categoria,
    Metodo,
    Proyecto,
}

pub struct EditorGasto {
    datos: Entity<Datos>,
    id: Option<String>,
    fecha: NaiveDate,
    importe: Entity<Campo>,
    concepto: Entity<Campo>,
    nota: Entity<Campo>,
    categoria: String,
    metodo: Option<String>,
    proyecto: Option<String>,
    recurrente: bool,
    /// Categoría y método del gasto, que se ofrecen aunque estén inactivos.
    originales: (String, Option<String>),
    error: Option<&'static str>,
    lista: Option<Lista>,
    medidas: [Medida; 3],
    selector: Option<Entity<SelectorFecha>>,
}

impl EventEmitter<Cerrar> for EditorGasto {}

fn campo(texto: &str, etiqueta: &'static str, lineas: usize, window: &mut Window, cx: &mut Context<EditorGasto>) -> Entity<Campo> {
    let tema = Tema::actual(cx);
    let entidad = cx.new(|cx| {
        let c = Campo::new(texto, Estilo::campo(&tema), window, cx).etiqueta(etiqueta);
        if lineas > 1 {
            c.lineas(lineas, Some(lineas))
        } else {
            c
        }
    });
    cx.subscribe(&entidad, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
    entidad
}

impl EditorGasto {
    pub fn new(datos: Entity<Datos>, id: Option<String>, inicial: NaiveDate, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let e = &datos.read(cx).espacio;
        let g = id.as_deref().and_then(|id| e.gasto(id)).cloned();
        let categoria = g.as_ref().map_or_else(|| e.estado.categorias_gasto.first().map(|c| c.id.clone()).unwrap_or_default(), |g| g.categoria.clone());
        let metodo = g.as_ref().map_or_else(|| e.estado.metodos_pago.first().map(|m| m.id.clone()), |g| g.metodo.clone());
        let originales = g.as_ref().map(|g| (g.categoria.clone(), g.metodo.clone())).unwrap_or_default();
        Self {
            fecha: g.as_ref().map_or(inicial, |g| g.fecha.dia()),
            importe: campo(&g.as_ref().map(|g| texto_importe(g.importe)).unwrap_or_default(), "Importe", 1, window, cx),
            concepto: campo(&g.as_ref().map(|g| g.concepto.clone()).unwrap_or_default(), "Concepto", 1, window, cx),
            nota: campo(&g.as_ref().and_then(|g| g.nota.clone()).unwrap_or_default(), "Nota opcional", 3, window, cx),
            proyecto: g.as_ref().and_then(|g| g.proyectos.first().cloned()),
            recurrente: g.as_ref().is_some_and(|g| g.recurrente),
            datos,
            id,
            categoria,
            metodo,
            originales,
            error: None,
            lista: None,
            medidas: Default::default(),
            selector: None,
        }
    }

    fn abrir_fecha(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let hoy = self.datos.read(cx).espacio.dia_logico();
        let primera = NaiveDate::from_ymd_opt(self.fecha.year() - 5, 1, 1).unwrap_or(hoy);
        let ultima = NaiveDate::from_ymd_opt(self.fecha.year() + 5, 1, 1).unwrap_or(hoy);
        let inicial = self.fecha;
        let selector = cx.new(|cx| SelectorFecha::new(inicial, primera, ultima, hoy, cx));
        cx.subscribe_in(&selector, window, |e, _, evento: &EventoFecha, _, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                e.fecha = *dia;
            }
            e.selector = None;
            cx.notify();
        })
        .detach();
        self.selector = Some(selector);
        cx.notify();
    }

    /// `_save`: sin importe positivo o sin categoría no se guarda.
    fn guardar(&mut self, cx: &mut Context<Self>) {
        let importe = leer_importe(self.importe.read(cx).texto()).filter(|v| *v > 0.0);
        let Some(importe) = importe.filter(|_| !self.categoria.is_empty()) else {
            self.error = importe.is_none().then_some(IMPORTE_MALO);
            cx.notify();
            return;
        };
        let datos = DatosGasto {
            fecha: self.fecha,
            concepto: self.concepto.read(cx).texto().to_owned(),
            importe,
            categoria: self.categoria.clone(),
            metodo: self.metodo.clone(),
            proyecto: self.proyecto.clone(),
            nota: self.nota.read(cx).texto().to_owned(),
            recurrente: self.recurrente,
        };
        let id = self.id.clone();
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match &id {
                Some(id) => e.editar_gasto(id, &datos),
                None => {
                    e.crear_gasto(&datos);
                }
            })
        });
        cx.emit(Cerrar);
    }

    /// Opciones de cada lista: `(id, nombre)`; `None` es «Sin …».
    fn opciones(&self, lista: Lista, cx: &App) -> Vec<(Option<String>, String)> {
        let e = &self.datos.read(cx).espacio;
        match lista {
            Lista::Categoria => {
                e.estado.categorias_gasto.iter().filter(|c| c.activa || c.id == self.originales.0).map(|c| (Some(c.id.clone()), c.nombre.clone())).collect()
            }
            Lista::Metodo => std::iter::once((None, "Sin método".to_owned()))
                .chain(
                    e.estado
                        .metodos_pago
                        .iter()
                        .filter(|m| m.activo || self.originales.1.as_ref() == Some(&m.id))
                        .map(|m| (Some(m.id.clone()), m.nombre.clone())),
                )
                .collect(),
            Lista::Proyecto => {
                std::iter::once((None, "Sin proyecto".to_owned())).chain(e.estado.proyectos.iter().map(|p| (Some(p.id.clone()), p.nombre.clone()))).collect()
            }
        }
    }

    fn valor(&self, lista: Lista) -> Option<String> {
        match lista {
            Lista::Categoria => Some(self.categoria.clone()).filter(|c| !c.is_empty()),
            Lista::Metodo => self.metodo.clone(),
            Lista::Proyecto => self.proyecto.clone(),
        }
    }

    fn poner(&mut self, lista: Lista, valor: Option<String>) {
        match lista {
            Lista::Categoria => self.categoria = valor.unwrap_or_default(),
            Lista::Metodo => self.metodo = valor,
            Lista::Proyecto => self.proyecto = valor,
        }
    }
}

impl Render for EditorGasto {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let alto = (f32::from(window.viewport_size().height) - 48.0 - 160.0).max(200.0);
        let contenido = formulario(self, &tema, window, cx).max_h(px(alto));
        let cancelar = boton::texto("gasto-cancelar", "Cancelar", &tema).on_click(cx.listener(|_, _, _, cx| cx.emit(Cerrar)));
        let texto = if self.id.is_some() { "Guardar cambios" } else { "Guardar gasto" };
        let guardar = boton::relleno("gasto-guardar", &tema)
            .child(boton::etiqueta(texto, boton::tinta_relleno(&tema)))
            .on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        };
        let titulo = if self.id.is_some() { "Editar gasto" } else { "Nuevo gasto" };
        let dialogo = Dialogo::new(titulo, contenido, cerrar).sin_ancho_maximo().accion(cancelar).accion(guardar).prioridad(PRIORIDAD_EDITOR);
        div().child(dialogo).children(menu(self, cx)).children(self.selector.clone())
    }
}

fn formulario(e: &EditorGasto, tema: &Tema, window: &Window, cx: &Context<EditorGasto>) -> gpui_kit::Stateful<Div> {
    let fecha = boton::contorno_con_icono("gasto-fecha", i::CALENDAR_MONTH_ROUNDED, fecha_corta(e.fecha), tema)
        .w_full()
        .on_click(cx.listener(|e, _, window, cx| e.abrir_fecha(window, cx)));
    let fila = div()
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(fecha))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(con_error(marco::con_etiqueta(tema, &e.importe, None, window, cx), e.error, tema)));
    let recurrente = fila_interruptor("gasto-recurrente", "Gasto recurrente", e.recurrente, tema).on_click(cx.listener(|e, _, _, cx| {
        e.recurrente = !e.recurrente;
        cx.notify();
    }));
    div()
        .id("formulario-gasto")
        // Hueco para la etiqueta flotante del primer campo, que sobresale.
        .pt(px(8.0))
        .w(px(620.0))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .child(fila)
        .child(hueco(12.0))
        .child(marco::con_etiqueta(tema, &e.concepto, None, window, cx))
        .child(hueco(12.0))
        .child(lista(e, Lista::Categoria, tema, cx))
        .child(hueco(12.0))
        .child(lista(e, Lista::Metodo, tema, cx))
        .child(hueco(12.0))
        .child(lista(e, Lista::Proyecto, tema, cx))
        .child(hueco(12.0))
        .child(marco::con_etiqueta(tema, &e.nota, None, window, cx))
        .child(hueco(8.0))
        .child(recurrente)
        .child(Texto::cuerpo("Recibo o archivo: preparado para una versión futura.", tema.texto_suave))
}

fn indice(lista: Lista) -> usize {
    match lista {
        Lista::Categoria => 0,
        Lista::Metodo => 1,
        Lista::Proyecto => 2,
    }
}

fn lista(e: &EditorGasto, lista: Lista, tema: &Tema, cx: &Context<EditorGasto>) -> Div {
    let (id, etiqueta) = match lista {
        Lista::Categoria => ("gasto-categoria", "Categoría"),
        Lista::Metodo => ("gasto-metodo", "Método de pago"),
        Lista::Proyecto => ("gasto-proyecto", "Proyecto asociado"),
    };
    let actual = e.valor(lista);
    let texto = e.opciones(lista, cx).into_iter().find(|(id, _)| *id == actual).map(|(_, n)| n).unwrap_or_default();
    let campo = campo_lista(id, texto, &e.medidas[indice(lista)], tema).on_click(cx.listener(move |e, _, _, cx| {
        e.lista = Some(lista);
        cx.notify();
    }));
    con_etiqueta(campo, etiqueta, tema)
}

fn menu(e: &EditorGasto, cx: &Context<EditorGasto>) -> Option<AnyElement> {
    let lista = e.lista?;
    let opciones = e.opciones(lista, cx);
    let actual = e.valor(lista);
    let elegida = opciones.iter().position(|(id, _)| *id == actual).unwrap_or(0);
    let nombres = opciones.iter().map(|(_, n)| n.clone()).collect();
    let ids: Vec<Option<String>> = opciones.into_iter().map(|(id, _)| id).collect();
    Some(menu_lista(
        (nombres, elegida),
        &e.medidas[indice(lista)],
        cx,
        move |e: &mut EditorGasto, n| e.poner(lista, ids.get(n).cloned().flatten()),
        |e| e.lista = None,
    ))
}
