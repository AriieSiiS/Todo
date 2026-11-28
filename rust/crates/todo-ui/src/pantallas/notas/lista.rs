//! Lista de notas (`_InboxNotesList`): «Fijadas» y «Todas», cada grupo
//! ordenable arrastrando el asa, o la cuadrícula de dos columnas.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Window};
use todo_aplicacion::notas::{editada, texto_editada};
use todo_aplicacion::Espacio;
use todo_dominio::organizacion::Nota;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::superficie;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::tarjeta::{self, Pieza};
use super::PantallaNotas;
use crate::componentes::{lista_ordenable, rejilla};

/// Lo que se necesita para dibujar una tarjeta de `nota`.
fn pieza<'a>(espacio: &'a Espacio, nota: &'a Nota, marcada: Option<&str>, cuantas: usize) -> Pieza<'a> {
    let categorias = espacio.estado.categorias.iter().filter(|c| nota.categorias.contains(&c.id)).take(cuantas).collect();
    Pieza { nota, categorias, elegida: marcada == Some(nota.id.as_str()), fecha: texto_editada(editada(nota), espacio.ahora()) }
}

pub fn lista(p: &mut PantallaNotas, marcada: Option<&str>, tema: &Tema, window: &mut Window, cx: &mut Context<PantallaNotas>) -> AnyElement {
    let filtro = p.filtro(cx);
    let datos = p.datos.clone();
    let espacio = &datos.read(cx).espacio;
    let notas = espacio.notas_filtradas(&filtro);
    if notas.is_empty() {
        let texto = Texto::cuerpo("Todavía no has guardado ninguna nota.", tema.texto_suave);
        return superficie(tema).size_full().p(px(18.0)).flex().items_center().justify_center().child(texto).into_any_element();
    }
    if p.cuadricula {
        return cuadricula(p, &Pintar { espacio, marcada, tema }, &notas, window, cx);
    }
    let mut columna = div().flex().flex_col();
    for (g, fijadas) in [(0, true), (1, false)] {
        let grupo: Vec<&Nota> = notas.iter().copied().filter(|n| n.fijada == fijadas).collect();
        if grupo.is_empty() {
            continue;
        }
        let entradas = grupo
            .iter()
            .enumerate()
            .map(|(n, nota)| {
                let asa = lista_ordenable::asa_de(g, n, tarjeta::asa(tema), cx).into_any_element();
                div().pb(px(10.0)).child(tarjeta::de_lista(&pieza(espacio, nota, marcada, 3), asa, tema, cx)).into_any_element()
            })
            .collect();
        columna = columna.child(titulo_grupo(fijadas, grupo.len(), tema)).child(p.listas[g].dibujar(entradas, window).pr(px(14.0)).pb(px(4.0)));
    }
    div().id("lista-notas-arrastrable").size_full().overflow_y_scroll().child(columna).into_any_element()
}

/// «Fijadas» o «Todas» con su recuento.
fn titulo_grupo(fijadas: bool, total: usize, tema: &Tema) -> impl IntoElement {
    let (icono, texto) = if fijadas { (i::PUSH_PIN_ROUNDED, "Fijadas") } else { (i::NOTES_ROUNDED, "Todas") };
    div()
        .pt(px(8.0))
        .pb(px(10.0))
        .flex()
        .items_center()
        .child(Icono::new(icono, tema.acento).tam(18.0))
        .child(div().w(px(8.0)))
        .child(Texto::new(texto, tema.texto_fuerte).tam(15.0).peso(800))
        .child(div().w(px(8.0)))
        .child(Texto::cuerpo(total.to_string(), tema.texto_suave))
}

/// Lo común a todas las tarjetas que se dibujan.
#[derive(Clone, Copy)]
struct Pintar<'a> {
    espacio: &'a Espacio,
    marcada: Option<&'a str>,
    tema: &'a Tema,
}

fn cuadricula(p: &mut PantallaNotas, pt: &Pintar, notas: &[&Nota], window: &mut Window, cx: &Context<PantallaNotas>) -> AnyElement {
    let Pintar { espacio, marcada, tema } = *pt;
    let ordenadas: Vec<&Nota> = notas.iter().copied().filter(|n| n.fijada).chain(notas.iter().copied().filter(|n| !n.fijada)).collect();
    p.rejilla.poner_grupo(ordenadas.iter().filter(|n| n.fijada).count());
    let ids: Vec<String> = ordenadas.iter().map(|n| n.id.clone()).collect();
    let tarjetas = p
        .rejilla
        .orden(&ids)
        .into_iter()
        .filter_map(|id| espacio.nota(&id))
        .map(|nota| {
            let asa = rejilla::asa(&nota.id, tarjeta::asa(tema), cx).into_any_element();
            (nota.id.clone(), tarjeta::de_cuadricula(&pieza(espacio, nota, marcada, 2), asa, tema, cx))
        })
        .collect();
    p.rejilla.dibujar(tarjetas, None, window)
}

/// Copia de la tarjeta que se arrastra, dibujada encima de todo.
pub fn copia(p: &mut PantallaNotas, marcada: Option<&str>, tema: &Tema, cx: &mut Context<PantallaNotas>) -> Option<AnyElement> {
    let datos = p.datos.clone();
    let espacio = &datos.read(cx).espacio;
    let asa = || tarjeta::asa(tema).into_any_element();
    if p.cuadricula {
        let nota = espacio.nota(p.rejilla.flotante()?)?;
        let tarjeta = tarjeta::de_cuadricula(&pieza(espacio, nota, marcada, 2), asa(), tema, cx);
        let copia = p.rejilla.copia(tarjeta);
        return rejilla::capa(copia, rejilla::pulsada(p), cx);
    }
    let fijadas = p.lista_activa == 0;
    let filtro = p.filtro(cx);
    let copia = p.listas[p.lista_activa].flotante().and_then(|n| {
        let nota = espacio.notas_filtradas(&filtro).into_iter().filter(|x| x.fijada == fijadas).nth(n)?;
        let tarjeta = tarjeta::de_lista(&pieza(espacio, nota, marcada, 3), asa(), tema, cx);
        p.listas[p.lista_activa].copia(tarjeta)
    });
    lista_ordenable::capa(p, copia, cx)
}
