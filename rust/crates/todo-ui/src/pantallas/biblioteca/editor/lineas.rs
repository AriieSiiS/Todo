//! Filas del editor de obras (`_typedFields`, `_LibraryEditLine`) y sus
//! desplegables.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, IntoElement, SharedString, Window};
use todo_aplicacion::biblioteca::editor::{DatosObra, FORMATOS_LIBRO, TIPOS_LIBRO};
use todo_aplicacion::biblioteca::textos;
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoPublicacion, TipoBiblioteca, TipoMedio};
use todo_dominio::fecha::FechaHora;
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::interruptor::interruptor;
use todo_ui_kit::superficie::borde;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

use super::{Clave, EditorObra, Lista, PRIORIDAD};
use crate::pantallas::biblioteca::comun;

/// Filas en construcción, separadas 8 px.
struct Filas<'a, 'b> {
    e: &'a EditorObra,
    tema: &'a Tema,
    cx: &'a Context<'b, EditorObra>,
    filas: Vec<AnyElement>,
}

impl<'a, 'b> Filas<'a, 'b> {
    fn new(e: &'a EditorObra, tema: &'a Tema, cx: &'a Context<'b, EditorObra>) -> Self {
        Self { e, tema, cx, filas: Vec::new() }
    }

    fn poner(&mut self, etiqueta: &'static str, hijo: impl IntoElement, arriba: bool) {
        self.filas.push(linea(etiqueta, hijo.into_any_element(), arriba, self.tema).into_any_element());
    }

    fn texto(&mut self, clave: Clave, etiqueta: &'static str) {
        let campo = self.e.campo(clave).clone();
        self.poner(etiqueta, div().py(px(12.0)).child(campo), clave == Clave::Nota);
    }

    fn si(&mut self, condicion: bool, rellenar: impl FnOnce(&mut Self)) {
        if condicion {
            rellenar(self);
        }
    }

    fn lista(&mut self, lista: Lista, etiqueta: &'static str, contenido: AnyElement) {
        let medida = self.e.medida(lista);
        let fila = div()
            .id(SharedString::from(format!("lista-{lista:?}")))
            .relative()
            .py(px(12.0))
            .flex()
            .items_center()
            .cursor_pointer()
            .child(div().flex_1().min_w_0().child(contenido))
            .child(desplegable::flecha(self.tema))
            .child(medida.capa())
            .on_click(self.cx.listener(move |e, _, _, cx| e.abrir_lista(lista, cx)));
        self.poner(etiqueta, fila, false);
    }

    /// `(id, etiqueta, texto)`.
    fn interruptor(&mut self, (id, etiqueta, texto): (&'static str, &'static str, &'static str), encendido: bool, cambio: fn(&mut DatosObra)) {
        let fila = div().flex().items_center().child(div().flex_1().min_w_0().child(valor(texto, self.tema))).child(
            interruptor(id, encendido, self.tema).on_click(self.cx.listener(move |e, _, _, cx| {
                cambio(&mut e.d);
                cx.notify();
            })),
        );
        self.poner(etiqueta, fila, false);
    }

    fn fecha(&mut self, etiqueta: &'static str) {
        let dia = self.e.fecha();
        let texto = textos::fecha(&FechaHora::local(dia.and_time(chrono::NaiveTime::MIN)));
        let fila = div()
            .id("fecha-editor-biblioteca")
            .py(px(12.0))
            .flex()
            .items_center()
            .rounded(px(6.0))
            .cursor_pointer()
            .hover(|s| s.bg(self.tema.velo_raton()))
            .child(Icono::new(i::CALENDAR_TODAY_OUTLINED, self.tema.texto_fuerte).tam(18.0))
            .child(div().w(px(10.0)))
            .child(valor(texto, self.tema))
            .on_click(self.cx.listener(|e, _, _, cx| e.abrir_fecha(cx)));
        self.poner(etiqueta, fila, false);
    }

    fn fin(self) -> Div {
        div().flex().flex_col().gap(px(8.0)).children(self.filas)
    }
}

/// Valor de una fila: 14, peso 600.
fn valor(texto: impl Into<SharedString>, tema: &Tema) -> Texto {
    Texto::new(texto, tema.texto_fuerte).tam(14.0).peso(600).una_linea()
}

/// `_LibraryEditLine`: caja `panel` de radio 8 con icono, etiqueta (1/3) y
/// el campo (2/3).
fn linea(etiqueta: &'static str, hijo: AnyElement, arriba: bool, tema: &Tema) -> Div {
    let fila = div().relative().px(px(14.0)).py(px(if arriba { 10.0 } else { 2.0 })).flex().rounded(px(8.0)).bg(tema.panel).child(borde(tema, 8.0));
    let fila = if arriba { fila.items_start() } else { fila.items_center() };
    fila.child(div().pt(px(if arriba { 12.0 } else { 0.0 })).child(Icono::new(comun::icono_campo(etiqueta), tema.acento).tam(17.0)))
        .child(div().w(px(10.0)).flex_none())
        .child(comun::flexible(1.0).pt(px(if arriba { 11.0 } else { 0.0 })).child(Texto::new(etiqueta, tema.texto_suave).tam(13.0).peso(700)))
        .child(div().w(px(14.0)).flex_none())
        .child(comun::flexible(2.0).child(hijo))
}

pub(super) fn campos(e: &EditorObra, tema: &Tema, _window: &Window, cx: &Context<EditorObra>) -> Div {
    let mut f = Filas::new(e, tema, cx);
    match e.d.tipo {
        TipoBiblioteca::Juego => juego(&mut f),
        TipoBiblioteca::Libro => libro(&mut f),
        TipoBiblioteca::PeliSerie => peli(&mut f),
    }
    f.fin()
}

fn completada(f: &Filas) -> bool {
    f.e.d.estado == EstadoBiblioteca::Completado
}

/// Título y las filas de colección (`_collectionFields`).
fn cabeza(f: &mut Filas) {
    f.texto(Clave::Titulo, "Título *");
    f.texto(Clave::Universo, "Universo");
    f.texto(Clave::Saga, "Saga / colección");
    f.texto(Clave::NumeroSaga, "Número de entrega");
    let encendido = f.e.d.ver_numero_saga;
    f.interruptor(("ver-numero-saga", "Mostrar etiquetas", "Aunque sea la única entrega"), encendido, |d| d.ver_numero_saga = !d.ver_numero_saga);
}

/// Estado y, si está completado, la fecha.
fn estado(f: &mut Filas, fecha: &'static str) {
    if f.e.catalogo() {
        return;
    }
    let estado = f.e.d.estado;
    let contenido = div()
        .flex()
        .items_center()
        .child(Icono::new(comun::icono_estado(estado), f.tema.texto_fuerte).tam(18.0))
        .child(div().w(px(10.0)))
        .child(valor(textos::estado_singular(Some(estado)), f.tema));
    f.lista(Lista::Estado, "Estado", contenido.into_any_element());
    f.si(completada(f), |f| f.fecha(fecha));
}

/// Valoración (si está completado) y notas.
fn nota_y_notas(f: &mut Filas) {
    f.si(completada(f), |f| f.texto(Clave::Valoracion, "Valoración opcional"));
    f.texto(Clave::Nota, "Notas opcionales");
}

fn juego(f: &mut Filas) {
    cabeza(f);
    f.texto(Clave::Plataforma, "Plataforma *");
    estado(f, "Fecha completado *");
    f.texto(Clave::AnioSalida, "Año de lanzamiento");
    f.texto(Clave::Genero, "Género");
    f.texto(Clave::Enlace, "Enlace de Steam");
    nota_y_notas(f);
    f.texto(Clave::Desarrollador, "Desarrollador");
    f.texto(Clave::Duracion, "Horas jugadas");
}

fn libro(f: &mut Filas) {
    cabeza(f);
    f.texto(Clave::Autor, "Autor *");
    estado(f, "Fecha completado *");
    f.texto(Clave::AnioSalida, "Año de publicación");
    let formato = f.e.texto(Clave::Formato, f.cx);
    f.lista(Lista::FormatoLibro, "Formato *", valor(formato, f.tema).into_any_element());
    f.texto(Clave::Genero, "Género");
    nota_y_notas(f);
    f.texto(Clave::Enlace, "Enlace de Goodreads");
    let tipo = f.e.texto(Clave::Creador, f.cx);
    let manga = tipo == "Manga";
    f.lista(Lista::TipoLibro, "Tipo *", valor(tipo, f.tema).into_any_element());
    f.si(manga, |f| {
        let contenido = match f.e.d.publicacion {
            Some(p) => valor(nombre_publicacion(p), f.tema),
            None => Texto::new("Selecciona estado", con_alfa(f.tema.texto_suave, 0.72)).tam(14.0).una_linea(),
        };
        f.lista(Lista::Publicacion, "Publicación", contenido.into_any_element());
        f.texto(Clave::ProgresoActual, "Capítulos leídos");
        f.texto(Clave::ProgresoTotal, "Total de capítulos");
    });
    f.texto(Clave::Paginas, "Páginas / Volúmenes");
    let editando = f.e.editando() && !f.e.catalogo();
    f.si(editando, |f| f.texto(Clave::Pagina, "Página de la edición (manual)"));
}

fn peli(f: &mut Filas) {
    cabeza(f);
    let medio = if f.e.d.medio == TipoMedio::Serie { "Serie" } else { "Película" };
    f.lista(Lista::Medio, "Tipo *", valor(medio, f.tema).into_any_element());
    let serie = f.e.d.serie();
    f.si(serie, |f| {
        f.texto(Clave::Temporadas, "Temporadas disponibles");
        let encendido = f.e.d.nueva_temporada;
        f.interruptor(("nueva-temporada", "Próxima temporada", "Temporada confirmada"), encendido, |d| d.nueva_temporada = !d.nueva_temporada);
        f.si(f.e.d.temporada.is_none(), |f| f.texto(Clave::ProgresoTemporada, "Temporada actual (opcional)"));
        f.texto(Clave::ProgresoActual, "Episodios vistos");
        f.texto(Clave::ProgresoTotal, "Total de episodios de la temporada");
    });
    estado(f, "Fecha completado / visto *");
    f.texto(Clave::AnioSalida, "Año de estreno");
    f.texto(Clave::Formato, "Formato");
    f.texto(Clave::Genero, "Género");
    nota_y_notas(f);
    f.texto(Clave::Enlace, "Enlace de Letterboxd");
    f.texto(Clave::Creador, "Director / Creador");
    f.texto(Clave::Duracion, "Duración");
    f.texto(Clave::Pais, "País de origen");
}

fn nombre_publicacion(p: EstadoPublicacion) -> &'static str {
    match p {
        EstadoPublicacion::EnEmision => "En publicación",
        EstadoPublicacion::Terminada => "Finalizado",
    }
}

/// Opciones de un desplegable y la elegida.
fn opciones(e: &EditorObra, lista: Lista, cx: &App) -> (Vec<Opcion>, usize) {
    let textos =
        |lista: &[&str], actual: &str| (lista.iter().map(|t| Opcion::texto(t.to_string())).collect(), lista.iter().position(|t| *t == actual).unwrap_or(0));
    match lista {
        Lista::Estado => {
            let tema = Tema::actual(cx);
            let o = EstadoBiblioteca::TODOS
                .iter()
                .map(|s| Opcion::con_icono(comun::icono_estado(*s), tema.texto_fuerte, textos::estado_singular(Some(*s))))
                .collect();
            (o, EstadoBiblioteca::TODOS.iter().position(|s| *s == e.d.estado).unwrap_or(0))
        }
        Lista::Medio => textos(&["Película", "Serie"], if e.d.medio == TipoMedio::Serie { "Serie" } else { "Película" }),
        Lista::TipoLibro => textos(&TIPOS_LIBRO, &e.texto(Clave::Creador, cx)),
        Lista::FormatoLibro => textos(&FORMATOS_LIBRO, &e.texto(Clave::Formato, cx)),
        Lista::Publicacion => textos(&["En publicación", "Finalizado"], e.d.publicacion.map_or("", nombre_publicacion)),
        Lista::Anio => {
            let anios = e.anios();
            (anios.iter().map(|a| Opcion::texto(a.to_string())).collect(), anios.iter().position(|a| *a == e.anio).unwrap_or(0))
        }
    }
}

/// Lo que hace elegir la opción `n` de un desplegable.
fn elegir(e: &mut EditorObra, lista: Lista, n: usize, cx: &mut Context<EditorObra>) {
    match lista {
        Lista::Estado => e.d.estado = EstadoBiblioteca::TODOS.get(n).copied().unwrap_or(e.d.estado),
        Lista::Medio => e.d.medio = if n == 1 { TipoMedio::Serie } else { TipoMedio::Pelicula },
        Lista::TipoLibro => e.poner_texto(Clave::Creador, TIPOS_LIBRO[n.min(2)].to_owned(), cx),
        Lista::FormatoLibro => e.poner_texto(Clave::Formato, FORMATOS_LIBRO[n.min(1)].to_owned(), cx),
        Lista::Publicacion => e.d.publicacion = Some(if n == 0 { EstadoPublicacion::EnEmision } else { EstadoPublicacion::Terminada }),
        Lista::Anio => e.anio = e.anios().get(n).copied().unwrap_or(e.anio),
    }
    cx.notify();
}

/// El desplegable abierto.
pub(super) fn menu(e: &EditorObra, cx: &Context<EditorObra>) -> Option<AnyElement> {
    let lista = e.menu?;
    let (opciones, elegida) = opciones(e, lista, cx);
    let yo = cx.weak_entity();
    let cerrar = {
        let yo = yo.clone();
        Rc::new(move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| {
                e.menu = None;
                cx.notify();
            });
        })
    };
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |e, cx| elegir(e, lista, n, cx));
    });
    Some(desplegable::Menu::new(opciones, elegida, e.medida(lista).limites(), al_elegir, cerrar).prioridad(PRIORIDAD + 2).into_any_element())
}

/// Pista de cada campo (cambia con el tipo y entre obra y propósito).
pub(super) fn pista(clave: Clave, tipo: TipoBiblioteca, proposito: bool) -> &'static str {
    let segun = |juego, libro, peli| match tipo {
        TipoBiblioteca::Juego => juego,
        TipoBiblioteca::Libro => libro,
        TipoBiblioteca::PeliSerie => peli,
    };
    let o = |obra, goal| if proposito { goal } else { obra };
    match clave {
        Clave::Titulo => segun("Ej. Prey", "Ej. El Priorato del Naranjo", "Ej. El Padrino"),
        Clave::Plataforma => "Ej. PC",
        Clave::Desarrollador => "Ej. Arkane Studios",
        Clave::Autor => "Ej. Samantha Shannon",
        Clave::AnioSalida => segun("Ej. 2017", "Ej. 2023", "Ej. 1972"),
        Clave::Creador => o("Ej. Francis Ford Coppola (opcional)", "Ej. Francis Ford Coppola"),
        Clave::Formato => "Ej. Digital",
        Clave::Genero if proposito => segun("Ej. Inmersivo, RPG", "Ej. Fantasía, Clásico", "Ej. Drama, Acción"),
        Clave::Genero => segun("Ej. Inmersivo, RPG...", "Ej. Fantasía, Manga...", "Ej. Drama, Acción..."),
        Clave::Duracion if proposito => segun("Ej. 20 h", "", "Ej. 2h 55m"),
        Clave::Duracion => segun("Ej. 28 h (opcional)", "", "Ej. 2 h 55 min"),
        Clave::Pais => o("Ej. Estados Unidos (opcional)", "Ej. Estados Unidos"),
        Clave::Paginas => o("Ej. 832 páginas / 3 tomos (opcional)", "Ej. 864 páginas"),
        Clave::Pagina => "Opcional; sustituye el progreso sincronizado con el Kindle",
        Clave::Nota => o("Añade contexto, una reseña o cualquier detalle…", "Añade contexto o motivo..."),
        Clave::Valoracion => "Ej. 4,5",
        Clave::Enlace => segun("https://store.steampowered.com/app/…", "https://www.goodreads.com/book/show/…", "https://letterboxd.com/film/…"),
        Clave::Universo => "Ej. Warhammer 40.000 (opcional)",
        Clave::Saga => "Ej. Carl el mazmorrero",
        Clave::NumeroSaga | Clave::Temporadas => "Ej. 2",
        Clave::ProgresoActual => segun("", "Ej. 24", "Ej. 3"),
        Clave::ProgresoTotal => segun("", "Ej. 86", "Ej. 9"),
        Clave::ProgresoTemporada => "Ej. 1",
    }
}
