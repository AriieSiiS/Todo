//! «Personalizar el Wrapped» (`_PanelPersonalizar`): portada, libro del año,
//! colores, música, diapositivas y qué obras cuentan. Se guarda solo para
//! ese año.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, EventEmitter, FocusHandle, PathPromptOptions, Render, SharedString, Window};
use todo_aplicacion::wrapped::modelo::{normalizar, pista, AjustesTipo, Tipo, PISTAS};
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, casilla::casilla, chip, Tema};

use super::diapositivas::nombres;
use super::piezas::Paleta;

/// Por encima del reproductor (40).
const PRIORIDAD: usize = 45;
const AUDIO: [&str; 4] = ["mp3", "m4a", "wav", "ogg"];
const PALETAS: [(&str, &str); 8] = [
    ("aurora", "Aurora"),
    ("atardecer", "Atardecer"),
    ("bosque", "Bosque"),
    ("oceano", "Océano"),
    ("brasa", "Brasa"),
    ("orquidea", "Orquídea"),
    ("oro", "Oro"),
    ("noche", "Noche"),
];

pub enum EventoPanel {
    Cerrar,
    Guardar(Box<AjustesTipo>),
}

/// Una obra que se puede elegir.
#[derive(Clone)]
pub struct Elegible {
    pub id: String,
    pub titulo: String,
}

/// Lo que necesita el panel al abrirse.
pub struct Entrada {
    pub tipo: Tipo,
    pub anio: i32,
    /// Ajustes propios del año (los que se guardan).
    pub propio: AjustesTipo,
    /// Los que se aplican (año y generales), para el estado actual.
    pub efectivos: AjustesTipo,
    /// Terminadas ese año, de la última a la primera.
    pub del_anio: Vec<Elegible>,
    pub destacables: Vec<Elegible>,
    pub ruta: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Selector {
    Portada,
    Destacado,
}

pub struct PanelPersonalizar {
    tipo: Tipo,
    anio: i32,
    propio: AjustesTipo,
    portada: Option<String>,
    destacado: Option<String>,
    paleta: Option<String>,
    musica: Option<String>,
    ocultar: Vec<String>,
    excluir: Vec<String>,
    del_anio: Vec<Elegible>,
    elegibles: Vec<Elegible>,
    ruta: String,
    medidas: [Medida; 2],
    menu: Option<Selector>,
    foco: FocusHandle,
}

impl EventEmitter<EventoPanel> for PanelPersonalizar {}

/// Por id o por título normalizado (exacto o contenido), como `ResumenObras.buscar`.
fn buscar<'a>(lista: &'a [Elegible], clave: Option<&str>) -> Option<&'a Elegible> {
    let clave = clave.map(str::trim).filter(|c| !c.is_empty())?;
    if let Some(e) = lista.iter().find(|e| e.id == clave) {
        return Some(e);
    }
    let buscado = normalizar(clave);
    lista.iter().find(|e| normalizar(&e.titulo) == buscado).or_else(|| lista.iter().find(|e| normalizar(&e.titulo).contains(&buscado)))
}

/// `titleSmall` de Material.
fn apartado(texto: &'static str, tema: &Tema) -> Div {
    div().pt(px(14.0)).pb(px(6.0)).child(Texto::new(texto, tema.texto_fuerte).tam(14.0).peso(500).alto(20.0 / 14.0).espaciado(0.1))
}

fn circulo(color: gpui_kit::Rgba) -> AnyElement {
    div().size(px(18.0)).rounded_full().bg(color).into_any_element()
}

impl PanelPersonalizar {
    pub fn new(e: Entrada, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut elegibles = e.del_anio.clone();
        for d in e.destacables {
            if !elegibles.iter().any(|x| x.id == d.id) {
                elegibles.push(d);
            }
        }
        let foco = cx.focus_handle();
        window.focus(&foco, cx);
        PanelPersonalizar {
            tipo: e.tipo,
            anio: e.anio,
            portada: e.propio.portada.clone(),
            destacado: e.propio.destacado.clone(),
            paleta: e.propio.paleta.clone(),
            musica: e.propio.musica.clone(),
            propio: e.propio,
            ocultar: e.efectivos.ocultar,
            excluir: e.efectivos.excluir,
            del_anio: e.del_anio,
            elegibles,
            ruta: e.ruta,
            medidas: [Medida::default(), Medida::default()],
            menu: None,
            foco,
        }
    }

    fn resultado(&self) -> AjustesTipo {
        AjustesTipo {
            portada: self.portada.clone(),
            destacado: self.destacado.clone(),
            paleta: self.paleta.clone(),
            musica: self.musica.clone(),
            ocultar: self.ocultar.clone(),
            excluir: self.excluir.clone(),
            ..self.propio.clone()
        }
    }

    fn valor(&mut self, cual: Selector) -> &mut Option<String> {
        match cual {
            Selector::Portada => &mut self.portada,
            Selector::Destacado => &mut self.destacado,
        }
    }

    fn excluido(&self, e: &Elegible) -> bool {
        let titulo = normalizar(&e.titulo);
        self.excluir.iter().any(|x| *x == e.id || normalizar(x) == titulo)
    }

    fn alternar_obra(&mut self, n: usize, cx: &mut Context<Self>) {
        let Some(e) = self.del_anio.get(n).cloned() else { return };
        let contaba = !self.excluido(&e);
        let titulo = normalizar(&e.titulo);
        self.excluir.retain(|x| *x != e.id && normalizar(x) != titulo);
        if contaba {
            self.excluir.push(e.titulo);
        }
        cx.notify();
    }

    fn alternar_diapositiva(&mut self, id: &str, cx: &mut Context<Self>) {
        match self.ocultar.iter().position(|x| x == id) {
            Some(n) => {
                self.ocultar.remove(n);
            }
            None => self.ocultar.push(id.to_owned()),
        }
        cx.notify();
    }

    fn elegir_mp3(&mut self, cx: &mut Context<Self>) {
        let opciones = PathPromptOptions { files: true, directories: false, multiple: false, prompt: None };
        let respuesta = cx.prompt_for_paths(opciones);
        cx.spawn(async move |p, cx| {
            let Some(ruta) = respuesta.await.ok().and_then(Result::ok).flatten().and_then(|r| r.into_iter().next()) else { return };
            let extension = ruta.extension().and_then(|e| e.to_str()).map(str::to_lowercase).unwrap_or_default();
            if AUDIO.contains(&extension.as_str()) {
                let _ = p.update(cx, |p, cx| {
                    p.musica = Some(ruta.to_string_lossy().into_owned());
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

// ---------------------------------------------------------------- piezas

impl PanelPersonalizar {
    /// Fila «Portada» o «Libro del año» con su `DropdownButton`.
    fn selector(&self, cual: Selector, tema: &Tema, cx: &mut Context<Self>) -> Div {
        let (titulo, automatico, valor) = match cual {
            Selector::Portada => ("Portada", "Automática (libro del año)", &self.portada),
            Selector::Destacado => ("Libro del año", "Automático (mejor nota y más horas)", &self.destacado),
        };
        let texto = buscar(&self.elegibles, valor.as_deref()).map_or_else(|| automatico.to_owned(), |e| e.titulo.clone());
        let campo = div()
            .id(SharedString::from(format!("selector-{}", cual as usize)))
            .relative()
            .flex_1()
            .min_w_0()
            .h(px(48.0))
            .flex()
            .items_center()
            .border_b_1()
            .border_color(argb(0xFFBD_BDBD))
            .cursor_pointer()
            .child(div().flex_1().min_w_0().child(Texto::titulo_medio(texto, tema.texto_fuerte).una_linea()))
            .child(desplegable::flecha(tema))
            .child(self.medidas[cual as usize].capa())
            .on_click(cx.listener(move |p, _, _, cx| {
                p.menu = Some(cual);
                cx.notify();
            }));
        div().flex().items_center().child(div().w(px(130.0)).flex_none().child(Texto::cuerpo(titulo, tema.texto_fuerte))).child(campo)
    }

    fn colores(&self, tema: &Tema, cx: &mut Context<Self>) -> Div {
        let actual = self.paleta.as_deref().unwrap_or("automatica");
        let mut chips = vec![chip::eleccion("paleta-auto", "De las portadas", None, actual == "automatica", tema)
            .on_click(cx.listener(|p, _, _, cx| {
                p.paleta = None;
                cx.notify();
            }))
            .into_any_element()];
        for (id, nombre) in PALETAS {
            let color = Paleta::por_nombre(id).map_or(argb(0xFF00_0000), |p| p.a);
            let elegido = actual == id || Paleta::por_nombre(actual) == Paleta::por_nombre(id);
            let c = chip::eleccion(SharedString::from(format!("paleta-{id}")), nombre, Some(circulo(color)), elegido, tema).on_click(cx.listener(
                move |p, _, _, cx| {
                    p.paleta = Some(id.to_owned());
                    cx.notify();
                },
            ));
            chips.push(c.into_any_element());
        }
        div().flex().flex_wrap().gap(px(6.0)).children(chips)
    }

    fn musica(&self, tema: &Tema, cx: &mut Context<Self>) -> Div {
        let sin = self.musica.as_deref().is_some_and(|m| m.eq_ignore_ascii_case("ninguna"));
        let propia = self.musica.as_deref().filter(|m| !sin && pista(Some(m)).is_none());
        let marcada = pista(self.musica.as_deref()).map(|p| p.id).or_else(|| self.musica.is_none().then(|| self.tipo.pista()));
        let mut chips: Vec<AnyElement> = PISTAS
            .iter()
            .map(|p| {
                let id = p.id;
                chip::eleccion(SharedString::from(format!("pista-{id}")), format!("{} · {}", p.nombre, p.estilo), None, marcada == Some(id), tema)
                    .on_click(cx.listener(move |p, _, _, cx| {
                        p.musica = Some(id.to_owned());
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();
        let texto = propia.map_or_else(|| "Elegir un mp3…".to_owned(), |m| format!("Propia: {}", m.rsplit(['\\', '/']).next().unwrap_or(m)));
        chips
            .push(chip::eleccion("pista-propia", texto, None, propia.is_some(), tema).on_click(cx.listener(|p, _, _, cx| p.elegir_mp3(cx))).into_any_element());
        let ninguna = chip::eleccion("pista-ninguna", "Sin música", None, sin, tema).on_click(cx.listener(|p, _, _, cx| {
            p.musica = Some("ninguna".to_owned());
            cx.notify();
        }));
        chips.push(ninguna.into_any_element());
        div().flex().flex_wrap().items_center().gap(px(6.0)).children(chips)
    }

    fn diapositivas(&self, tema: &Tema, cx: &mut Context<Self>) -> Div {
        let chips = nombres(self.tipo).iter().map(|&(id, nombre)| {
            chip::filtro(SharedString::from(format!("diapositiva-{id}")), nombre, None, !self.ocultar.iter().any(|x| x == id), tema)
                .on_click(cx.listener(move |p, _, _, cx| p.alternar_diapositiva(id, cx)))
        });
        div().flex().flex_wrap().gap_x(px(6.0)).gap_y(px(2.0)).children(chips)
    }

    /// `CheckboxListTile` de cada obra terminada ese año.
    fn obras(&self, tema: &Tema, cx: &mut Context<Self>) -> Vec<AnyElement> {
        self.del_anio
            .iter()
            .enumerate()
            .map(|(n, e)| {
                let marca = casilla(SharedString::from(format!("cuenta-{n}")), !self.excluido(e), None, tema);
                div()
                    .id(SharedString::from(format!("obra-{n}")))
                    .cursor_pointer()
                    .on_click(cx.listener(move |p, _, _, cx| p.alternar_obra(n, cx)))
                    .child(todo_ui_kit::lista::Fila::new(e.titulo.clone()).fin(marca).sin_margen().dibujar(tema).min_h(px(40.0)).py(px(0.0)))
                    .into_any_element()
            })
            .collect()
    }

    fn menu(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let cual = self.menu?;
        let yo = cx.weak_entity();
        let cerrar = {
            let yo = yo.clone();
            Rc::new(move |_: &mut Window, cx: &mut App| {
                let _ = yo.update(cx, |p, cx| {
                    p.menu = None;
                    cx.notify();
                });
            })
        };
        let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |p, cx| {
                let titulo = n.checked_sub(1).and_then(|i| p.elegibles.get(i)).map(|e| e.titulo.clone());
                *p.valor(cual) = titulo;
                cx.notify();
            });
        });
        let automatico = if cual == Selector::Portada { "Automática (libro del año)" } else { "Automático (mejor nota y más horas)" };
        let mut opciones = vec![Opcion::texto(automatico).fuerte()];
        opciones.extend(self.elegibles.iter().map(|e| Opcion::texto(e.titulo.clone()).fuerte()));
        let valor = if cual == Selector::Portada { &self.portada } else { &self.destacado };
        let elegida = buscar(&self.elegibles, valor.as_deref()).and_then(|e| self.elegibles.iter().position(|x| x.id == e.id)).map_or(0, |i| i + 1);
        Some(desplegable::Menu::new(opciones, elegida, self.medidas[cual as usize].limites(), al_elegir, cerrar).prioridad(PRIORIDAD + 2))
    }
}

impl Render for PanelPersonalizar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let alto = (f32::from(window.viewport_size().height) - 220.0).max(200.0);
        let pie = format!("Se guarda solo para {} en {}.", self.anio, self.ruta);
        let contenido = div()
            .id("personalizar-wrapped")
            .track_focus(&self.foco)
            .w(px(512.0))
            .max_h(px(alto))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(self.selector(Selector::Portada, &tema, cx))
            .child(self.selector(Selector::Destacado, &tema, cx))
            .child(apartado("Colores", &tema))
            .child(self.colores(&tema, cx))
            .child(apartado("Música", &tema))
            .child(self.musica(&tema, cx))
            .child(apartado("Diapositivas", &tema).pb(px(0.0)))
            .child(self.diapositivas(&tema, cx))
            .child(apartado("Qué cuenta en este Wrapped", &tema).pb(px(0.0)))
            .children(self.obras(&tema, cx))
            .child(div().pt(px(10.0)).child(Texto::pequeno(pie, tema.m3_variante)));
        let cancelar = boton::texto("personalizar-cancelar", "Cancelar", &tema).on_click(cx.listener(|_, _, _, cx| cx.emit(EventoPanel::Cerrar)));
        let guardar = boton::relleno("personalizar-guardar", &tema)
            .child(boton::etiqueta("Guardar", tema.m3_sobre_primario))
            .on_click(cx.listener(|p, _, _, cx| cx.emit(EventoPanel::Guardar(Box::new(p.resultado())))));
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(EventoPanel::Cerrar));
        };
        let titulo = format!("Personalizar el Wrapped de {}", self.anio);
        div().child(Dialogo::new(titulo, contenido, cerrar).accion(cancelar).accion(guardar).prioridad(PRIORIDAD)).children(self.menu(cx))
    }
}
