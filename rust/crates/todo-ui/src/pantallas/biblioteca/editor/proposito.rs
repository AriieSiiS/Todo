//! Campos del editor de propósitos (`_goalTypedFields`): etiqueta encima,
//! campos de dos en dos, el año y la nota.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, IntoElement, SharedString, Window};
use todo_dominio::enumerados::{TipoBiblioteca, TipoMedio};
use todo_ui_kit::desplegable;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{marco, Tema};

use super::{Clave, EditorObra, Lista};

/// Etiqueta en negrita, 8 de hueco y el campo.
fn con_etiqueta(etiqueta: &'static str, campo: impl IntoElement, tema: &Tema) -> AnyElement {
    div().flex().flex_col().child(Texto::cuerpo(etiqueta, tema.texto_fuerte).peso(700)).child(div().h(px(8.0))).child(campo).into_any_element()
}

/// Lo que necesitan los campos para dibujarse.
struct Pinta<'a, 'b> {
    e: &'a EditorObra,
    tema: &'a Tema,
    window: &'a Window,
    cx: &'a Context<'b, EditorObra>,
}

impl Pinta<'_, '_> {
    fn texto(&self, clave: Clave, etiqueta: &'static str) -> AnyElement {
        let campo = self.e.campo(clave);
        let caja = marco::campo(self.tema, campo.read(self.cx).enfocado(self.window), None, campo.clone(), None);
        con_etiqueta(etiqueta, caja, self.tema)
    }

    fn lista(&self, lista: Lista, etiqueta: &'static str, valor: String) -> AnyElement {
        let contenido = Texto::new(valor, self.tema.texto_fuerte).tam(16.0).una_linea();
        let caja = div()
            .id(SharedString::from(format!("proposito-{lista:?}")))
            .relative()
            .cursor_pointer()
            .child(marco::campo(self.tema, false, None, contenido, Some(desplegable::flecha(self.tema))))
            .child(self.e.medida(lista).capa())
            .on_click(self.cx.listener(move |e, _, _, cx| e.abrir_lista(lista, cx)));
        con_etiqueta(etiqueta, caja, self.tema)
    }
}

/// Dos campos en una fila, 14 de hueco.
fn pareja(a: AnyElement, b: AnyElement) -> AnyElement {
    div()
        .flex()
        .items_start()
        .child(div().flex_1().min_w_0().child(a))
        .child(div().w(px(14.0)).flex_none())
        .child(div().flex_1().min_w_0().child(b))
        .into_any_element()
}

pub(super) fn campos(e: &EditorObra, tema: &Tema, window: &Window, cx: &Context<EditorObra>) -> Div {
    let p = Pinta { e, tema, window, cx };
    let t = |clave, etiqueta| p.texto(clave, etiqueta);
    let mut filas = vec![t(Clave::Titulo, "Título *")];
    match e.d.tipo {
        TipoBiblioteca::Juego => {
            filas.push(pareja(t(Clave::Plataforma, "Plataforma"), t(Clave::AnioSalida, "Año de lanzamiento")));
            filas.push(pareja(t(Clave::Desarrollador, "Desarrollador"), t(Clave::Genero, "Género")));
            filas.push(t(Clave::Duracion, "Horas estimadas"));
        }
        TipoBiblioteca::Libro => {
            filas.push(pareja(t(Clave::Autor, "Autor"), t(Clave::AnioSalida, "Año de publicación")));
            let tipo = p.lista(Lista::TipoLibro, "Tipo *", e.texto(Clave::Creador, cx));
            filas.push(pareja(tipo, p.lista(Lista::FormatoLibro, "Formato *", e.texto(Clave::Formato, cx))));
            filas.push(pareja(t(Clave::Genero, "Género"), t(Clave::Paginas, "Páginas / Volúmenes")));
        }
        TipoBiblioteca::PeliSerie => {
            let medio = if e.d.medio == TipoMedio::Serie { "Serie" } else { "Película" };
            filas.push(pareja(p.lista(Lista::Medio, "Tipo *", medio.to_owned()), t(Clave::AnioSalida, "Año de estreno")));
            if e.d.serie() {
                filas.push(t(Clave::Temporadas, "Temporadas disponibles"));
            }
            filas.push(pareja(t(Clave::Duracion, "Duración"), t(Clave::Pais, "País de origen")));
            filas.push(pareja(t(Clave::Creador, "Director / Creador"), t(Clave::Genero, "Género")));
        }
    }
    filas.push(p.lista(Lista::Anio, "Año *", e.anio.to_string()));
    filas.push(t(Clave::Nota, "Nota opcional"));
    div().flex_1().min_w_0().flex().flex_col().gap(px(16.0)).children(filas)
}
