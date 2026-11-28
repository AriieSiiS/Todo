//! Conexión con el sistema: escribir, acentos y composición (IME).

use std::ops::Range;

use gpui_kit::{point, px, Bounds, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window};

use super::edicion as e;
use super::Campo;

impl Campo {
    /// Rectángulo de un rango (en la línea del inicio), para el IME.
    fn rectangulo(&self, rango: &Range<usize>, limites: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
        let forma = self.forma.as_ref()?;
        let fila = forma.linea_de(rango.start);
        let linea = forma.lineas.get(fila)?;
        let arriba = f32::from(limites.top()) + forma.alto_linea * fila as f32 - self.desplazamiento.1 - self.ajuste_y;
        let izquierda = f32::from(limites.left()) - self.desplazamiento.0;
        let fin = if rango.end <= linea.fin { linea.x_de(rango.end) } else { linea.ancho };
        Some(Bounds::from_corners(point(px(izquierda + linea.x_de(rango.start)), px(arriba)), point(px(izquierda + fin), px(arriba + forma.alto_linea))))
    }
}

impl EntityInputHandler for Campo {
    fn text_for_range(&mut self, rango: Range<usize>, real: &mut Option<Range<usize>>, _: &mut Window, _: &mut Context<Self>) -> Option<String> {
        let rango = e::rango_desde_utf16(&self.texto, &rango);
        real.replace(e::rango_a_utf16(&self.texto, &rango));
        Some(self.texto[rango].to_owned())
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        Some(UTF16Selection { range: e::rango_a_utf16(&self.texto, &self.seleccion), reversed: self.invertida })
    }

    fn set_selected_text_range(&mut self, rango: Range<usize>, w: &mut Window, cx: &mut Context<Self>) {
        self.seleccion = e::rango_desde_utf16(&self.texto, &rango);
        self.invertida = false;
        w.notify_text_selection_changed(&self.foco);
        cx.notify();
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.texto.encode_utf16().count())
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marcado.as_ref().map(|r| e::rango_a_utf16(&self.texto, r))
    }

    fn unmark_text(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.marcado = None;
        w.notify_text_input_changed(&self.foco);
        cx.notify();
    }

    fn replace_text_in_range(&mut self, rango: Option<Range<usize>>, nuevo: &str, w: &mut Window, cx: &mut Context<Self>) {
        let rango = rango.map(|r| e::rango_desde_utf16(&self.texto, &r));
        let nuevo = if self.una_linea() { nuevo.replace('\n', " ") } else { nuevo.to_owned() };
        self.escribir(rango, &nuevo, w, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        rango: Option<Range<usize>>,
        nuevo: &str,
        elegido: Option<Range<usize>>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let rango = rango.map(|r| e::rango_desde_utf16(&self.texto, &r)).or_else(|| self.marcado.clone()).unwrap_or_else(|| self.seleccion.clone());
        let formato = super::marcas::formato_en(&self.tramos, rango.start);
        self.texto.replace_range(rango.clone(), nuevo);
        self.ajustar_tramos(rango.clone(), nuevo.len(), &formato);
        self.marcado = (!nuevo.is_empty()).then(|| rango.start..rango.start + nuevo.len());
        let inicio16 = e::a_utf16(&self.texto, rango.start);
        let largo16 = nuevo.encode_utf16().count();
        self.seleccion = elegido
            .map(|r| {
                let r = inicio16 + r.start.min(largo16)..inicio16 + r.end.min(largo16);
                e::rango_desde_utf16(&self.texto, &r)
            })
            .unwrap_or_else(|| rango.start + nuevo.len()..rango.start + nuevo.len());
        self.invertida = false;
        w.notify_text_input_changed(&self.foco);
        cx.notify();
    }

    fn bounds_for_range(&mut self, rango: Range<usize>, limites: Bounds<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        let rango = e::rango_desde_utf16(&self.texto, &rango);
        self.rectangulo(&rango, limites)
    }

    fn selection_bounds_for_range(&mut self, rango: Range<usize>, limites: Bounds<Pixels>, w: &mut Window, cx: &mut Context<Self>) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(rango, limites, w, cx).into_iter().collect()
    }

    fn character_index_for_point(&mut self, punto: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        let (forma, limites) = (self.forma.as_ref()?, self.limites?);
        let x = f32::from(punto.x - limites.left()) + self.desplazamiento.0;
        let y = f32::from(punto.y - limites.top()) + self.desplazamiento.1 + self.ajuste_y;
        Some(e::a_utf16(&self.texto, forma.indice_en(x, y)))
    }
}
