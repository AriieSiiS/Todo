//! Historial visual (`_PlantPhotoHistory`): las fotos fechadas de la
//! planta, «Añadir foto», «Pegar foto», la comparación de dos fotos y
//! «Eliminar foto». Al añadir una se abre `GuardarFoto` para ponerle fecha
//! y observaciones.

use std::rc::Rc;

use chrono::NaiveDate;
use gpui_kit::{div, prelude::*, px, uniform_list, App, AppContext, Context, Div, Entity, EventEmitter, Stateful, UniformListScrollHandle, Window};
use todo_almacen::imagenes;
use todo_aplicacion::plantas::{fecha_corta, foto_nueva, id_foto};
use todo_dominio::plantas::FotoPlanta;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::casilla::casilla;
use todo_ui_kit::dialogo::{self, Accion, Dialogo, Hueco};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::{confirmar, imagen, PRIORIDAD_ENCIMA, SECCION};
use crate::datos::Datos;
use crate::editores::Cerrar;
use crate::pantallas::ropa::imagen::{del_portapapeles, elegir, Nueva};

const ANCHO_MINIMO: f32 = 250.0;
const PROPORCION: f32 = 0.78;
const HUECO: f32 = 12.0;
/// La comparación y «Guardar foto» van encima del historial.
const PRIORIDAD_DIALOGO: usize = PRIORIDAD_ENCIMA + 2;

/// Texto de un `SnackBar` de la página.
pub struct Aviso(pub String);

pub struct Historial {
    datos: Entity<Datos>,
    planta: String,
    elegidas: Vec<String>,
    medida: Medida,
    rejilla: UniformListScrollHandle,
    /// Fotos que se comparan (o la que se amplía).
    comparar: Option<Vec<FotoPlanta>>,
    /// Foto que se va a eliminar (falta confirmarlo).
    borrar: Option<String>,
    guardar: Option<Entity<GuardarFoto>>,
}

impl EventEmitter<Cerrar> for Historial {}
impl EventEmitter<Aviso> for Historial {}

impl Historial {
    pub fn new(datos: Entity<Datos>, planta: String) -> Self {
        Self {
            datos,
            planta,
            elegidas: Vec::new(),
            medida: Medida::default(),
            rejilla: UniformListScrollHandle::new(),
            comparar: None,
            borrar: None,
            guardar: None,
        }
    }

    fn fotos(&self, cx: &App) -> Vec<FotoPlanta> {
        self.datos.read(cx).espacio.planta(&self.planta).map(|p| p.fotos.clone()).unwrap_or_default()
    }

    /// `_add`: del selector de archivos o del portapapeles.
    fn anadir(&mut self, portapapeles: bool, window: &mut Window, cx: &mut Context<Self>) {
        if portapapeles {
            match del_portapapeles(cx) {
                Ok(nueva) => self.abrir_guardar(nueva, window, cx),
                Err(error) => cx.emit(Aviso(format!("No se pudo añadir la foto: {error}"))),
            }
            return;
        }
        cx.spawn_in(window, async move |historial, cx| {
            let Some(elegida) = elegir(cx).await else { return };
            let _ = historial.update_in(cx, |h, window, cx| match elegida {
                Ok(nueva) => h.abrir_guardar(nueva, window, cx),
                Err(error) => cx.emit(Aviso(format!("No se pudo añadir la foto: {error}"))),
            });
        })
        .detach();
    }

    fn abrir_guardar(&mut self, nueva: Nueva, window: &mut Window, cx: &mut Context<Self>) {
        let (datos, planta) = (self.datos.clone(), self.planta.clone());
        let guardar = cx.new(|cx| GuardarFoto::new(datos, planta, nueva, window, cx));
        cx.subscribe(&guardar, |h, _, _: &Cerrar, cx| {
            h.guardar = None;
            cx.notify();
        })
        .detach();
        self.guardar = Some(guardar);
        cx.notify();
    }

    fn elegir_foto(&mut self, foto: &str, cx: &mut Context<Self>) {
        if let Some(n) = self.elegidas.iter().position(|f| f == foto) {
            self.elegidas.remove(n);
        } else if self.elegidas.len() < 2 {
            self.elegidas.push(foto.to_owned());
        }
        cx.notify();
    }

    fn eliminar(&mut self, cx: &mut Context<Self>) {
        let Some(foto) = self.borrar.take() else { return };
        let planta = self.planta.clone();
        let mut sobran = Vec::new();
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| sobran = e.quitar_foto_planta(&planta, &foto)));
        sobran.iter().for_each(|r| imagenes::borrar(SECCION, r));
        self.elegidas.retain(|f| *f != foto);
        cx.notify();
    }

    /// «Eliminar foto del historial».
    fn confirmacion(&self, tema: &Tema, cx: &mut Context<Self>) -> Option<Dialogo> {
        self.borrar.as_ref()?;
        let yo = cx.weak_entity();
        let no: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |h, cx| {
                h.borrar = None;
                cx.notify();
            });
        });
        let textos = ("Eliminar foto del historial", "Se eliminarán esta foto y su nota del historial de la planta.");
        Some(confirmar("foto-planta", textos, no, cx.listener(|h, _, _, cx| h.eliminar(cx)), tema))
    }

    /// «Añadir foto», «Pegar foto» y «Comparar (n/2)».
    fn botones(&self, fotos: &[FotoPlanta], tema: &Tema, cx: &mut Context<Self>) -> Div {
        let elegidas: Vec<FotoPlanta> = fotos.iter().filter(|f| self.elegidas.contains(&f.id)).cloned().collect();
        let anadir = boton::relleno_con_icono("historial-anadir", i::ADD_PHOTO_ALTERNATE_OUTLINED, "Añadir foto", tema)
            .on_click(cx.listener(|h, _, window, cx| h.anadir(false, window, cx)));
        let pegar = boton::contorno_icono_tinta("historial-pegar", i::CONTENT_PASTE_ROUNDED, "Pegar foto", tema)
            .on_click(cx.listener(|h, _, window, cx| h.anadir(true, window, cx)));
        let n = elegidas.len();
        let mut comparar = boton::contorno_icono_tinta("historial-comparar", i::COMPARE_OUTLINED, format!("Comparar ({n}/2)"), tema);
        comparar = if n == 2 {
            comparar.on_click(cx.listener(move |h, _, _, cx| {
                h.comparar = Some(elegidas.clone());
                cx.notify();
            }))
        } else {
            comparar.opacity(0.38).cursor_default()
        };
        div().flex().flex_wrap().gap(px(8.0)).child(anadir).child(pegar).child(comparar)
    }
}

/// Columnas (al menos 2) y tamaño de tarjeta para el ancho medido.
fn medidas(ancho: f32) -> (usize, f32, f32) {
    let columnas = ((ancho / ANCHO_MINIMO).floor() as usize).max(2);
    let ancho_tarjeta = ((ancho - (columnas - 1) as f32 * HUECO) / columnas as f32).max(0.0);
    (columnas, ancho_tarjeta, ancho_tarjeta / PROPORCION)
}

impl Render for Historial {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let nombre = self.datos.read(cx).espacio.planta(&self.planta).map_or_else(|| "Planta".to_owned(), |p| p.nombre.clone());
        let fotos = self.fotos(cx);
        let cerrar_boton = boton::de_icono("cerrar-historial", i::CLOSE, tema.m3_variante).on_click(cx.listener(|_, _, _, cx| cx.emit(Cerrar)));
        let arriba = div()
            .flex()
            .items_center()
            .child(div().flex_1().min_w_0().child(Texto::titulo_grande(format!("Historial visual · {nombre}"), tema.texto_fuerte)))
            .child(cerrar_boton);
        let cuerpo = if fotos.is_empty() {
            div().size_full().flex().items_center().justify_center().child(Texto::cuerpo("Todavía no hay fotos fechadas de este ejemplar.", tema.texto_fuerte))
        } else {
            rejilla(self, fotos.len(), window, cx)
        };
        let ayuda = "Marca dos fotos para comparar la evolución. Pulsa una imagen para ampliarla.";
        let contenido = div()
            .size_full()
            .p(px(22.0))
            .flex()
            .flex_col()
            .child(arriba)
            .child(div().h(px(10.0)).flex_none())
            .child(self.botones(&fotos, &tema, cx))
            .child(div().h(px(12.0)).flex_none())
            .child(Texto::cuerpo(ayuda, tema.texto_fuerte))
            .child(div().h(px(12.0)).flex_none())
            .child(div().flex_1().min_h_0().child(cuerpo));
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        });
        let hueco = Hueco::con_margen(1040.0, 760.0, 28.0, (28.0, 28.0));
        let confirmacion = self.confirmacion(&tema, cx);
        div()
            .child(dialogo::libre("historial-planta", hueco, contenido, (cerrar, PRIORIDAD_ENCIMA)).dibujar(window, cx))
            .children(self.comparar.clone().map(|fotos| comparacion(fotos, &tema, window, cx)))
            .children(self.guardar.clone())
            .children(confirmacion)
    }
}

/// Rejilla perezosa de las fotos.
fn rejilla(h: &Historial, cuantas: usize, window: &mut Window, cx: &mut Context<Historial>) -> Div {
    let ancho = f32::from(h.medida.limites().size.width);
    if ancho < 1.0 {
        window.request_animation_frame();
    }
    let (columnas, _, _) = medidas(ancho);
    let lista = uniform_list(
        "rejilla-historial",
        cuantas.div_ceil(columnas),
        cx.processor(move |h: &mut Historial, rango: std::ops::Range<usize>, _, cx| {
            let tema = Tema::actual(cx);
            let (columnas, ancho_t, alto_t) = medidas(f32::from(h.medida.limites().size.width));
            let fotos = h.fotos(cx);
            let llenas = h.elegidas.len() == 2;
            rango
                .map(|fila| {
                    let tarjetas = fotos.iter().skip(fila * columnas).take(columnas).enumerate().map(|(n, foto)| {
                        let marcada = h.elegidas.contains(&foto.id);
                        let x = n as f32 * (ancho_t + HUECO);
                        div().absolute().top_0().left(px(x)).child(tarjeta(foto, (marcada, llenas && !marcada), (ancho_t, alto_t), &tema, cx))
                    });
                    div().relative().h(px(alto_t + HUECO)).children(tarjetas)
                })
                .collect()
        }),
    )
    .track_scroll(&h.rejilla)
    .size_full();
    div().relative().size_full().child(h.medida.capa()).child(lista)
}

/// La miniatura (pulsarla la amplía), la casilla, la fecha, la papelera
/// y la nota.
fn tarjeta(foto: &FotoPlanta, (marcada, bloqueada): (bool, bool), (ancho, alto): (f32, f32), tema: &Tema, cx: &Context<Historial>) -> Stateful<Div> {
    let ampliar = foto.clone();
    let imagen = div()
        .id(gpui_kit::SharedString::from(format!("foto-{}", foto.id)))
        .flex_1()
        .min_h_0()
        .cursor_pointer()
        .child(imagen::contenida(&foto.miniatura))
        .on_click(cx.listener(move |h, _, _, cx| {
            h.comparar = Some(vec![ampliar.clone()]);
            cx.notify();
        }));
    let fila = fila(foto, (marcada, bloqueada), tema, cx);
    let nota = (!foto.notas.is_empty())
        .then(|| div().flex_none().pt(px(0.0)).px(px(10.0)).pb(px(10.0)).child(Texto::cuerpo(foto.notas.clone(), tema.texto_fuerte).max_lineas(2)));
    div()
        .id(gpui_kit::SharedString::from(format!("tarjeta-{}", foto.id)))
        .relative()
        .w(px(ancho))
        .h(px(alto))
        .flex()
        .flex_col()
        .bg(tema.panel)
        .rounded(px(18.0))
        .overflow_hidden()
        .child(imagen)
        .child(fila)
        .children(nota)
        .child(borde_de_color(tema.borde_panel, 18.0))
}

/// Casilla para comparar, fecha y papelera.
fn fila(foto: &FotoPlanta, (marcada, bloqueada): (bool, bool), tema: &Tema, cx: &Context<Historial>) -> Div {
    let id = foto.id.clone();
    let mut caja = casilla(format!("elegir-{}", foto.id), marcada, None, tema);
    caja = if bloqueada { caja.opacity(0.38).cursor_default() } else { caja.on_click(cx.listener(move |h, _, _, cx| h.elegir_foto(&id, cx))) };
    let id = foto.id.clone();
    let papelera = boton::de_icono(format!("borrar-{}", foto.id), i::DELETE_OUTLINE_ROUNDED, tema.m3_variante).on_click(cx.listener(move |h, _, _, cx| {
        h.borrar = Some(id.clone());
        cx.notify();
    }));
    div()
        .flex_none()
        .px(px(10.0))
        .flex()
        .items_center()
        .child(caja)
        .child(div().flex_1().min_w_0().child(Texto::cuerpo(fecha_corta(foto.tomada.componentes()), tema.texto_fuerte).una_linea()))
        .child(papelera)
}

/// `_comparePlantPhotos`: dos fotos (o una) con su fecha y su nota.
fn comparacion(fotos: Vec<FotoPlanta>, tema: &Tema, window: &Window, cx: &mut Context<Historial>) -> gpui_kit::AnyElement {
    let titulo = if fotos.len() == 2 { "Comparar evolución" } else { "Foto del ejemplar" };
    let cerrar_boton = boton::de_icono("cerrar-comparar", i::CLOSE, tema.m3_variante).on_click(cx.listener(|h, _, _, cx| {
        h.comparar = None;
        cx.notify();
    }));
    let columnas = fotos.iter().map(|foto| {
        let nota = (!foto.notas.is_empty()).then(|| Texto::cuerpo(foto.notas.clone(), tema.texto_fuerte).max_lineas(4));
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .p(px(8.0))
            .flex()
            .flex_col()
            .items_center()
            .child(Texto::cuerpo(fecha_corta(foto.tomada.componentes()), tema.texto_fuerte).peso(700))
            .child(div().w_full().flex_1().min_h_0().child(imagen::contenida(&foto.imagen)))
            .children(nota)
    });
    let contenido = div()
        .size_full()
        .p(px(20.0))
        .flex()
        .flex_col()
        .child(div().flex().items_center().child(div().flex_1().child(Texto::titulo_grande(titulo, tema.texto_fuerte))).child(cerrar_boton))
        .child(div().flex_1().min_h_0().flex().children(columnas));
    let yo = cx.weak_entity();
    let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
        let _ = yo.update(cx, |h, cx| {
            h.comparar = None;
            cx.notify();
        });
    });
    dialogo::libre("comparar-fotos", Hueco::con_margen(1100.0, 760.0, 28.0, (28.0, 28.0)), contenido, (cerrar, PRIORIDAD_DIALOGO)).dibujar(window, cx)
}

/// «Guardar foto del ejemplar» (`_savePlantHistoryPhoto`): la foto, su
/// fecha (hoy por defecto) y las observaciones.
pub struct GuardarFoto {
    datos: Entity<Datos>,
    planta: String,
    nueva: Nueva,
    dia: NaiveDate,
    notas: Entity<Campo>,
    selector: Option<Entity<SelectorFecha>>,
    ocupado: bool,
    error: Option<String>,
}

impl EventEmitter<Cerrar> for GuardarFoto {}

impl GuardarFoto {
    fn new(datos: Entity<Datos>, planta: String, nueva: Nueva, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let notas = cx.new(|cx| {
            Campo::new("", Estilo::campo(&tema), window, cx).lineas(1, Some(3)).etiqueta("Observaciones").pista("Hojas nuevas, trasplante, cambios…")
        });
        cx.subscribe(&notas, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        let dia = chrono::Local::now().date_naive();
        Self { datos, planta, nueva, dia, notas, selector: None, ocupado: false, error: None }
    }

    fn abrir_fecha(&mut self, cx: &mut Context<Self>) {
        let hoy = chrono::Local::now().date_naive();
        let primera = NaiveDate::from_ymd_opt(2000, 1, 1).unwrap_or(hoy);
        let selector = cx.new(|cx| SelectorFecha::new(self.dia.clamp(primera, hoy), primera, hoy, hoy, cx));
        cx.subscribe(&selector, |g, _, evento: &EventoFecha, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                g.dia = *dia;
            }
            g.selector = None;
            cx.notify();
        })
        .detach();
        self.selector = Some(selector);
        cx.notify();
    }

    /// Copia la foto en segundo plano y la añade al historial.
    fn guardar(&mut self, cx: &mut Context<Self>) {
        if self.ocupado {
            return;
        }
        self.ocupado = true;
        self.error = None;
        cx.notify();
        let (planta, foto, bytes) = (self.planta.clone(), id_foto(), self.nueva.bytes.clone());
        let clave = format!("{planta}-{foto}");
        cx.spawn(async move |guardar, cx| {
            let copia = cx.background_executor().spawn(async move { imagenes::importar(SECCION, &clave, &bytes) }).await;
            let _ = guardar.update(cx, |g, cx| match copia {
                Ok(c) => {
                    let notas = g.notas.read(cx).texto().to_owned();
                    let nueva = foto_nueva(foto, g.dia, &notas, (c.imagen, c.miniatura, c.sha));
                    g.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.anadir_foto_planta(&planta, nueva)));
                    g.ocupado = false;
                    cx.emit(Cerrar);
                }
                Err(error) => {
                    g.ocupado = false;
                    g.error = Some(format!("No se pudo guardar la foto: {error}"));
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

impl Render for GuardarFoto {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let apagado = if self.ocupado { 0.38 } else { 1.0 };
        let fecha = boton::texto_con_icono("foto-fecha", i::CALENDAR_TODAY_OUTLINED, fecha_corta(self.dia.and_time(chrono::NaiveTime::MIN)), &tema)
            .opacity(apagado)
            .on_click(cx.listener(|g, _, _, cx| {
                if !g.ocupado {
                    g.abrir_fecha(cx);
                }
            }));
        let error = self.error.clone().map(|e| Texto::cuerpo(e, todo_ui_kit::tema::argb(0xFFF4_4336)));
        let contenido = div()
            .w(px(480.0))
            .flex()
            .flex_col()
            .items_center()
            .child(div().w_full().h(px(180.0)).child(self.nueva.dibujar(&tema)))
            .child(fecha)
            .child(div().w_full().child(marco::con_etiqueta(&tema, &self.notas, None, window, cx)))
            .children(error);
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |g, cx| {
                if !g.ocupado {
                    cx.emit(Cerrar);
                }
            });
        });
        let no = cerrar.clone();
        let cancelar = boton::texto("foto-cancelar", "Cancelar", &tema).opacity(apagado).on_click(move |_, w, cx| no(w, cx));
        let texto = if self.ocupado { "Guardando…" } else { "Guardar foto" };
        let guardar = boton::relleno_de_color("foto-guardar", texto, tema.acento, boton::tinta_relleno(&tema))
            .opacity(apagado)
            .on_click(cx.listener(|g, _, _, cx| g.guardar(cx)));
        let dialogo =
            Dialogo::new("Guardar foto del ejemplar", contenido, move |w, cx| cerrar(w, cx)).accion(cancelar).accion(guardar).prioridad(PRIORIDAD_DIALOGO);
        div().child(dialogo).children(self.selector.clone())
    }
}
