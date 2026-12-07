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

mod guardar_foto;

mod vista;

pub use guardar_foto::GuardarFoto;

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
