//! «Citas de tus libros» de la cabecera (`LibraryQuotesDialog`): todas las
//! citas, buscables por cita, libro o autor, con editar, borrar y copiar.

use std::{collections::HashMap, rc::Rc};

use chrono::{Datelike, Local};
use gpui_kit::{div, point, prelude::*, px, AnyElement, AppContext, Context, Div, Entity, ScrollHandle, SharedString, Stateful, Window};
use todo_aplicacion::biblioteca::citas::{self, Cita};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Ancla, Medida, Menu, Opcion};
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, dialogo, fuentes, iconos as i, marco, Tema};

use super::comun;
use super::ficha_citas::{self, EstadoCitas};
use super::ficha_ui::superficie;
use super::PantallaBiblioteca;

const PRIORIDAD: usize = 8;

/// El diálogo abierto: su búsqueda, su scroll y las citas que se tocan.
pub struct CitasCabecera {
    busqueda: Entity<Campo>,
    desplazamiento: ScrollHandle,
    libros: ScrollHandle,
    por_libro: bool,
    libro: Option<String>,
    con_nota: bool,
    por_fecha: bool,
    menu_orden: Option<Ancla>,
    pub estado: EstadoCitas,
}

impl CitasCabecera {
    fn volver_al_inicio(&self) {
        self.desplazamiento.set_offset(point(px(0.0), px(0.0)));
    }

    fn restablecer_listas(&self) {
        self.volver_al_inicio();
        self.libros.set_offset(point(px(0.0), px(0.0)));
    }
}

impl PantallaBiblioteca {
    pub(super) fn abrir_citas(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let estilo = Estilo::campo(&Tema::actual(cx));
        let busqueda = cx.new(|cx| Campo::new("", estilo, window, cx).pista("Buscar citas, libros o autores"));
        cx.subscribe(&busqueda, |p, _, _: &EventoCampo, cx| {
            if let Some(c) = &p.citas_cabecera {
                c.restablecer_listas();
            }
            cx.notify();
        })
        .detach();
        self.citas_cabecera = Some(CitasCabecera {
            busqueda,
            desplazamiento: ScrollHandle::new(),
            libros: ScrollHandle::new(),
            por_libro: true,
            libro: None,
            con_nota: false,
            por_fecha: false,
            menu_orden: None,
            estado: EstadoCitas::default(),
        });
        cx.notify();
    }

    fn cerrar_citas(&mut self, cx: &mut Context<Self>) {
        self.citas_cabecera = None;
        cx.notify();
    }
}

/// Las tarjetas que coinciden con la búsqueda, o el aviso de que no hay.
fn lista(p: &PantallaBiblioteca, c: &CitasCabecera, tema: &Tema, ancho: f32, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let obras = &p.datos.read(cx).espacio.estado.biblioteca;
    let todas = citas::de_todos(obras);
    let orden = c.por_libro.then(|| citas::orden_libros(&p.datos.read(cx).espacio, &todas));
    let consulta = c.busqueda.read(cx).texto().to_owned();
    let hay_citas = !todas.is_empty();
    let encontradas: Vec<_> =
        todas.into_iter().filter(|(e, cita)| (!c.con_nota || !cita.nota.trim().is_empty()) && citas::coincide(e, cita, &consulta)).collect();
    if encontradas.is_empty() {
        let texto = if hay_citas { "No hay citas que coincidan" } else { "Todavía no hay citas en tus libros" };
        return div().size_full().flex().items_center().justify_center().child(cuerpo_grande(texto, tema.m3_variante).centrado()).into_any_element();
    }
    let Some(orden) = orden else {
        return tarjetas(&encontradas, c, tema, cx).into_any_element();
    };

    let por_id: HashMap<_, _> = encontradas.chunk_by(|a, b| a.0.id == b.0.id).map(|g| (g[0].0.id.as_str(), g)).collect();
    let es_destacado = |libro: &ElementoBiblioteca| orden.destacado.is_some_and(|e| e.id == libro.id);
    let primero = orden
        .destacado
        .into_iter()
        .chain(orden.abiertos.iter().copied())
        .chain(orden.grupos.iter().flat_map(|g| g.libros.iter().copied()).filter(|e| !es_destacado(e)))
        .find_map(|e| por_id.get(e.id.as_str()).copied());
    let seleccion = c.libro.as_deref().and_then(|id| por_id.get(id).copied()).or(primero).unwrap_or_else(|| por_id[encontradas[0].0.id.as_str()]);
    let libro = seleccion[0].0;
    let fila = |e: &ElementoBiblioteca, grupo| por_id.get(e.id.as_str()).map(|citas| tarjeta_libro(e, citas.len(), e.id == libro.id, grupo, tema, cx));
    let destacado = orden
        .destacado
        .and_then(|e| fila(e, None))
        .map(|tarjeta| div().flex_none().flex().flex_col().gap(px(5.0)).child(Texto::pequeno("Última cita", tema.m3_variante).peso(700)).child(tarjeta));
    let lateral = div()
        .id("libros-con-citas")
        .w(px((ancho * 0.28).clamp(170.0, 298.0)))
        .h_full()
        .flex_none()
        .overflow_y_scroll()
        .track_scroll(&c.libros)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .pr(px(12.0))
        .children(destacado)
        .children(orden.abiertos.iter().filter_map(|e| fila(e, None)))
        .children(orden.grupos.iter().filter_map(|grupo| {
            let visibles: Vec<_> = grupo.libros.iter().filter(|e| !es_destacado(e) && por_id.contains_key(e.id.as_str())).collect();
            let arrastrable = (visibles.len() > 1).then_some(grupo.clave.as_str());
            (!visibles.is_empty()).then(|| {
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .pt(px(6.0))
                    .child(Texto::pequeno(grupo.titulo.clone(), tema.m3_variante).peso(700))
                    .children(visibles.into_iter().filter_map(|e| fila(e, arrastrable)))
            })
        }));
    let encabezado = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(div().min_w_0().flex_1().flex().flex_col().child(Texto::titulo_medio(libro.titulo.clone(), tema.m3_sobre_menu)).children(autor(libro, tema)))
        .child(selector_orden(c, tema, cx));
    div()
        .size_full()
        .flex()
        .child(lateral)
        .child(div().w(px(1.0)).flex_none().h_full().bg(tema.m3_divisor))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .pl(px(12.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(encabezado)
                .child(div().flex_1().min_h_0().child(tarjetas(seleccion, c, tema, cx))),
        )
        .into_any_element()
}

fn tarjetas(citas: &[(&ElementoBiblioteca, Cita)], c: &CitasCabecera, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Stateful<Div> {
    let mut citas: Vec<_> = citas.iter().collect();
    if c.por_libro && c.por_fecha {
        citas.sort_by_key(|(_, cita)| std::cmp::Reverse(cita.fecha));
    }
    let tarjetas = citas.into_iter().map(|(e, cita)| tarjeta(e, cita, !c.por_libro, tema, cx));
    div().id("lista-citas").size_full().overflow_y_scroll().track_scroll(&c.desplazamiento).pr(px(6.0)).flex().flex_col().gap(px(12.0)).children(tarjetas)
}

/// El diálogo y, encima, los de editar, borrar o leer una cita.
pub fn capas(p: &PantallaBiblioteca, window: &Window, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let Some(c) = &p.citas_cabecera else { return Vec::new() };
    let tema = Tema::actual(cx);
    let ventana = window.viewport_size();
    let hueco = (1120f32.min(f32::from(ventana.width) - 48.0), 800f32.min(f32::from(ventana.height) - 48.0));
    let lista = lista(p, c, &tema, hueco.0 - 48.0, cx);
    let enfocado = c.busqueda.read(cx).enfocado(window);
    let filtro = control("citas-con-nota", "Con nota", i::NOTES_OUTLINED, c.con_nota, &tema).on_click(cx.listener(|p, _, _, cx| {
        if let Some(c) = &mut p.citas_cabecera {
            c.con_nota = !c.con_nota;
            c.restablecer_listas();
        }
        cx.notify();
    }));
    let pestana = |id, texto, icono, por_libro| {
        control(id, texto, icono, c.por_libro == por_libro, &tema).on_click(cx.listener(move |p, _, _, cx| {
            if let Some(c) = &mut p.citas_cabecera {
                c.por_libro = por_libro;
                c.restablecer_listas();
            }
            cx.notify();
        }))
    };
    let contenido = div()
        .size_full()
        .p(px(24.0))
        .flex()
        .flex_col()
        .child(cabecera(&tema, cx))
        .child(div().h(px(16.0)))
        .child(
            div()
                .flex()
                .gap(px(12.0))
                .items_center()
                .child(div().flex_1().min_w_0().child(marco::campo(&tema, enfocado, Some(i::SEARCH_ROUNDED), c.busqueda.clone(), None)))
                .child(filtro),
        )
        .child(div().py(px(14.0)).flex().gap(px(8.0)).child(pestana("todas-las-citas", "Todas", i::FORMAT_LIST_BULLETED_ROUNDED, false)).child(pestana(
            "citas-por-libro",
            "Por libro",
            i::MENU_BOOK_OUTLINED,
            true,
        )))
        .child(div().flex_1().min_h_0().child(lista));
    let yo = cx.weak_entity();
    let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.cerrar_citas(cx));
    });
    let mut capas = vec![dialogo::libre("citas-biblioteca", hueco, contenido, (cerrar, PRIORIDAD)).dibujar(window, cx)];
    capas.extend(ficha_citas::capas(&c.estado, window, cx));
    if let Some(ancla) = c.menu_orden {
        let yo = cx.weak_entity();
        let cambiar = move |por_fecha: Option<bool>| {
            let yo = yo.clone();
            move |_: &mut Window, cx: &mut gpui_kit::App| {
                let _ = yo.update(cx, |p, cx| {
                    if let Some(c) = &mut p.citas_cabecera {
                        c.menu_orden = None;
                        if let Some(por_fecha) = por_fecha {
                            c.por_fecha = por_fecha;
                            c.volver_al_inicio();
                        }
                    }
                    cx.notify();
                });
            }
        };
        let opciones =
            vec![Opcion::new("Por página", cambiar(Some(false))).marcada(!c.por_fecha), Opcion::new("Más recientes", cambiar(Some(true))).marcada(c.por_fecha)];
        let alto = match ancla {
            Ancla::Boton(b) => f32::from(b.size.height),
            Ancla::Raton(_) => 0.0,
        };
        capas.push(Menu::new(opciones, ancla, cambiar(None)).sobre(PRIORIDAD + 1).desplazado(alto + 4.0, None).into_any_element());
    }
    capas
}

fn control(id: &'static str, texto: &'static str, icono: char, activo: bool, tema: &Tema) -> Stateful<Div> {
    if activo {
        boton::relleno_con_icono(id, icono, texto, tema)
    } else {
        boton::contorno_con_icono(id, icono, texto, tema)
    }
}

fn selector_orden(c: &CitasCabecera, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let medida = Medida::default();
    let capa = medida.capa();
    let etiqueta = if c.por_fecha { "Más recientes" } else { "Por página" };
    let boton = boton::contorno("orden-citas", tema)
        .child(boton::etiqueta(etiqueta, tema.m3_sobre_menu))
        .child(Icono::new(i::EXPAND_MORE_ROUNDED, tema.m3_variante).tam(18.0))
        .on_click(cx.listener(move |p, _, _, cx| {
            if let Some(c) = &mut p.citas_cabecera {
                c.menu_orden = Some(medida.ancla());
            }
            cx.notify();
        }));
    div().relative().flex_none().child(boton).child(capa)
}

fn autor(libro: &ElementoBiblioteca, tema: &Tema) -> Option<Texto> {
    libro.ficha.author.as_deref().map(str::trim).filter(|a| !a.is_empty()).map(|a| Texto::pequeno(a.to_owned(), tema.m3_variante).una_linea())
}

#[derive(Clone)]
struct LibroArrastrado {
    id: String,
    grupo: String,
    titulo: String,
}

impl Render for LibroArrastrado {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        div().px(px(12.0)).py(px(8.0)).rounded(px(8.0)).bg(tema.panel).child(Texto::pequeno(self.titulo.clone(), tema.m3_sobre_menu))
    }
}

fn tarjeta_libro(
    libro: &ElementoBiblioteca,
    cantidad: usize,
    seleccionado: bool,
    grupo: Option<&str>,
    tema: &Tema,
    cx: &Context<PantallaBiblioteca>,
) -> Stateful<Div> {
    let id = libro.id.clone();
    let borde = if seleccionado { tema.m3_primario } else { tema.m3_divisor };
    let fondo = if seleccionado { con_alfa(tema.m3_primario, 0.16) } else { superficie(tema) };
    let hover = con_alfa(tema.m3_primario, 0.12);
    let total = if cantidad == 1 { "1 cita".into() } else { format!("{cantidad} citas") };
    let tarjeta = div()
        .id(SharedString::from(format!("citas-libro-{id}")))
        .relative()
        .flex_none()
        .w_full()
        .p(px(9.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .rounded(px(10.0))
        .bg(fondo)
        .hover(move |d| d.bg(hover))
        .cursor_pointer()
        .child(borde_de_color(borde, 10.0))
        .child(div().w(px(42.0)).h(px(63.0)).flex_none().rounded(px(5.0)).overflow_hidden().bg(tema.panel_alt).child(comun::portada(libro, 18.0, 5.0)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(Texto::new(libro.titulo.clone(), tema.m3_sobre_menu).tam(14.0).peso(700).max_lineas(2))
                .children(autor(libro, tema))
                .child(Texto::pequeno(total, tema.m3_primario)),
        )
        .on_click(cx.listener(move |p, evento, _, cx| {
            if super::colecciones::fue_arrastre(evento) {
                return;
            }
            if let Some(c) = &mut p.citas_cabecera {
                c.libro = Some(id.clone());
                c.volver_al_inicio();
            }
            cx.notify();
        }));
    let Some(grupo) = grupo else { return tarjeta };
    let carga = LibroArrastrado { id: libro.id.clone(), grupo: grupo.to_owned(), titulo: libro.titulo.clone() };
    let destino = libro.id.clone();
    let aceptar = carga.grupo.clone();
    let otro_libro = destino.clone();
    let valido = move |libro: &LibroArrastrado| libro.grupo == aceptar && libro.id != otro_libro;
    let puede_soltar = valido.clone();
    let resalte = con_alfa(tema.m3_primario, 0.30);
    tarjeta
        .cursor(gpui_kit::CursorStyle::OpenHand)
        .child(Icono::new(i::DRAG_INDICATOR_ROUNDED, tema.m3_variante).tam(16.0))
        .on_drag(carga, |carga, _, _, cx| cx.new(|_| carga.clone()))
        .can_drop(move |carga, _, _| carga.downcast_ref::<LibroArrastrado>().is_some_and(&puede_soltar))
        .drag_over(move |estilo, libro: &LibroArrastrado, _, _| if valido(libro) { estilo.bg(resalte) } else { estilo })
        .on_drop(cx.listener(move |p, libro: &LibroArrastrado, _, cx| {
            p.cambiar(cx, |e| {
                e.mover_libro_citas(&libro.grupo, &libro.id, &destino);
            });
        }))
}

/// `bodyLarge`: 16 con altura 1,5.
fn cuerpo_grande(texto: impl Into<gpui_kit::SharedString>, color: gpui_kit::Rgba) -> Texto {
    Texto::new(texto, color).familia(fuentes::SANS).tam(16.0).alto(1.5).espaciado(0.5)
}

fn cabecera(tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let cerrar = boton::de_icono("cerrar-citas", i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(|p, _, _, cx| p.cerrar_citas(cx)));
    div()
        .flex()
        .items_center()
        .child(Icono::new(i::FORMAT_QUOTE_ROUNDED, tema.m3_primario).tam(24.0))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::titulo_grande("Citas de tus libros", tema.m3_sobre_menu).peso(700)))
        .child(cerrar)
}

/// `_LibraryQuoteCard`.
fn tarjeta(e: &ElementoBiblioteca, c: &Cita, mostrar_libro: bool, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let titulo = Texto::new(e.titulo.clone(), tema.m3_primario).familia(fuentes::SANS).tam(14.0).peso(700).alto(20.0 / 14.0).espaciado(0.1);
    let nota = ficha_citas::nota_formateada(c, tema).map(|nota| div().pt(px(12.0)).child(nota));
    let mut sitio: Vec<String> = Vec::new();
    if !c.pagina.is_empty() {
        sitio.push(format!("{} {}", c.etiqueta_pagina, c.pagina));
    }
    if !c.capitulo.is_empty() {
        sitio.push(c.capitulo.clone());
    }
    let fecha = c.fecha.map(|fecha| {
        let local = fecha.with_timezone(&Local);
        let mes = super::graficas::MESES[local.month0() as usize].to_lowercase();
        Texto::pequeno(format!("{} {} {}", local.day(), mes, local.year()), tema.m3_variante)
    });
    let pie = (!sitio.is_empty() || fecha.is_some()).then(|| {
        div()
            .pt(px(10.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(div().flex_1().min_w_0().children((!sitio.is_empty()).then(|| Texto::pequeno(sitio.join(" · "), tema.m3_variante))))
            .children(fecha)
    });
    let acciones = ficha_citas::acciones(&e.id, c, tema, cx);
    let cita = cuerpo_grande(c.texto.clone(), tema.m3_sobre_menu).tramos(ficha_citas::tramos(&c.formato_texto, 0));
    let contenido = if mostrar_libro {
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(div().flex().items_start().child(div().flex_1().min_w_0().flex().flex_col().child(titulo).children(autor(e, tema))).child(acciones))
            .child(cita)
    } else {
        div().flex().items_start().gap(px(8.0)).child(div().flex_1().min_w_0().child(cita)).child(acciones)
    };
    div()
        .relative()
        .flex_none()
        .w_full()
        .p(px(16.0))
        .flex()
        .flex_col()
        .rounded(px(10.0))
        .bg(superficie(tema))
        .child(borde_de_color(con_alfa(tema.m3_divisor, 0.55), 10.0))
        .child(contenido)
        .children(nota)
        .children(pie)
}
