//! Portada de la tarjeta de una saga (`_elegirPortadaColeccion`): la de una
//! de sus obras, una imagen pegada (también con Ctrl+V) o un archivo.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, KeyDownEvent, SharedString, Stateful, Window};
use todo_aplicacion::biblioteca::colecciones::{clave_obra, Catalogo, Coleccion, PortadaElegida};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, globo, iconos as i, Tema};

use super::super::{comun, PantallaBiblioteca};
use super::catalogo;
use super::tarjeta_obra::VERDE_CLARO;
use crate::componentes::imagen_nueva;

const PRIORIDAD: usize = 9;
const ANCHO: f32 = 720.0;
const SEPARACION: f32 = 10.0;

fn medidas_rejilla(ancho: f32, alto: f32, cantidad: usize) -> (usize, f32, f32) {
    let columnas = ((ancho + SEPARACION) / (120.0 + SEPARACION)).ceil().max(1.0) as usize;
    let celda = ((ancho - SEPARACION * (columnas - 1) as f32) / columnas as f32).floor();
    let filas = cantidad.div_ceil(columnas);
    let alto_rejilla = filas as f32 * celda * 1.5 + filas.saturating_sub(1) as f32 * SEPARACION;
    (columnas, celda, alto_rejilla.min(alto))
}

pub fn dialogo(p: &PantallaBiblioteca, window: &mut Window, cx: &Context<PantallaBiblioteca>) -> Option<AnyElement> {
    let (id, error) = p.colecciones.portada.as_ref()?;
    let c = catalogo().por_id(id)?;
    let tema = Tema::actual(cx);
    let elegida = p.datos.read(cx).espacio.portada_elegida(c);
    let ventana = window.viewport_size();
    let ancho = (f32::from(ventana.width) - 96.0).clamp(232.0, ANCHO);
    let alto = (f32::from(ventana.height) - 280.0).clamp(72.0, 400.0);
    let mut contenido = div()
        .track_focus(&p.foco_ficha)
        .on_key_down(cx.listener(|p, ev: &KeyDownEvent, _, cx| {
            if ev.keystroke.key == "v" && ev.keystroke.modifiers.control {
                p.pegar_portada(cx);
            }
        }))
        .w(px(ancho))
        .flex()
        .flex_col()
        .children(rejilla(p, c, (ancho, alto), &tema, cx));
    if let Some(error) = error {
        contenido = contenido.child(div().pt(px(12.0)).child(Texto::cuerpo(error.clone(), tema.peligro)));
    }
    let yo = cx.weak_entity();
    let cerrar = move |_: &mut Window, cx: &mut gpui_kit::App| {
        let _ = yo.update(cx, |p, cx| p.con_colecciones(cx, |c| c.portada = None));
    };
    let pegar = boton::texto_con_icono("coleccion-portada-pegar", i::CONTENT_PASTE_ROUNDED, "Pegar imagen", &tema)
        .on_click(cx.listener(|p, _, _, cx| p.pegar_portada(cx)));
    let archivo = boton::texto_con_icono("coleccion-portada-archivo", i::IMAGE_OUTLINED, "Elegir una imagen…", &tema)
        .on_click(cx.listener(|p, _, _, cx| p.portada_de_archivo(cx)));
    let mut acciones = div().w_full().pt(px(16.0)).flex().flex_wrap().justify_end().gap(px(8.0)).child(pegar).child(archivo);
    if elegida.is_some() {
        let primeras = boton::texto("coleccion-portada-quitar", "Usar las primeras obras", &tema)
            .on_click(cx.listener(|p, _, _, cx| p.usar_portada(PortadaElegida::Primeras, cx)));
        acciones = acciones.child(primeras);
    }
    let cancelar =
        boton::texto("coleccion-portada-cancelar", "Cancelar", &tema).on_click(cx.listener(|p, _, _, cx| p.con_colecciones(cx, |c| c.portada = None)));
    let contenido = contenido.child(acciones.child(cancelar));
    Some(Dialogo::new(format!("Portada de «{}»", c.nombre), contenido, cerrar).sin_ancho_maximo().prioridad(PRIORIDAD).into_any_element())
}

/// Las portadas de sus obras, con la elegida marcada en verde (rejilla de
/// `maxCrossAxisExtent` 120, proporción 2:3 y huecos de 10).
fn rejilla(p: &PantallaBiblioteca, c: &'static Coleccion, espacio: (f32, f32), tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Option<Stateful<Div>> {
    let (cat, e) = (catalogo(), &p.datos.read(cx).espacio);
    let elegida = e.portada_elegida(c);
    let actual = cat.portada_coleccion(e, c);
    let enlazadas = Catalogo::portadas_enlazadas(e);
    let candidatas: Vec<_> = cat
        .obras_en_su_orden(e, c)
        .into_iter()
        .map(|i| cat.editada(e, c, i, &enlazadas))
        .filter(|o| o.portada.as_deref().is_some_and(|r| !r.is_empty()))
        .collect();
    if candidatas.is_empty() {
        return None;
    }
    let (columnas, ancho, alto) = medidas_rejilla(espacio.0, espacio.1, candidatas.len());
    let celda = |obra: &ElementoBiblioteca| {
        let clave = clave_obra(c, obra);
        let marcada = match &elegida {
            Some(Some(k)) => *k == clave,
            _ => obra.portada.is_some() && obra.portada == actual,
        };
        let (color, grosor) = if marcada { (argb(VERDE_CLARO), 3.0) } else { (tema.borde_panel, 1.0) };
        div()
            .id(SharedString::from(format!("coleccion-portada-{}", obra.id)))
            .w(px(ancho))
            .h(px(ancho * 1.5))
            .flex_none()
            .rounded(px(8.0))
            .border(px(grosor))
            .border_color(color)
            .overflow_hidden()
            .cursor_pointer()
            .tooltip(globo::de(obra.titulo.clone()))
            .child(comun::portada_de(obra.portada.as_deref(), obra.tipo, 44.0, 8.0 - grosor))
            .on_click(cx.listener(move |p, _, _, cx| p.usar_portada(PortadaElegida::Obra(clave.clone()), cx)))
    };
    let filas = candidatas.chunks(columnas).map(|fila| div().flex().gap(px(SEPARACION)).children(fila.iter().map(celda)));
    Some(div().id("coleccion-portadas").w_full().h(px(alto)).overflow_y_scroll().child(div().flex().flex_col().gap(px(SEPARACION)).children(filas)))
}

impl PantallaBiblioteca {
    pub(super) fn elegir_portada_coleccion(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.con_colecciones(cx, |c| c.portada = Some((id.to_owned(), None)));
        window.focus(&self.foco_ficha, cx);
    }

    fn usar_portada(&mut self, elegida: PortadaElegida, cx: &mut Context<Self>) {
        let Some((id, _)) = self.colecciones.portada.take() else { return };
        if let Some(c) = catalogo().por_id(&id) {
            self.cambiar(cx, |e| e.poner_portada_coleccion(c, elegida));
        }
        cx.notify();
    }

    fn error_portada(&mut self, texto: &str, cx: &mut Context<Self>) {
        self.con_colecciones(cx, |c| {
            if let Some((_, error)) = &mut c.portada {
                *error = Some(texto.to_owned());
            }
        });
    }

    /// `_copyLibraryCoverBytes`: la guarda en las portadas y la pone.
    fn importar_portada(&mut self, bytes: &[u8], cx: &mut Context<Self>) {
        match todo_almacen::imagenes::guardar_portada(bytes) {
            Ok(ruta) => self.usar_portada(PortadaElegida::Imagen(ruta.to_string_lossy().into_owned()), cx),
            Err(_) => self.error_portada("No se pudo guardar la imagen.", cx),
        }
    }

    fn pegar_portada(&mut self, cx: &mut Context<Self>) {
        match imagen_nueva::del_portapapeles(cx) {
            Ok(nueva) => self.importar_portada(&nueva.bytes, cx),
            Err(texto) => self.error_portada(texto, cx),
        }
    }

    fn portada_de_archivo(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |yo, cx| {
            let Some(elegida) = imagen_nueva::elegir(cx).await else { return };
            let _ = yo.update(cx, |p, cx| match elegida {
                Ok(nueva) => p.importar_portada(&nueva.bytes, cx),
                Err(_) => p.error_portada("La imagen seleccionada no es compatible.", cx),
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_portadas_caben_en_el_selector_y_usan_el_alto_disponible() {
        let (columnas, ancho, alto) = medidas_rejilla(512.0, 330.0, 96);
        assert!(columnas > 0);
        assert!(columnas as f32 * ancho + (columnas - 1) as f32 * 10.0 <= 512.01);
        assert!(alto <= 330.0);
        let (_, celda, alto) = medidas_rejilla(512.0, 400.0, 2);
        assert_eq!(alto, celda * 1.5);
    }
}
