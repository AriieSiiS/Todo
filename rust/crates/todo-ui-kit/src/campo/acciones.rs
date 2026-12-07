//! Teclas y ratón del campo.

use gpui_kit::{actions, App, ClipboardItem, Context, Div, InteractiveElement, KeyBinding, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Stateful, Window};

use super::edicion as e;
use super::marcas::{CODIGO, CURSIVA, NEGRITA, SUBRAYADO, TACHADO};
use super::{Borde, Campo, EventoCampo, Instantanea};

mod edicion;

actions!(
    campo,
    [
        Borrar,
        BorrarPalabra,
        Suprimir,
        SuprimirPalabra,
        Izquierda,
        Derecha,
        Arriba,
        Abajo,
        PalabraIzquierda,
        PalabraDerecha,
        Inicio,
        Fin,
        InicioTexto,
        FinTexto,
        ElegirIzquierda,
        ElegirDerecha,
        ElegirArriba,
        ElegirAbajo,
        ElegirPalabraIzquierda,
        ElegirPalabraDerecha,
        ElegirInicio,
        ElegirFin,
        ElegirTodo,
        Copiar,
        Cortar,
        Pegar,
        Deshacer,
        Rehacer,
        Intro,
        Siguiente,
        Anterior,
        Negrita,
        Cursiva,
        Subrayado,
        Tachado,
        Codigo,
    ]
);

const CONTEXTO: &str = "Campo";

/// Atajos de Windows, como en un `TextField`.
pub fn registrar_teclas(cx: &mut App) {
    cx.bind_keys(teclas_de_movimiento());
    cx.bind_keys(teclas_de_edicion());
}

fn teclas_de_movimiento() -> Vec<KeyBinding> {
    let c = Some(CONTEXTO);
    vec![
        KeyBinding::new("backspace", Borrar, c),
        KeyBinding::new("ctrl-backspace", BorrarPalabra, c),
        KeyBinding::new("delete", Suprimir, c),
        KeyBinding::new("ctrl-delete", SuprimirPalabra, c),
        KeyBinding::new("left", Izquierda, c),
        KeyBinding::new("right", Derecha, c),
        KeyBinding::new("up", Arriba, c),
        KeyBinding::new("down", Abajo, c),
        KeyBinding::new("ctrl-left", PalabraIzquierda, c),
        KeyBinding::new("ctrl-right", PalabraDerecha, c),
        KeyBinding::new("home", Inicio, c),
        KeyBinding::new("end", Fin, c),
        KeyBinding::new("ctrl-home", InicioTexto, c),
        KeyBinding::new("ctrl-end", FinTexto, c),
        KeyBinding::new("shift-left", ElegirIzquierda, c),
        KeyBinding::new("shift-right", ElegirDerecha, c),
        KeyBinding::new("shift-up", ElegirArriba, c),
        KeyBinding::new("shift-down", ElegirAbajo, c),
        KeyBinding::new("ctrl-shift-left", ElegirPalabraIzquierda, c),
        KeyBinding::new("ctrl-shift-right", ElegirPalabraDerecha, c),
        KeyBinding::new("shift-home", ElegirInicio, c),
        KeyBinding::new("shift-end", ElegirFin, c),
    ]
}

fn teclas_de_edicion() -> Vec<KeyBinding> {
    let c = Some(CONTEXTO);
    vec![
        KeyBinding::new("ctrl-a", ElegirTodo, c),
        KeyBinding::new("ctrl-c", Copiar, c),
        KeyBinding::new("ctrl-insert", Copiar, c),
        KeyBinding::new("ctrl-x", Cortar, c),
        KeyBinding::new("ctrl-v", Pegar, c),
        KeyBinding::new("shift-insert", Pegar, c),
        KeyBinding::new("ctrl-z", Deshacer, c),
        KeyBinding::new("ctrl-y", Rehacer, c),
        KeyBinding::new("ctrl-shift-z", Rehacer, c),
        KeyBinding::new("enter", Intro, c),
        KeyBinding::new("tab", Siguiente, c),
        KeyBinding::new("shift-tab", Anterior, c),
        KeyBinding::new("ctrl-b", Negrita, c),
        KeyBinding::new("ctrl-i", Cursiva, c),
        KeyBinding::new("ctrl-u", Subrayado, c),
        KeyBinding::new("ctrl-shift-s", Tachado, c),
        KeyBinding::new("ctrl-e", Codigo, c),
    ]
}

macro_rules! con {
    ($raiz:expr, $cx:expr, $($accion:ident => $metodo:expr),* $(,)?) => {
        $raiz$(.on_action($cx.listener(|c: &mut Campo, _: &$accion, w, cx| ($metodo)(c, w, cx))))*
    };
}

pub(super) fn con_acciones(raiz: Stateful<Div>, cx: &mut Context<Campo>) -> Stateful<Div> {
    let raiz = con_borrado(raiz, cx);
    let raiz = con_movimiento(raiz, cx);
    let raiz = con_seleccion(raiz, cx);
    con_edicion(raiz, cx)
}

fn con_borrado(raiz: Stateful<Div>, cx: &mut Context<Campo>) -> Stateful<Div> {
    con!(raiz, cx,
        Borrar => |c: &mut Campo, w, cx: &mut Context<Campo>| {
            if c.en_borde(0) {
                return cx.emit(EventoCampo::UnirAnterior);
            }
            c.borrar_hacia(e::anterior(&c.texto, c.cursor()), w, cx)
        },
        BorrarPalabra => |c: &mut Campo, w, cx| c.borrar_hacia(e::palabra_anterior(&c.texto, c.cursor()), w, cx),
        Suprimir => |c: &mut Campo, w, cx: &mut Context<Campo>| {
            if c.en_borde(c.texto.len()) {
                return cx.emit(EventoCampo::UnirSiguiente);
            }
            c.borrar_hacia(e::siguiente(&c.texto, c.cursor()), w, cx)
        },
        SuprimirPalabra => |c: &mut Campo, w, cx| c.borrar_hacia(e::palabra_siguiente(&c.texto, c.cursor()), w, cx),
    )
}

fn con_movimiento(raiz: Stateful<Div>, cx: &mut Context<Campo>) -> Stateful<Div> {
    con!(raiz, cx,
        Izquierda => |c: &mut Campo, w, cx: &mut Context<Campo>| {
            if c.en_borde(0) {
                return cx.emit(EventoCampo::Salir(Borde::Izquierda));
            }
            let destino = if c.seleccion.is_empty() { e::anterior(&c.texto, c.cursor()) } else { c.seleccion.start };
            c.mover(destino, w, cx)
        },
        Derecha => |c: &mut Campo, w, cx: &mut Context<Campo>| {
            if c.en_borde(c.texto.len()) {
                return cx.emit(EventoCampo::Salir(Borde::Derecha));
            }
            let destino = if c.seleccion.is_empty() { e::siguiente(&c.texto, c.cursor()) } else { c.seleccion.end };
            c.mover(destino, w, cx)
        },
        Arriba => |c: &mut Campo, w, cx: &mut Context<Campo>| {
            if c.bloque && c.en_linea_extrema(false) {
                return cx.emit(EventoCampo::Salir(Borde::Arriba));
            }
            c.mover(c.vertical(-1), w, cx)
        },
        Abajo => |c: &mut Campo, w, cx: &mut Context<Campo>| {
            if c.bloque && c.en_linea_extrema(true) {
                return cx.emit(EventoCampo::Salir(Borde::Abajo));
            }
            c.mover(c.vertical(1), w, cx)
        },
        PalabraIzquierda => |c: &mut Campo, w, cx| c.mover(e::palabra_anterior(&c.texto, c.cursor()), w, cx),
        PalabraDerecha => |c: &mut Campo, w, cx| c.mover(e::palabra_siguiente(&c.texto, c.cursor()), w, cx),
        Inicio => |c: &mut Campo, w, cx| c.mover(c.inicio_de_linea(), w, cx),
        Fin => |c: &mut Campo, w, cx| c.mover(c.fin_de_linea(), w, cx),
        InicioTexto => |c: &mut Campo, w, cx| c.mover(0, w, cx),
        FinTexto => |c: &mut Campo, w, cx| c.mover(c.texto.len(), w, cx),
    )
}

fn con_seleccion(raiz: Stateful<Div>, cx: &mut Context<Campo>) -> Stateful<Div> {
    con!(raiz, cx,
        ElegirIzquierda => |c: &mut Campo, w, cx| c.elegir_hasta(e::anterior(&c.texto, c.cursor()), w, cx),
        ElegirDerecha => |c: &mut Campo, w, cx| c.elegir_hasta(e::siguiente(&c.texto, c.cursor()), w, cx),
        ElegirArriba => |c: &mut Campo, w, cx| c.elegir_hasta(c.vertical(-1), w, cx),
        ElegirAbajo => |c: &mut Campo, w, cx| c.elegir_hasta(c.vertical(1), w, cx),
        ElegirPalabraIzquierda => |c: &mut Campo, w, cx| c.elegir_hasta(e::palabra_anterior(&c.texto, c.cursor()), w, cx),
        ElegirPalabraDerecha => |c: &mut Campo, w, cx| c.elegir_hasta(e::palabra_siguiente(&c.texto, c.cursor()), w, cx),
        ElegirInicio => |c: &mut Campo, w, cx| c.elegir_hasta(c.inicio_de_linea(), w, cx),
        ElegirFin => |c: &mut Campo, w, cx| c.elegir_hasta(c.fin_de_linea(), w, cx),
        ElegirTodo => |c: &mut Campo, w: &mut Window, cx: &mut Context<Campo>| {
            c.mover(0, w, cx);
            c.elegir_hasta(c.texto.len(), w, cx)
        },
    )
}

fn con_edicion(raiz: Stateful<Div>, cx: &mut Context<Campo>) -> Stateful<Div> {
    con!(raiz, cx,
        Copiar => |c: &mut Campo, _: &mut Window, cx: &mut Context<Campo>| c.copiar(cx),
        Cortar => |c: &mut Campo, w, cx: &mut Context<Campo>| {
            c.copiar(cx);
            if !c.seleccion.is_empty() {
                c.escribir(None, "", w, cx);
            }
        },
        Pegar => |c: &mut Campo, w, cx: &mut Context<Campo>| {
            if let Some(texto) = cx.read_from_clipboard().and_then(|i| i.text()) {
                if c.bloque && texto.contains('\n') {
                    return cx.emit(EventoCampo::PegarLineas(texto.replace("\r\n", "\n")));
                }
                let texto = if c.una_linea() { texto.replace('\n', " ") } else { texto };
                c.escribir(None, &texto, w, cx);
            }
        },
        Deshacer => |c: &mut Campo, w, cx| c.deshacer(w, cx),
        Rehacer => |c: &mut Campo, w, cx| c.rehacer(w, cx),
        Intro => |c: &mut Campo, w, cx: &mut Context<Campo>| {
            if c.bloque {
                cx.emit(EventoCampo::Dividir);
            } else if c.una_linea() {
                cx.emit(EventoCampo::Enviar);
            } else {
                c.escribir(None, "\n", w, cx);
            }
        },
        Siguiente => |_: &mut Campo, w: &mut Window, cx: &mut Context<Campo>| w.focus_next(cx),
        Anterior => |_: &mut Campo, w: &mut Window, cx: &mut Context<Campo>| w.focus_prev(cx),
        Negrita => |c: &mut Campo, _: &mut Window, cx| c.formato_de_bloque(NEGRITA, cx),
        Cursiva => |c: &mut Campo, _: &mut Window, cx| c.formato_de_bloque(CURSIVA, cx),
        Subrayado => |c: &mut Campo, _: &mut Window, cx| c.formato_de_bloque(SUBRAYADO, cx),
        Tachado => |c: &mut Campo, _: &mut Window, cx| c.formato_de_bloque(TACHADO, cx),
        Codigo => |c: &mut Campo, _: &mut Window, cx| c.formato_de_bloque(CODIGO, cx),
    )
}
