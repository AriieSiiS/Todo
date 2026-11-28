//! Formato dentro del texto (tramos) y lo que necesita el editor de bloques
//! de las notas para mover el cursor entre campos.

use std::ops::Range;

use gpui_kit::{Context, Window};

use super::marcas::{self, Formato, Tramo};
use super::{Campo, Estilo};

impl Campo {
    pub fn tramos(&self) -> &[Tramo] {
        &self.tramos
    }

    /// Cambia texto y formato sin guardar para deshacer.
    pub fn poner_contenido(&mut self, texto: impl Into<String>, tramos: Vec<Tramo>, cx: &mut Context<Self>) {
        self.poner_texto(texto, cx);
        self.tramos = tramos;
    }

    pub fn poner_estilo(&mut self, estilo: Estilo, cx: &mut Context<Self>) {
        self.estilo = estilo;
        cx.notify();
    }

    /// Estilo y pista sin avisar (para ajustarlos mientras se dibuja).
    pub fn fijar_aspecto(&mut self, estilo: Estilo, pista: &str) {
        self.estilo = estilo;
        if self.pista.as_ref() != pista {
            self.pista = pista.to_owned().into();
        }
    }

    pub fn estilo(&self) -> Estilo {
        self.estilo
    }

    /// Escribe `texto` en la selección, como si se tecleara.
    pub fn insertar_texto(&mut self, texto: &str, w: &mut Window, cx: &mut Context<Self>) {
        self.escribir(None, texto, w, cx);
    }

    pub fn borrar_rango(&mut self, rango: Range<usize>, w: &mut Window, cx: &mut Context<Self>) {
        if !rango.is_empty() && rango.end <= self.texto.len() {
            self.escribir(Some(rango), "", w, cx);
        }
    }

    /// Esquina de abajo a la izquierda del cursor, desde la esquina del campo.
    pub fn punto_del_cursor(&self) -> (f32, f32) {
        let Some(forma) = &self.forma else {
            return (0.0, 0.0);
        };
        let cursor = self.cursor();
        let fila = forma.linea_de(cursor) as f32;
        (forma.x_de(cursor), forma.alto_linea * (fila + 1.0) - self.ajuste_y * 2.0)
    }

    pub fn seleccion(&self) -> Range<usize> {
        self.seleccion.clone()
    }

    pub fn posicion(&self) -> usize {
        self.cursor()
    }

    /// Enfoca el campo con el cursor en `i`.
    pub fn colocar(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        let i = i.min(self.texto.len());
        w.focus(&self.foco, cx);
        self.mover(i, w, cx);
    }

    /// Ctrl+B y compañía: con texto elegido lo cambia; sin él, lo deja
    /// preparado para lo próximo que se escriba.
    pub fn alternar_formato(&mut self, bit: u8, cx: &mut Context<Self>) {
        if self.seleccion.is_empty() {
            let mut f = self.pendiente.take().unwrap_or_else(|| marcas::formato_en(&self.tramos, self.cursor()));
            f.bits ^= bit;
            self.pendiente = Some(f);
        } else {
            self.guardar_para_deshacer();
            self.tramos = marcas::alternar(&self.tramos, self.texto.len(), self.seleccion.clone(), bit);
            cx.emit(super::EventoCampo::Cambio);
        }
        cx.notify();
    }

    /// El formato está puesto en lo elegido (o en lo que se va a escribir).
    pub fn formato_activo(&self, bit: u8) -> bool {
        if self.seleccion.is_empty() {
            return self.pendiente.as_ref().map_or_else(|| marcas::formato_en(&self.tramos, self.cursor()).tiene(bit), |f| f.tiene(bit));
        }
        marcas::todo_con(&self.tramos, &self.seleccion, bit)
    }

    /// Formato de lo que se escribe en `inicio`: el elegido o el de la letra
    /// anterior (un enlace solo sigue si se escribe dentro de él).
    pub(super) fn formato_nuevo(&mut self, inicio: usize) -> Formato {
        if let Some(f) = self.pendiente.take() {
            return f;
        }
        let mut f = marcas::formato_en(&self.tramos, inicio);
        let dentro = self.tramos.iter().any(|t| t.rango.start < inicio && inicio < t.rango.end && t.formato.enlace.is_some());
        if !dentro {
            f.enlace = None;
        }
        f
    }

    pub(super) fn ajustar_tramos(&mut self, rango: Range<usize>, nuevo: usize, formato: &Formato) {
        if self.tramos.is_empty() && formato.liso() {
            return;
        }
        let largo = self.texto.len() + rango.len() - nuevo;
        self.tramos = marcas::reemplazar(&self.tramos, largo, rango, nuevo, formato);
    }

    pub(super) fn guardar_para_deshacer(&mut self) {
        self.deshacer.push(super::Instantanea { texto: self.texto.clone(), seleccion: self.seleccion.clone(), tramos: self.tramos.clone() });
        self.rehacer.clear();
    }

    pub(super) fn instantanea(&self) -> super::Instantanea {
        super::Instantanea { texto: self.texto.clone(), seleccion: self.seleccion.clone(), tramos: self.tramos.clone() }
    }

    /// El cursor está en la primera (o la última) línea dibujada.
    pub(super) fn en_linea_extrema(&self, ultima: bool) -> bool {
        let Some(forma) = &self.forma else {
            return true;
        };
        let fila = forma.linea_de(self.cursor());
        if ultima {
            fila + 1 >= forma.lineas.len()
        } else {
            fila == 0
        }
    }
}
