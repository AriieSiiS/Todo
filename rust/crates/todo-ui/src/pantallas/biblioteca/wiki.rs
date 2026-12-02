//! «Wiki» de la ficha: abre en Obsidian la wiki de la obra o, si aún no
//! tiene (o con el botón derecho), deja elegirla entre las notas del vault.

use std::path::Path;
use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, uniform_list, AnyElement, Context, Div, Entity, EventEmitter, SharedString, Stateful, Window};
use todo_aplicacion::biblioteca::wikis;
use todo_almacen::wikis as guardadas;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::ficha_ui::PRIORIDAD;
use super::PantallaBiblioteca;

/// Lo que se decide en el diálogo.
pub enum Eleccion {
    Cerrar,
    /// La nota elegida, o `None` para quitar la wiki.
    Nota(Option<String>),
}

/// La obra a la que se le elige la wiki.
pub struct Obra {
    /// Título y universo (o saga), para poner primero las notas parecidas.
    pub titulo: (String, String),
    pub actual: Option<String>,
}

pub struct ElegirWiki {
    obra: Obra,
    busqueda: Entity<Campo>,
    notas: Rc<[String]>,
}

impl EventEmitter<Eleccion> for ElegirWiki {}

impl ElegirWiki {
    pub fn new(obra: Obra, notas: Rc<[String]>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let estilo = Estilo::campo(&Tema::actual(cx));
        let busqueda = cx.new(|cx| Campo::new("", estilo, window, cx).lineas(1, Some(1)).etiqueta("Buscar en las notas de Obsidian"));
        cx.subscribe(&busqueda, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        busqueda.update(cx, |c, cx| c.enfocar(window, cx));
        Self { obra, busqueda, notas }
    }

    fn visibles(&self, cx: &Context<Self>) -> Vec<usize> {
        let (titulo, extra) = &self.obra.titulo;
        wikis::candidatas(&self.notas, (titulo, extra), self.busqueda.read(cx).texto())
    }

    fn lista(&self, tema: &Tema, cx: &mut Context<Self>) -> AnyElement {
        let visibles = self.visibles(cx);
        if visibles.is_empty() {
            let texto = Texto::cuerpo("No hay notas que coincidan. Prueba a buscar otra palabra.", tema.texto_fuerte);
            return div().size_full().flex().items_center().justify_center().child(texto).into_any_element();
        }
        uniform_list(
            "notas-wiki",
            visibles.len(),
            cx.processor(move |d: &mut Self, rango: std::ops::Range<usize>, _, cx| {
                let tema = Tema::actual(cx);
                let notas = d.notas.clone();
                let actual = d.obra.actual.clone();
                rango.filter_map(|n| visibles.get(n).and_then(|&j| notas.get(j))).map(|nota| fila(nota, actual.as_deref() == Some(nota), &tema, cx)).collect()
            }),
        )
        .size_full()
        .into_any_element()
    }

    fn pie(&self, tema: &Tema, cx: &mut Context<Self>) -> Option<Div> {
        self.obra.actual.as_ref()?;
        let quitar = boton::contorno("quitar-wiki", tema)
            .child(boton::etiqueta("Quitar la wiki", tema.texto_fuerte))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(Eleccion::Nota(None))));
        Some(div().pt(px(14.0)).flex().justify_end().child(quitar))
    }
}

/// Una nota: su nombre y, debajo, la carpeta donde está.
fn fila(nota: &str, actual: bool, tema: &Tema, cx: &mut Context<ElegirWiki>) -> Stateful<Div> {
    let carpeta = wikis::carpeta(nota);
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(wikis::nombre(nota).to_owned(), tema.texto_fuerte).tam(16.0).una_linea())
        .child(Texto::new(if carpeta.is_empty() { "Vault".to_owned() } else { carpeta.to_owned() }, tema.m3_variante).tam(13.0).una_linea());
    let icono = if actual { i::CHECK } else { i::CHEVRON_RIGHT };
    let elegida = nota.to_owned();
    div()
        .id(SharedString::from(format!("nota-wiki-{nota}")))
        .w_full()
        .h(px(60.0))
        .px(px(16.0))
        .flex()
        .items_center()
        .rounded(px(8.0))
        .cursor_pointer()
        .hover(|s| s.bg(tema.velo_raton()))
        .child(textos)
        .child(div().w(px(16.0)))
        .child(Icono::new(icono, if actual { tema.m3_primario } else { tema.m3_variante }))
        .on_click(cx.listener(move |_, _, _, cx| cx.emit(Eleccion::Nota(Some(elegida.clone())))))
}

impl Render for ElegirWiki {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let cerrar = boton::de_icono("cerrar-wiki", i::CLOSE, tema.m3_icono).on_click(cx.listener(|_, _, _, cx| cx.emit(Eleccion::Cerrar)));
        let titulo = Texto::new("Wiki de Obsidian", tema.texto_fuerte).tam(22.0).peso(700).una_linea();
        let cabecera = div().flex().items_center().child(div().flex_1().child(titulo)).child(cerrar);
        let panel = div()
            .size_full()
            .p(px(24.0))
            .flex()
            .flex_col()
            .child(cabecera)
            .child(div().h(px(12.0)).flex_none())
            .child(marco::con_etiqueta(&tema, &self.busqueda, Some(i::SEARCH), window, cx))
            .child(div().h(px(12.0)).flex_none())
            .child(div().flex_1().min_h_0().child(self.lista(&tema, cx)))
            .children(self.pie(&tema, cx));
        let yo = cx.weak_entity();
        let al_cerrar: dialogo::Accion = Rc::new(move |_, cx| {
            let _ = yo.update(cx, |_, cx| cx.emit(Eleccion::Cerrar));
        });
        dialogo::libre("elegir-wiki", (640.0, 600.0), panel, (al_cerrar, PRIORIDAD + 4)).dibujar(window, cx)
    }
}

impl PantallaBiblioteca {
    /// «Wiki»: la abre en Obsidian o, sin wiki (o con `cambiar`), deja elegirla.
    pub(super) fn wiki(&mut self, cambiar: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = &self.ficha else { return };
        let Some(vault) = guardadas::vault() else {
            return self.avisar("No encuentro tu vault de Obsidian.", cx);
        };
        if let (false, Some(nota)) = (cambiar, &f.wiki) {
            if vault.join(nota).is_file() {
                return cx.open_url(&guardadas::enlace(&vault, nota));
            }
        }
        let id = f.id().to_owned();
        let Some(e) = self.datos.read(cx).espacio.obra(&id) else { return };
        let extra = e.universo.clone().or_else(|| e.saga.clone()).unwrap_or_default();
        let obra = Obra { titulo: (e.titulo.clone(), extra), actual: f.wiki.clone() };
        let notas: Rc<[String]> = guardadas::notas(&vault).into();
        let elegir = cx.new(|cx| ElegirWiki::new(obra, notas, window, cx));
        cx.subscribe(&elegir, move |p, _, eleccion: &Eleccion, cx| p.al_elegir_wiki(&id, eleccion, &vault, cx)).detach();
        self.elegir_wiki = Some(elegir);
        cx.notify();
    }

    fn al_elegir_wiki(&mut self, id: &str, eleccion: &Eleccion, vault: &Path, cx: &mut Context<Self>) {
        self.elegir_wiki = None;
        cx.notify();
        let Eleccion::Nota(nota) = eleccion else { return };
        if let Err(error) = guardadas::guardar(id, nota.as_deref()) {
            return self.avisar(error, cx);
        }
        if let Some(f) = self.ficha.as_mut().filter(|f| f.id() == id) {
            f.wiki.clone_from(nota);
        }
        match nota {
            Some(nota) => cx.open_url(&guardadas::enlace(vault, nota)),
            None => self.avisar("Wiki quitada.", cx),
        }
    }
}

/// Para la ficha: la wiki guardada de una obra.
pub fn de_obra(id: &str) -> Option<String> {
    guardadas::enlaces().remove(id)
}

