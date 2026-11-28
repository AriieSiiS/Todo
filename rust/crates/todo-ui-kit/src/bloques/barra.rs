//! Menú de la «/»: elegir el tipo de bloque escribiendo (`customSlashCommand`).

use gpui_kit::{anchored, canvas, deferred, div, prelude::*, px, AnyElement, Context, MouseButton, Rgba, Window};

use super::editor::{EditorBloques, EventoEditor};
use super::markdown::{Bloque, Tipo};
use crate::icono::Icono;
use crate::iconos as i;
use crate::sombra;
use crate::tema::argb;
use crate::texto::Texto;

struct Opcion {
    nombre: &'static str,
    icono: char,
    tipo: Tipo,
    /// Palabras con las que se encuentra (sin tildes).
    claves: &'static str,
}

fn opciones() -> [Opcion; 10] {
    let o = |nombre, icono, tipo, claves| Opcion { nombre, icono, tipo, claves };
    [
        o("Texto", i::SHORT_TEXT_ROUNDED, Tipo::Parrafo, "texto text parrafo"),
        o("Título 1", i::TITLE_ROUNDED, Tipo::Titulo(1), "titulo 1 h1 heading"),
        o("Título 2", i::TITLE_ROUNDED, Tipo::Titulo(2), "titulo 2 h2 heading"),
        o("Título 3", i::TITLE_ROUNDED, Tipo::Titulo(3), "titulo 3 h3 heading"),
        o("Lista con viñetas", i::FORMAT_LIST_BULLETED_ROUNDED, Tipo::Vineta, "lista vinetas bulleted list"),
        o("Lista numerada", i::FORMAT_LIST_NUMBERED_ROUNDED, Tipo::Numerada(1), "lista numerada numbered list"),
        o("Lista de tareas", i::CHECK_BOX_OUTLINED, Tipo::Tarea(false), "tareas casilla checkbox todo"),
        o("Cita", i::FORMAT_QUOTE_ROUNDED, Tipo::Cita, "cita quote"),
        o("Divisor", i::HORIZONTAL_RULE, Tipo::Divisor, "divisor linea divider"),
        o("Imagen", i::IMAGE_OUTLINED, Tipo::Imagen(String::new()), "imagen archivo url portapapeles image"),
    ]
}

fn sin_tildes(texto: &str) -> String {
    texto.to_lowercase().replace(['á', 'à'], "a").replace('é', "e").replace('í', "i").replace('ó', "o").replace('ú', "u").replace('ñ', "n")
}

/// Opciones que casan con lo escrito tras la «/».
fn filtradas(consulta: &str) -> Vec<Opcion> {
    let consulta = sin_tildes(consulta);
    opciones().into_iter().filter(|o| consulta.is_empty() || sin_tildes(o.nombre).contains(&consulta) || o.claves.contains(&consulta)).collect()
}

impl EditorBloques {
    fn consulta(&self, cx: &gpui_kit::App) -> Option<String> {
        let barra = self.barra.as_ref()?;
        let campo = self.bloques.get(barra.bloque)?.campo.read(cx);
        let cursor = campo.posicion();
        let texto = campo.texto();
        if cursor <= barra.inicio || texto.get(barra.inicio..=barra.inicio) != Some("/") {
            return None;
        }
        texto.get(barra.inicio + 1..cursor).map(str::to_owned)
    }

    /// Cierra el menú si ya no hay «/» delante del cursor o nada casa.
    pub(super) fn revisar_barra(&mut self, cx: &mut Context<Self>) {
        let sigue = self.consulta(cx).filter(|c| !c.contains(char::is_whitespace) && !filtradas(c).is_empty());
        match (sigue, self.barra.as_mut()) {
            (Some(c), Some(barra)) => barra.elegido = barra.elegido.min(filtradas(&c).len() - 1),
            _ => self.barra = None,
        }
    }

    pub(super) fn mover_barra(&mut self, salto: isize, cx: &mut Context<Self>) {
        let total = self.consulta(cx).map_or(0, |c| filtradas(&c).len());
        if let (Some(barra), true) = (self.barra.as_mut(), total > 0) {
            barra.elegido = (barra.elegido as isize + salto).rem_euclid(total as isize) as usize;
            cx.notify();
        }
    }

    pub(super) fn cerrar_barra(&mut self, cx: &mut Context<Self>) {
        self.barra = None;
        cx.notify();
    }

    /// Quita «/consulta» y aplica la opción: en un bloque vacío cambia su
    /// tipo; si tiene texto, crea uno nuevo debajo.
    pub(super) fn elegir_barra(&mut self, n: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(barra), Some(consulta)) = (self.barra.take(), self.consulta(cx)) else {
            return self.cerrar_barra(cx);
        };
        let Some(opcion) = filtradas(&consulta).into_iter().nth(n.unwrap_or(barra.elegido)) else {
            return self.cerrar_barra(cx);
        };
        let i = barra.bloque;
        let fin = barra.inicio + 1 + consulta.len();
        self.bloques[i].campo.update(cx, |c, cx| c.borrar_rango(barra.inicio..fin, window, cx));
        self.activo = i;
        if matches!(opcion.tipo, Tipo::Imagen(_)) {
            cx.emit(EventoEditor::PedirImagen);
            return cx.notify();
        }
        let vacio = self.bloques[i].campo.read(cx).texto().is_empty();
        if opcion.tipo == Tipo::Divisor {
            self.convertir_en_divisor(i, vacio, window, cx);
        } else if vacio {
            self.poner_tipo_en(i, opcion.tipo, window, cx);
        } else {
            self.insertar_vacio(i + 1, opcion.tipo, window, cx);
        }
    }

    fn convertir_en_divisor(&mut self, i: usize, vacio: bool, window: &mut Window, cx: &mut Context<Self>) {
        let donde = if vacio { i } else { i + 1 };
        if vacio {
            self.bloques.remove(i);
        }
        self.insertar_vacio(donde, Tipo::Divisor, window, cx);
        self.insertar_vacio(donde + 1, Tipo::Parrafo, window, cx);
    }

    fn insertar_vacio(&mut self, i: usize, tipo: Tipo, window: &mut Window, cx: &mut Context<Self>) {
        let texto = !tipo.sin_texto();
        self.insertar_bloque(i, Bloque { tipo, texto: String::new(), tramos: Vec::new() }, window, cx);
        if texto {
            self.colocar(i, Some(0), window, cx);
        }
        cx.emit(EventoEditor::Cambio);
        cx.notify();
    }

    /// Menú debajo del cursor del bloque `i`, si está abierto ahí.
    pub(super) fn menu_barra(&self, i: usize, sangria: f32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let barra = self.barra.as_ref().filter(|b| b.bloque == i)?;
        let consulta = self.consulta(cx)?;
        let (x, y) = self.bloques[i].campo.read(cx).punto_del_cursor();
        let mut panel = div()
            .id("menu-barra")
            .w(px(300.0))
            .max_h(px(380.0))
            .overflow_y_scroll()
            .p(px(6.0))
            .bg(argb(0xFFFF_FFFF))
            .rounded(px(6.0))
            .shadow(sombra::elevacion_8())
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        for (n, opcion) in filtradas(&consulta).into_iter().enumerate() {
            panel = panel.child(fila(n, &opcion, n == barra.elegido, cx));
        }
        let entidad = cx.entity();
        let apuntar = canvas(
            move |_, _, cx| {
                let entidad = entidad.clone();
                crate::dialogo::registrar_escape(60, std::rc::Rc::new(move |_, cx| entidad.update(cx, |e, cx| e.cerrar_barra(cx))), cx);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_0();
        let capa = deferred(anchored().snap_to_window_with_margin(px(8.0)).child(panel)).with_priority(60);
        Some(div().absolute().left(px(sangria + x)).top(px(y + 4.0)).child(apuntar).child(capa).into_any_element())
    }
}

fn fila(n: usize, opcion: &Opcion, elegida: bool, cx: &mut Context<EditorBloques>) -> impl IntoElement {
    let (fondo, tinta): (Rgba, Rgba) = if elegida { (argb(0xFFE0_F8FF), argb(0xFF00_BCF0)) } else { (argb(0x0000_0000), argb(0xFF33_3333)) };
    div()
        .id(("opcion-barra", n))
        .h(px(42.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .rounded(px(6.0))
        .bg(fondo)
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, cx.listener(move |e, _, w, cx| e.elegir_barra(Some(n), w, cx)))
        .child(Icono::new(opcion.icono, tinta).tam(18.0))
        .child(Texto::new(opcion.nombre, tinta).tam(13.0))
}
