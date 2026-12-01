//! Editor de un día (`_JournalEditorDialog`): ánimo, texto, foto y, si la
//! entrada ya existe, «Eliminar» con confirmación.

use std::path::PathBuf;
use std::rc::Rc;

use chrono::NaiveDate;
use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, Entity, EventEmitter, ObjectFit, PathPromptOptions, SharedString, Window};
use todo_almacen::imagenes;
use todo_almacen::rutas::archivo_de;
use todo_aplicacion::formato;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::{self, Accion, Dialogo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::imagen::nitida;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, globo, iconos as i, marco, Tema};

use super::{color_animo, ETIQUETAS_ANIMO, ICONOS_ANIMO, SECCION};
use crate::datos::Datos;
use crate::editores::Cerrar;

const PRIORIDAD: usize = 20;

pub struct EditorDiario {
    datos: Entity<Datos>,
    dia: NaiveDate,
    texto: Entity<Campo>,
    animo: usize,
    /// Foto elegida que se copiará al guardar.
    nueva: Option<PathBuf>,
    quitar: bool,
    guardando: bool,
    error: Option<String>,
    selector: Option<Entity<SelectorFecha>>,
    confirmar: bool,
}

impl EventEmitter<Cerrar> for EditorDiario {}

impl EditorDiario {
    pub fn new(datos: Entity<Datos>, dia: NaiveDate, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let actual = datos.read(cx).espacio.entrada_del_dia(dia).map(|e| (e.texto.clone(), e.animo()));
        let (texto, animo) = actual.unwrap_or_default();
        let campo = cx.new(|cx| Campo::new(&texto, Estilo::campo(&tema), window, cx).etiqueta("¿Cómo ha ido el día?").lineas(6, Some(12)));
        cx.subscribe(&campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        campo.update(cx, |c, cx| c.enfocar(window, cx));
        Self { datos, dia, texto: campo, animo, nueva: None, quitar: false, guardando: false, error: None, selector: None, confirmar: false }
    }

    /// `_cambiarFecha`: carga lo que haya escrito ese día.
    fn cambiar_dia(&mut self, dia: NaiveDate, cx: &mut Context<Self>) {
        let (texto, animo) = self.datos.read(cx).espacio.entrada_del_dia(dia).map(|e| (e.texto.clone(), e.animo())).unwrap_or_default();
        self.texto.update(cx, |c, cx| c.poner_texto(texto, cx));
        (self.dia, self.animo, self.nueva, self.quitar) = (dia, animo, None, false);
        cx.notify();
    }

    fn abrir_fecha(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let hoy = self.datos.read(cx).espacio.ahora().date();
        let (primera, ultima) = (NaiveDate::from_ymd_opt(2000, 1, 1).unwrap_or(hoy), NaiveDate::from_ymd_opt(2100, 12, 31).unwrap_or(hoy));
        let inicial = self.dia;
        let selector = cx.new(|cx| SelectorFecha::new(inicial, primera, ultima, hoy, cx));
        cx.subscribe_in(&selector, window, |e, _, evento: &EventoFecha, _, cx| {
            e.selector = None;
            match evento {
                EventoFecha::Elegida(dia) => e.cambiar_dia(*dia, cx),
                EventoFecha::Cerrar => cx.notify(),
            }
        })
        .detach();
        self.selector = Some(selector);
        cx.notify();
    }

    fn elegir_foto(&mut self, cx: &mut Context<Self>) {
        let respuesta = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: None });
        cx.spawn(async move |editor, cx| {
            let Some(ruta) = respuesta.await.ok().and_then(Result::ok).flatten().and_then(|r| r.into_iter().next()) else { return };
            let extension = ruta.extension().and_then(|e| e.to_str()).map(str::to_lowercase).unwrap_or_default();
            if !["png", "jpg", "jpeg", "webp"].contains(&extension.as_str()) {
                return;
            }
            let _ = editor.update(cx, |e, cx| {
                (e.nueva, e.quitar) = (Some(ruta), false);
                cx.notify();
            });
        })
        .detach();
    }

    /// La foto guardada que se ve (si no se quitó).
    fn foto_guardada(&self, cx: &App) -> Option<String> {
        let entrada = self.datos.read(cx).espacio.entrada_del_dia(self.dia)?;
        (entrada.tiene_imagen() && !self.quitar).then(|| entrada.imagen.clone())
    }

    fn guardar(&mut self, cx: &mut Context<Self>) {
        if self.guardando {
            return;
        }
        (self.guardando, self.error) = (true, None);
        let texto = self.texto.read(cx).texto().to_owned();
        let (dia, animo, quitar) = (self.dia, self.animo, self.quitar && self.nueva.is_none());
        let mut id = String::new();
        let mut sobran = Vec::new();
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| {
                id = e.guardar_entrada_diario(dia, &texto, animo);
                if quitar {
                    sobran = e.quitar_foto_diario(&id);
                }
            })
        });
        sobran.iter().for_each(|r| imagenes::borrar(SECCION, r));
        let Some(ruta) = self.nueva.clone() else {
            cx.emit(Cerrar);
            return;
        };
        self.guardar_foto(id, ruta, cx);
    }

    /// Ánimo, texto, foto y el error si lo hay.
    fn contenido(&self, tema: &Tema, window: &mut Window, cx: &mut Context<Self>) -> gpui_kit::Stateful<gpui_kit::Div> {
        div()
            .id("editor-diario")
            .w(px(520.0))
            .max_h(px(f32::from(window.viewport_size().height) - 260.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(self.animos(tema, cx))
            .child(div().h(px(14.0)))
            .child(marco::con_etiqueta(tema, &self.texto, None, window, cx))
            .child(div().h(px(12.0)))
            .child(self.zona_foto(tema, cx))
            .children(self.error.clone().map(|e| div().pt(px(6.0)).child(Texto::cuerpo(e, tema.peligro))))
    }

    /// Copia la foto elegida a la carpeta del diario y la enlaza con la
    /// entrada `id`; al acabar cierra el editor o enseña el error.
    fn guardar_foto(&mut self, id: String, ruta: std::path::PathBuf, cx: &mut Context<Self>) {
        cx.spawn(async move |editor, cx| {
            let clave = id.clone();
            let resultado = cx
                .background_executor()
                .spawn(async move {
                    std::fs::read(&ruta).map_err(|e| e.to_string()).and_then(|b| imagenes::importar(SECCION, &clave, &b).map_err(|e| e.to_string()))
                })
                .await;
            let _ = editor.update(cx, |e, cx| match resultado {
                Ok(g) => {
                    let mut viejas = Vec::new();
                    e.datos.update(cx, |d, cx| d.cambiar(cx, |es| viejas = es.poner_foto_diario(&id, &g.imagen, &g.miniatura, &g.sha)));
                    viejas.iter().for_each(|r| imagenes::borrar(SECCION, r));
                    cx.emit(Cerrar);
                }
                Err(error) => {
                    (e.guardando, e.error) = (false, Some(format!("No se pudo guardar la foto: {error}")));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn eliminar(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.datos.read(cx).espacio.entrada_del_dia(self.dia).map(|e| e.id.clone()) else { return };
        let mut rutas = Vec::new();
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| rutas = e.borrar_entrada_diario(&id)));
        rutas.iter().for_each(|r| imagenes::borrar(SECCION, r));
        cx.emit(Cerrar);
    }

    /// Los cinco botones de ánimo (`IconButton.filledTonal`); pulsar el
    /// elegido lo quita.
    fn animos(&self, tema: &Tema, cx: &mut Context<Self>) -> Div {
        div().flex().children((1..=5).map(|n| {
            let fondo = if self.animo == n { con_alfa(color_animo(n), 0.28) } else { tema.m3_contenedor_maximo };
            let boton = div()
                .id(SharedString::from(format!("diario-animo-{n}")))
                .size(px(40.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(fondo)
                .cursor_pointer()
                .tooltip(globo::de(ETIQUETAS_ANIMO[n - 1]))
                .on_click(cx.listener(move |e, _, _, cx| {
                    e.animo = if e.animo == n { 0 } else { n };
                    cx.notify();
                }))
                .child(Icono::new(ICONOS_ANIMO[n - 1], color_animo(n)));
            div().pr(px(6.0)).child(boton)
        }))
    }

    /// La foto (nueva o guardada) y los botones de añadir, cambiar y quitar.
    fn zona_foto(&self, tema: &Tema, cx: &mut Context<Self>) -> Div {
        let guardada = self.foto_guardada(cx);
        let vista: Option<AnyElement> = match (&self.nueva, &guardada) {
            (Some(ruta), _) => {
                // Sin ancho fijo la imagen toma el suyo a 160 de alto (como mucho 520).
                let ancho = imagenes::medidas(ruta).map_or(520.0, |(w, h)| (160.0 * w as f32 / h.max(1) as f32).min(520.0));
                Some(
                    div()
                        .w(px(ancho))
                        .h(px(160.0))
                        .rounded(px(16.0))
                        .overflow_hidden()
                        .child(nitida(ruta.clone()).object_fit(ObjectFit::Cover))
                        .into_any_element(),
                )
            }
            (None, Some(relativa)) => archivo_de(SECCION, relativa)
                .map(|r| div().w_full().h(px(160.0)).rounded(px(16.0)).overflow_hidden().child(nitida(r).object_fit(ObjectFit::Cover)).into_any_element()),
            _ => None,
        };
        let hay = self.nueva.is_some() || guardada.is_some();
        let anadir = boton::texto_con_icono("diario-foto", i::ADD_PHOTO_ALTERNATE_ROUNDED, if hay { "Cambiar foto" } else { "Añadir foto" }, tema)
            .on_click(cx.listener(|e, _, _, cx| e.elegir_foto(cx)));
        let quitar = hay.then(|| {
            boton::texto_con_icono("diario-quitar-foto", i::HIDE_IMAGE_OUTLINED, "Quitar foto", tema).on_click(cx.listener(|e, _, _, cx| {
                (e.nueva, e.quitar) = (None, true);
                cx.notify();
            }))
        });
        div().flex().flex_col().children(vista).child(div().flex().child(anadir).children(quitar))
    }

    fn confirmacion(&self, tema: &Tema, cx: &mut Context<Self>) -> Option<Dialogo> {
        if !self.confirmar {
            return None;
        }
        let (yo, yo2) = (cx.weak_entity(), cx.weak_entity());
        let no: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| {
                e.confirmar = false;
                cx.notify();
            });
        });
        let si: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo2.update(cx, |e, cx| e.eliminar(cx));
        });
        let fecha = formato::fecha_completa(self.dia);
        let cancelar = {
            let no = no.clone();
            boton::texto("diario-cancelar-borrar", "Cancelar", tema).on_click(move |_, w, cx| no(w, cx))
        };
        let eliminar =
            boton::relleno_de_color("diario-confirmar-borrar", "Eliminar", tema.acento, boton::tinta_relleno(tema)).on_click(move |_, w, cx| si(w, cx));
        let texto = dialogo::texto(format!("Se borrará la entrada del {fecha}."), tema);
        Some(Dialogo::new("Eliminar entrada", texto, move |w, cx| no(w, cx)).accion(cancelar).accion(eliminar).prioridad(PRIORIDAD + 10))
    }
}

impl Render for EditorDiario {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let existe = self.datos.read(cx).espacio.entrada_del_dia(self.dia).is_some();
        let contenido = self.contenido(&tema, window, cx);
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| {
                if !e.guardando {
                    cx.emit(Cerrar);
                }
            });
        });
        let apagado = if self.guardando { 0.38 } else { 1.0 };
        let eliminar = existe.then(|| {
            boton::texto_de_color("diario-eliminar", "Eliminar", tema.peligro).opacity(apagado).on_click(cx.listener(|e, _, _, cx| {
                if !e.guardando {
                    e.confirmar = true;
                    cx.notify();
                }
            }))
        });
        let no = cerrar.clone();
        let cancelar = boton::texto("diario-cancelar", "Cancelar", &tema).opacity(apagado).on_click(move |_, w, cx| no(w, cx));
        let guardar = boton::relleno_de_color("diario-guardar", "Guardar", tema.acento, boton::tinta_relleno(&tema))
            .opacity(apagado)
            .on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
        let calendario = boton::de_icono("diario-elegir-dia", i::CALENDAR_MONTH_ROUNDED, tema.m3_icono)
            .tooltip(globo::de("Cambiar de día"))
            .on_click(cx.listener(|e, _, window, cx| e.abrir_fecha(window, cx)));
        let mut dialogo = Dialogo::new(formato::fecha_larga(self.dia), contenido, move |w, cx| cerrar(w, cx)).sin_ancho_maximo().junto_al_titulo(calendario);
        if let Some(b) = eliminar {
            dialogo = dialogo.accion(b);
        }
        let dialogo = dialogo.accion(cancelar).accion(guardar).prioridad(PRIORIDAD);
        div().child(dialogo).children(self.confirmacion(&tema, cx)).children(self.selector.clone())
    }
}
