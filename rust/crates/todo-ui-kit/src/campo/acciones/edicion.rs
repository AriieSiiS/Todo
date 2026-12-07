//! Mover el cursor, seleccionar, escribir, deshacer y el ratón dentro del campo.

use super::*;

impl Campo {
    /// En modo bloque, sin selección y con el cursor en `i`.
    pub(super) fn en_borde(&self, i: usize) -> bool {
        self.bloque && self.seleccion.is_empty() && self.marcado.is_none() && self.cursor() == i
    }

    pub(super) fn formato_de_bloque(&mut self, bit: u8, cx: &mut Context<Self>) {
        if self.bloque {
            self.alternar_formato(bit, cx);
        }
    }

    pub(crate) fn mover(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.seleccion = i..i;
        self.invertida = false;
        self.tras_mover(w, cx);
    }

    pub(crate) fn elegir_hasta(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.invertida {
            self.seleccion.start = i;
        } else {
            self.seleccion.end = i;
        }
        if self.seleccion.end < self.seleccion.start {
            self.invertida = !self.invertida;
            self.seleccion = self.seleccion.end..self.seleccion.start;
        }
        self.tras_mover(w, cx);
    }

    pub(super) fn tras_mover(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        w.notify_text_selection_changed(&self.foco);
        self.reiniciar_parpadeo(cx);
        cx.notify();
    }

    /// Borra la selección o, si no hay, desde el cursor hasta `hasta`.
    pub(super) fn borrar_hacia(&mut self, hasta: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.seleccion.is_empty() {
            if hasta == self.cursor() {
                return;
            }
            self.elegir_hasta(hasta, w, cx);
        }
        self.escribir(None, "", w, cx);
    }

    /// Cambia `rango` (o la selección) por `nuevo` y guarda para deshacer.
    pub(crate) fn escribir(&mut self, rango: Option<std::ops::Range<usize>>, nuevo: &str, w: &mut Window, cx: &mut Context<Self>) {
        let rango = rango.or_else(|| self.marcado.clone()).unwrap_or_else(|| self.seleccion.clone());
        self.guardar_para_deshacer();
        let formato = self.formato_nuevo(rango.start);
        self.texto.replace_range(rango.clone(), nuevo);
        self.ajustar_tramos(rango.clone(), nuevo.len(), &formato);
        let fin = rango.start + nuevo.len();
        self.seleccion = fin..fin;
        self.invertida = false;
        self.marcado = None;
        w.notify_text_input_changed(&self.foco);
        self.reiniciar_parpadeo(cx);
        cx.emit(EventoCampo::Cambio);
        if self.bloque && nuevo == "/" {
            cx.emit(EventoCampo::Barra);
        }
        cx.notify();
    }

    pub fn entre_comillas(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let mut estado = self.instantanea();
        e::entre_comillas(&mut estado);
        self.guardar_para_deshacer();
        self.restaurar(estado, w, cx);
        self.tras_mover(w, cx);
    }

    pub(super) fn deshacer(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(antes) = self.deshacer.pop() {
            self.rehacer.push(self.instantanea());
            self.restaurar(antes, w, cx);
        }
    }

    pub(super) fn rehacer(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(despues) = self.rehacer.pop() {
            self.deshacer.push(self.instantanea());
            self.restaurar(despues, w, cx);
        }
    }

    pub(super) fn restaurar(&mut self, estado: Instantanea, w: &mut Window, cx: &mut Context<Self>) {
        self.texto = estado.texto;
        self.tramos = estado.tramos;
        self.seleccion = estado.seleccion;
        self.invertida = false;
        self.marcado = None;
        w.notify_text_input_changed(&self.foco);
        cx.emit(EventoCampo::Cambio);
        cx.notify();
    }

    pub(super) fn copiar(&self, cx: &mut Context<Self>) {
        if !self.seleccion.is_empty() && !self.oculto {
            cx.write_to_clipboard(ClipboardItem::new_string(self.texto[self.seleccion.clone()].to_owned()));
        }
    }

    /// Índice una línea arriba (-1) o abajo (+1) a la misma altura x.
    pub(super) fn vertical(&self, salto: i32) -> usize {
        let Some(forma) = &self.forma else {
            return self.cursor();
        };
        let fila = forma.linea_de(self.cursor()) as i32 + salto;
        if fila < 0 {
            return 0;
        }
        let Some(linea) = forma.lineas.get(fila as usize) else {
            return self.texto.len();
        };
        linea.indice_en(forma.x_de(self.cursor()))
    }

    pub(super) fn inicio_de_linea(&self) -> usize {
        self.forma.as_ref().and_then(|f| f.lineas.get(f.linea_de(self.cursor()))).map_or(0, |l| l.inicio)
    }

    pub(super) fn fin_de_linea(&self) -> usize {
        self.forma.as_ref().and_then(|f| f.lineas.get(f.linea_de(self.cursor()))).map_or(self.texto.len(), |l| l.fin)
    }

    pub(super) fn indice_en_raton(&self, punto: gpui_kit::Point<gpui_kit::Pixels>) -> usize {
        let (Some(forma), Some(limites)) = (&self.forma, &self.limites) else {
            return self.texto.len();
        };
        let x = f32::from(punto.x - limites.left()) + self.desplazamiento.0;
        let y = f32::from(punto.y - limites.top()) + self.desplazamiento.1 + self.ajuste_y;
        forma.indice_en(x, y)
    }

    pub(crate) fn raton_abajo(&mut self, evento: &MouseDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        w.focus(&self.foco, cx);
        let i = self.indice_en_raton(evento.position);
        self.seleccionando = true;
        match evento.click_count {
            2 => {
                let palabra = e::palabra_en(&self.texto, i);
                self.mover(palabra.start, w, cx);
                self.elegir_hasta(palabra.end, w, cx);
            }
            n if n >= 3 => {
                let linea = e::linea_en(&self.texto, i);
                self.mover(linea.start, w, cx);
                self.elegir_hasta(linea.end, w, cx);
            }
            _ if evento.modifiers.shift => self.elegir_hasta(i, w, cx),
            _ => self.mover(i, w, cx),
        }
    }

    pub(crate) fn raton_arriba(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.seleccionando = false;
    }

    pub(crate) fn raton_mueve(&mut self, evento: &MouseMoveEvent, w: &mut Window, cx: &mut Context<Self>) {
        if self.seleccionando && evento.pressed_button.is_some() {
            let i = self.indice_en_raton(evento.position);
            self.elegir_hasta(i, w, cx);
        }
    }
}
