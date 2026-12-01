//! «Añadir caja» y «Editar caja» (`_MiniKitEditorDialog`).

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, App, Context, Div, Entity, EventEmitter, PathPromptOptions, Stateful, Window};
use todo_almacen::imagenes;
use todo_aplicacion::miniaturas::DatosCaja;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::{Accion, Dialogo};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::comun::SECCION;
use super::dialogos::tinta_relleno;
use crate::datos::Datos;
use crate::editores::Cerrar;

/// La caja se guardó; lleva su id (al crearla, la lista la abre).
pub struct Guardada(pub String);

pub struct EditorCaja {
    datos: Entity<Datos>,
    /// `None` al añadir.
    caja: Option<String>,
    nombre: Entity<Campo>,
    juego: Entity<Campo>,
    faccion: Entity<Campo>,
    figuras: Entity<Campo>,
    enlace: Entity<Campo>,
    notas: Entity<Campo>,
    imagen: Option<PathBuf>,
    tiene_imagen: bool,
    guardando: bool,
    error: Option<String>,
}

impl EventEmitter<Cerrar> for EditorCaja {}
impl EventEmitter<Guardada> for EditorCaja {}

impl EditorCaja {
    pub fn new(datos: Entity<Datos>, caja: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let actual = caja.as_deref().and_then(|id| datos.read(cx).espacio.caja(id).cloned());
        let tema = Tema::actual(cx);
        let mut campo = |texto: &str, etiqueta: &'static str, lineas: Option<(usize, usize)>, cx: &mut Context<Self>| {
            let campo = cx.new(|cx| {
                let c = Campo::new(texto, Estilo::campo(&tema), window, cx).etiqueta(etiqueta);
                match lineas {
                    Some((min, max)) => c.lineas(min, Some(max)),
                    None => c,
                }
            });
            cx.subscribe(&campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
            campo
        };
        let a = actual.as_ref();
        let nombre = campo(a.map_or("", |c| &c.nombre), "Nombre", None, cx);
        let juego = campo(a.map_or("Warhammer 40.000", |c| &c.juego), "Juego", None, cx);
        let faccion = campo(a.map_or("", |c| &c.faccion), "Facción", None, cx);
        let figuras = campo("1", "Figuras", None, cx);
        let enlace = campo(a.map_or("", |c| &c.enlace), "Enlace a la tienda", None, cx);
        let notas = campo(a.map_or("", |c| &c.nota), "Notas", Some((2, 6)), cx);
        // Solo dígitos (`FilteringTextInputFormatter.digitsOnly`).
        cx.subscribe(&figuras, |_, campo, _: &EventoCampo, cx| {
            let texto = campo.read(cx).texto().to_owned();
            let digitos: String = texto.chars().filter(char::is_ascii_digit).collect();
            if digitos != texto {
                campo.update(cx, |c, cx| c.poner_texto(digitos, cx));
            }
        })
        .detach();
        nombre.update(cx, |c, cx| c.enfocar(window, cx));
        let tiene_imagen = a.is_some_and(|c| !c.imagen.is_empty() || !c.miniatura.is_empty());
        Self { datos, caja, nombre, juego, faccion, figuras, enlace, notas, imagen: None, tiene_imagen, guardando: false, error: None }
    }

    fn texto(campo: &Entity<Campo>, cx: &App) -> String {
        campo.read(cx).texto().to_owned()
    }

    fn elegir_imagen(&mut self, cx: &mut Context<Self>) {
        let opciones = PathPromptOptions { files: true, directories: false, multiple: false, prompt: None };
        let respuesta = cx.prompt_for_paths(opciones);
        cx.spawn(async move |editor, cx| {
            let Some(ruta) = respuesta.await.ok().and_then(Result::ok).flatten().and_then(|r| r.into_iter().next()) else { return };
            let extension = ruta.extension().and_then(|e| e.to_str()).map(str::to_lowercase).unwrap_or_default();
            if !["png", "jpg", "jpeg", "webp"].contains(&extension.as_str()) {
                return;
            }
            let _ = editor.update(cx, |e, cx| {
                e.imagen = Some(ruta);
                cx.notify();
            });
        })
        .detach();
    }

    fn guardar(&mut self, cx: &mut Context<Self>) {
        if self.guardando {
            return;
        }
        let datos = DatosCaja {
            nombre: Self::texto(&self.nombre, cx),
            juego: Self::texto(&self.juego, cx),
            faccion: Self::texto(&self.faccion, cx),
            nota: Self::texto(&self.notas, cx),
            enlace: Self::texto(&self.enlace, cx),
        };
        if datos.nombre.trim().is_empty() {
            self.error = Some("Pon un nombre a la caja.".into());
            cx.notify();
            return;
        }
        self.guardando = true;
        self.error = None;
        let figuras = Self::texto(&self.figuras, cx).trim().parse().unwrap_or(1);
        let mut id = self.caja.clone().unwrap_or_default();
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match &self.caja {
                Some(caja) => e.editar_caja(caja, &datos),
                None => id = e.crear_caja(&datos, figuras),
            })
        });
        let Some(ruta) = self.imagen.clone() else {
            cx.emit(Guardada(id));
            return;
        };
        self.guardar_imagen(id, ruta, cx);
    }

    /// Copia la imagen elegida a la carpeta de la sección y la pone en la caja.
    fn guardar_imagen(&mut self, id: String, ruta: PathBuf, cx: &mut Context<Self>) {
        cx.spawn(async move |editor, cx| {
            let clave = id.clone();
            let resultado = cx
                .background_executor()
                .spawn(async move {
                    std::fs::read(&ruta).map_err(|e| e.to_string()).and_then(|b| imagenes::importar(SECCION, &clave, &b).map_err(|e| e.to_string()))
                })
                .await;
            let _ = editor.update(cx, |e, cx| match resultado {
                Ok(guardada) => {
                    let mut viejas = Vec::new();
                    e.datos.update(cx, |d, cx| d.cambiar(cx, |es| viejas = es.poner_imagen_caja(&id, &guardada.imagen, &guardada.miniatura)));
                    viejas.iter().for_each(|r| imagenes::borrar(SECCION, r));
                    cx.emit(Guardada(id.clone()));
                }
                Err(error) => {
                    // La caja ya existe: si era nueva, a partir de ahora se edita.
                    e.caja = Some(id.clone());
                    e.guardando = false;
                    e.error = Some(format!("Se guardó la caja, pero no la imagen: {error}"));
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

impl EditorCaja {
    /// Nombre, juego y facción (y figuras si es nueva), enlace, notas e imagen.
    fn contenido(&self, nueva: bool, tema: &Tema, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let campo = |c: &Entity<Campo>, window: &mut Window, cx: &mut Context<Self>| marco::con_etiqueta(tema, c, None, window, cx);
        let mut fila = div()
            .flex()
            .child(div().flex_1().min_w_0().child(campo(&self.juego, window, cx)))
            .child(div().w(px(12.0)))
            .child(div().flex_1().min_w_0().child(campo(&self.faccion, window, cx)));
        if nueva {
            fila = fila.child(div().w(px(12.0))).child(div().w(px(120.0)).child(campo(&self.figuras, window, cx)));
        }
        let texto_imagen = if self.tiene_imagen || self.imagen.is_some() { "Cambiar imagen de la caja" } else { "Añadir imagen de la caja" };
        let archivo = self.imagen.as_ref().and_then(|r| r.file_name()).map(|n| n.to_string_lossy().into_owned());
        let imagen = div()
            .flex()
            .items_center()
            .child(
                boton::texto_con_icono("imagen-caja", i::ADD_PHOTO_ALTERNATE_ROUNDED, texto_imagen, tema)
                    .on_click(cx.listener(|e, _, _, cx| e.elegir_imagen(cx))),
            )
            .children(archivo.map(|n| div().flex_1().min_w_0().child(Texto::new(n, tema.texto_suave).una_linea())));
        div()
            .id("editor-caja")
            .w(px(560.0))
            .max_h(px(f32::from(window.viewport_size().height) - 260.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(campo(&self.nombre, window, cx))
            .child(div().h(px(12.0)))
            .child(fila)
            .child(div().h(px(12.0)))
            .child(campo(&self.enlace, window, cx))
            .child(div().h(px(12.0)))
            .child(campo(&self.notas, window, cx))
            .child(div().h(px(10.0)))
            .child(imagen)
            .children(self.error.clone().map(|e| div().pt(px(6.0)).child(Texto::new(e, tema.peligro))))
    }
}

impl Render for EditorCaja {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let nueva = self.caja.is_none();
        let contenido = self.contenido(nueva, &tema, window, cx);
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| {
                if !e.guardando {
                    cx.emit(Cerrar);
                }
            });
        });
        let no = cerrar.clone();
        let apagado = if self.guardando { 0.38 } else { 1.0 };
        let cancelar = boton::texto("cancelar-caja", "Cancelar", &tema).opacity(apagado).on_click(move |_, w, cx| no(w, cx));
        let guardar = boton::relleno_de_color("guardar-caja", "Guardar", tema.acento, tinta_relleno(&tema))
            .opacity(apagado)
            .on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
        let titulo = if nueva { "Añadir caja" } else { "Editar caja" };
        Dialogo::new(titulo, contenido, move |w, cx| cerrar(w, cx)).sin_ancho_maximo().accion(cancelar).accion(guardar).prioridad(20)
    }
}
