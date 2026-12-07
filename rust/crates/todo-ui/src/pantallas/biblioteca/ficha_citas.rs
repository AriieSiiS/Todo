//! Pestaña Citas de la ficha (`BookQuotesPanel`): tarjetas paginadas sin
//! scroll, «Leer cita completa», editar, borrar y copiar.

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, App, AppContext, ClipboardItem, Context, Div, Entity, SharedString, Stateful, Window};
use todo_aplicacion::biblioteca::citas::{self, CambioCita, Cita, TramoCita};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_ui_kit::campo::marcas::{Formato, Tramo, CURSIVA, NEGRITA, SUBRAYADO, TACHADO};
use todo_ui_kit::campo::{Campo, Estilo};
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, globo, iconos as i, marco, Tema};

use super::ficha_ui::{superficie, PRIORIDAD};
use super::PantallaBiblioteca;

/// Lo que se ve y se está haciendo con las citas de la ficha.
#[derive(Default)]
pub struct EstadoCitas {
    pub pagina: usize,
    completa: Option<Cita>,
    /// Obra y cita que se van a borrar (falta confirmarlo).
    borrar: Option<(String, Cita)>,
    editar: Option<Edicion>,
}

struct Edicion {
    obra: String,
    cita: Cita,
    /// Texto, página, capítulo y nota.
    campos: [Entity<Campo>; 4],
}

/// Alto de una tarjeta y si hace falta «Leer cita completa».
struct Medicion {
    alto: f32,
    completa: bool,
}

fn texto_cita(c: &Cita, tema: &Tema) -> Texto {
    Texto::new(c.texto.clone(), tema.m3_sobre_menu).tam(14.0).alto(1.35).max_lineas(5).tramos(tramos(&c.formato_texto, 0))
}

pub(super) fn texto_nota(c: &Cita, tema: &Tema) -> Option<Texto> {
    nota_formateada(c, tema).map(|t| t.tam(13.0).alto(1.3).max_lineas(2))
}

pub(super) fn nota_formateada(c: &Cita, tema: &Tema) -> Option<Texto> {
    (!c.nota.is_empty()).then(|| Texto::cuerpo(format!("Nota: {}", c.nota), tema.m3_variante).cursiva().tramos(tramos(&c.formato_nota, "Nota: ".len())))
}

pub(super) fn tramos(formato: &[TramoCita], desplazamiento: usize) -> Vec<Tramo> {
    formato.iter().map(|t| Tramo { rango: (t.inicio + desplazamiento)..(t.fin + desplazamiento), formato: Formato { bits: t.marcas, enlace: None } }).collect()
}

/// `_BookQuoteLayout`: 26 de relleno, 32 de cabecera, 8 y el texto.
fn medir(c: &Cita, ancho: f32, tema: &Tema, window: &mut Window) -> Medicion {
    let ancho = (ancho - 26.0).max(1.0);
    let (alto_texto, corta_texto) = texto_cita(c, tema).medida(ancho, window);
    let nota = texto_nota(c, tema).map(|t| t.medida(ancho, window));
    let completa = corta_texto || nota.is_some_and(|(_, corta)| corta);
    let alto = 26.0 + 32.0 + 8.0 + alto_texto + nota.map_or(0.0, |(a, _)| 8.0 + a) + if completa { 32.0 } else { 0.0 };
    Medicion { alto, completa }
}

/// El panel en un hueco de `(ancho, alto)`.
pub fn panel(e: &ElementoBiblioteca, estado: &EstadoCitas, (ancho, alto): (f32, f32), window: &mut Window, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let tema = Tema::actual(cx);
    let lista = citas::ordenadas(e);
    if lista.is_empty() {
        return vacio(&tema).into_any_element();
    }
    let medidas: Vec<Medicion> = lista.iter().map(|c| medir(c, ancho, &tema, window)).collect();
    let paginas = citas::repartir(&medidas.iter().map(|m| m.alto).collect::<Vec<_>>(), alto);
    let actual = estado.pagina.min(paginas.len() - 1);
    let visibles = &paginas[actual];
    let mut columna = div().flex().flex_col().gap(px(8.0));
    for n in visibles {
        columna = columna.child(tarjeta(&e.id, &lista[*n], &medidas[*n], &tema, cx));
    }
    let flechas = (paginas.len() > 1).then(|| {
        let (primera, ultima) = (visibles.first().copied().unwrap_or(0), visibles.last().copied().unwrap_or(0));
        let texto = format!("{}–{} de {}", primera + 1, ultima + 1, lista.len());
        let flecha = |id: &'static str, icono, activa: bool, paso: isize| {
            let color = if activa { tema.m3_variante } else { con_alfa(tema.m3_sobre_menu, 0.38) };
            boton::de_icono(id, icono, color).when(activa, |b| b.on_click(cx.listener(move |p, _, _, cx| p.pasar_citas(paso, cx))))
        };
        div()
            .h(px(48.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_end()
            .child(flecha("citas-anteriores", i::CHEVRON_LEFT_ROUNDED, actual > 0, -1))
            .child(Texto::new(texto, tema.m3_variante).tam(12.0).peso(500).alto(16.0 / 12.0).espaciado(0.5))
            .child(flecha("citas-siguientes", i::CHEVRON_RIGHT_ROUNDED, actual + 1 < paginas.len(), 1))
    });
    div().size_full().flex().flex_col().child(div().flex_1().min_h_0().child(columna)).children(flechas).into_any_element()
}

/// «Todavía no hay citas».
fn vacio(tema: &Tema) -> Div {
    let circulo = div().p(px(20.0)).rounded_full().bg(con_alfa(tema.m3_primario, 0.07)).child(Icono::new(i::FORMAT_QUOTE_ROUNDED, tema.m3_primario).tam(36.0));
    div()
        .w_full()
        .py(px(64.0))
        .px(px(20.0))
        .flex()
        .flex_col()
        .items_center()
        .child(circulo)
        .child(div().h(px(20.0)))
        .child(Texto::new("Todavía no hay citas", tema.m3_sobre_menu).tam(22.0).alto(28.0 / 22.0).espaciado(0.0).peso(700))
        .child(div().h(px(8.0)))
        .child(Texto::new("Los subrayados que guardes en el Kindle aparecerán aquí.", tema.m3_variante).tam(14.0).alto(20.0 / 14.0).centrado())
}

/// `_BookQuoteCard`.
fn tarjeta(obra: &str, c: &Cita, m: &Medicion, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let pagina = (!c.pagina.is_empty()).then(|| {
        let texto = Texto::new(format!("{} {}", c.etiqueta_pagina, c.pagina), tema.m3_primario).tam(12.0).peso(700).alto(16.0 / 12.0).espaciado(0.5);
        div().pr(px(12.0)).child(texto)
    });
    let capitulo = Texto::new(c.capitulo.clone(), tema.m3_variante).tam(12.0).alto(16.0 / 12.0).espaciado(0.4).una_linea();
    let cabecera = div().h(px(32.0)).flex().items_center().children(pagina).child(div().flex_1().min_w_0().child(capitulo)).child(acciones(obra, c, tema, cx));
    let completa = m.completa.then(|| {
        let cita = c.clone();
        let boton = boton::texto_de_color(SharedString::from(format!("cita-completa-{}", c.id)), "Leer cita completa", tema.m3_primario)
            .h(px(28.0))
            .px_0()
            .on_click(cx.listener(move |p, _, _, cx| p.con_citas(cx, |c| c.completa = Some(cita.clone()))));
        div().pt(px(4.0)).flex().child(boton)
    });
    div()
        .relative()
        .h(px(m.alto))
        .w_full()
        .p(px(12.0))
        .flex()
        .flex_col()
        .rounded(px(10.0))
        .bg(superficie(tema))
        .child(borde_de_color(con_alfa(tema.m3_divisor, 0.55), 10.0))
        .child(cabecera)
        .child(div().h(px(8.0)))
        .child(texto_cita(c, tema))
        .children(texto_nota(c, tema).map(|t| div().pt(px(8.0)).child(t)))
        .children(completa)
}

/// Editar, borrar y copiar (`BookQuoteActions`), botones de 32.
pub(super) fn acciones(obra: &str, c: &Cita, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let boton = |id: &str, icono, tam, color| boton::de_icono_tam(SharedString::from(format!("{id}-{}", c.id)), icono, color, tam).size(px(32.0));
    let (editar, borrar, copiar) = ((obra.to_owned(), c.clone()), (obra.to_owned(), c.clone()), c.texto.clone());
    div()
        .flex()
        .child(
            boton("editar-cita", i::EDIT_OUTLINED, 17.0, tema.m3_variante)
                .on_click(cx.listener(move |p, _, window, cx| p.editar_cita(&editar.0, &editar.1, window, cx))),
        )
        .child(
            boton("borrar-cita", i::DELETE_OUTLINE_ROUNDED, 18.0, tema.peligro)
                .on_click(cx.listener(move |p, _, _, cx| p.con_citas(cx, |c| c.borrar = Some(borrar.clone())))),
        )
        .child(boton("copiar-cita", i::CONTENT_COPY_ROUNDED, 17.0, tema.m3_variante).on_click(cx.listener(move |p, _, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(copiar.clone()));
            p.avisar("Cita copiada", cx);
        })))
}

impl PantallaBiblioteca {
    /// Las citas del diálogo de la cabecera si está abierto; si no, las de la ficha.
    fn estado_citas(&self) -> Option<&EstadoCitas> {
        self.citas_cabecera.as_ref().map(|c| &c.estado).or(self.ficha.as_ref().map(|f| &f.citas))
    }

    pub(super) fn con_citas(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut EstadoCitas)) {
        if let Some(c) = &mut self.citas_cabecera {
            cambio(&mut c.estado);
        } else if let Some(f) = &mut self.ficha {
            cambio(&mut f.citas);
        }
        cx.notify();
    }

    fn pasar_citas(&mut self, paso: isize, cx: &mut Context<Self>) {
        self.con_citas(cx, |c| c.pagina = c.pagina.saturating_add_signed(paso));
    }

    fn editar_cita(&mut self, obra: &str, cita: &Cita, window: &mut Window, cx: &mut Context<Self>) {
        let estilo = Estilo::campo(&Tema::actual(cx));
        let valores = [&cita.texto, &cita.pagina, &cita.capitulo, &cita.nota];
        let lineas = [(4, Some(6)), (1, Some(1)), (1, Some(1)), (2, Some(4))];
        let campos = [0, 1, 2, 3].map(|n| cx.new(|cx| Campo::new(valores[n].clone(), estilo, window, cx).lineas(lineas[n].0, lineas[n].1)));
        for (n, formato) in [(0, &cita.formato_texto), (3, &cita.formato_nota)] {
            campos[n].update(cx, |c, cx| c.poner_contenido(valores[n].clone(), tramos(formato, 0), cx));
        }
        for campo in &campos {
            cx.observe(campo, |_, _, cx| cx.notify()).detach();
        }
        campos[0].update(cx, |c, cx| c.enfocar(window, cx));
        self.con_citas(cx, |c| c.editar = Some(Edicion { obra: obra.to_owned(), cita: cita.clone(), campos }));
    }

    fn guardar_cita(&mut self, cx: &mut Context<Self>) {
        let Some(edicion) = self.estado_citas().and_then(|c| c.editar.as_ref()) else { return };
        let obra = edicion.obra.clone();
        let texto = |n: usize| edicion.campos[n].read(cx).texto().to_owned();
        let formato = |n: usize| {
            edicion.campos[n].read(cx).tramos().iter().map(|t| TramoCita { inicio: t.rango.start, fin: t.rango.end, marcas: t.formato.bits }).collect()
        };
        let cambio = CambioCita { texto: texto(0), pagina: texto(1), capitulo: texto(2), nota: texto(3), formato_texto: formato(0), formato_nota: formato(3) };
        let id = edicion.cita.id.clone();
        let mut hecho = false;
        self.cambiar(cx, |e| hecho = e.editar_cita(&obra, &id, &cambio));
        if hecho {
            self.con_citas(cx, |c| c.editar = None);
        } else {
            self.avisar("La cita necesita texto para guardarse.", cx);
        }
    }

    fn confirmar_borrar_cita(&mut self, cx: &mut Context<Self>) {
        let Some((obra, id)) = self.estado_citas().and_then(|c| c.borrar.as_ref()).map(|(o, c)| (o.clone(), c.id.clone())) else { return };
        self.cambiar(cx, |e| {
            e.borrar_cita(&obra, &id);
        });
        self.con_citas(cx, |c| c.borrar = None);
    }
}

type Yo = gpui_kit::WeakEntity<PantallaBiblioteca>;

/// Acción que cambia el estado de las citas.
fn con_yo(yo: &Yo, cambio: impl Fn(&mut EstadoCitas) + 'static) -> dialogo::Accion {
    let yo = yo.clone();
    Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.con_citas(cx, &cambio));
    })
}

fn contorno(id: &'static str, texto: &'static str, accion: dialogo::Accion, tema: &Tema) -> impl IntoElement {
    boton::contorno(id, tema).child(boton::etiqueta(texto, tema.m3_primario)).on_click(move |_, w, cx| accion(w, cx))
}

/// Diálogos de la cita completa, de borrar y de editar.
pub fn capas(estado: &EstadoCitas, window: &Window, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let tema = Tema::actual(cx);
    let yo = cx.weak_entity();
    let mut capas = Vec::new();
    if let Some(c) = &estado.completa {
        let cerrar = con_yo(&yo, |c| c.completa = None);
        let nota = nota_formateada(c, &tema).map(|t| div().pt(px(16.0)).child(t));
        let contenido = div()
            .id("cita-completa")
            .max_h(px(480.0))
            .overflow_y_scroll()
            .child(Texto::cuerpo(c.texto.clone(), tema.m3_sobre_menu).tramos(tramos(&c.formato_texto, 0)))
            .children(nota);
        let boton = contorno("cerrar-cita", "Cerrar", cerrar.clone(), &tema);
        capas.push(Dialogo::new("Cita completa", contenido, move |w, cx| cerrar(w, cx)).accion(boton).prioridad(PRIORIDAD + 2).into_any_element());
    }
    if let Some((_, c)) = &estado.borrar {
        let cerrar = con_yo(&yo, |c| c.borrar = None);
        let contenido = div()
            .flex()
            .flex_col()
            .child(dialogo::texto(c.texto.clone(), &tema).max_lineas(3))
            .child(div().h(px(16.0)))
            .child(dialogo::texto("Se borrará de Todo y no volverá a importarse del Kindle. El subrayado del libro se conserva.", &tema));
        let yo = yo.clone();
        let borrar = boton::relleno_de_color("confirmar-borrar-cita", "Borrar", tema.peligro, tema.m3_sobre_primario).on_click(move |_, _, cx| {
            let _ = yo.update(cx, |p, cx| p.confirmar_borrar_cita(cx));
        });
        let cancelar = contorno("cancelar-borrar-cita", "Cancelar", cerrar.clone(), &tema);
        capas.push(
            Dialogo::new("Borrar cita", contenido, move |w, cx| cerrar(w, cx)).accion(cancelar).accion(borrar).prioridad(PRIORIDAD + 2).into_any_element(),
        );
    }
    capas.extend(estado.editar.as_ref().map(|e| editor(e, &yo, &tema, window, cx)));
    capas
}

/// `_BookQuoteEditDialog`.
fn editor(e: &Edicion, yo: &Yo, tema: &Tema, window: &Window, cx: &App) -> AnyElement {
    let ancho_ventana = f32::from(window.viewport_size().width);
    let ancho = (ancho_ventana - 96.0).clamp(232.0, 680.0);
    let campo = |n: usize, etiqueta: &'static str| campo_cita(e, (n, etiqueta), tema, window, cx);
    let fila = div()
        .flex()
        .gap(px(12.0))
        .child(div().w(px((ancho * 0.3).min(168.0))).child(campo(1, e.cita.etiqueta_pagina)))
        .child(div().flex_1().min_w_0().child(campo(2, "Capítulo")));
    let contenido = div()
        .id("campos-editar-cita")
        .w(px(ancho))
        .max_h(px((f32::from(window.viewport_size().height) - 190.0).max(100.0)))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(campo(0, "Texto de la cita"))
        .child(fila)
        .child(campo(3, "Nota personal"));
    let cerrar = con_yo(yo, |c| c.editar = None);
    let cancelar = contorno("cancelar-cita", "Cancelar", cerrar.clone(), tema);
    let cerrar_cruz = cerrar.clone();
    let cruz =
        boton::de_icono("cerrar-editor-cita", i::CLOSE_ROUNDED, tema.m3_variante).tooltip(globo::de("Cerrar")).on_click(move |_, w, cx| cerrar_cruz(w, cx));
    let yo = yo.clone();
    let guardar = boton::relleno("guardar-cita", tema).child(boton::etiqueta("Guardar cita", tema.m3_sobre_primario)).on_click(move |_, _, cx| {
        let _ = yo.update(cx, |p, cx| p.guardar_cita(cx));
    });
    Dialogo::new("Editar cita", contenido, move |w, cx| cerrar(w, cx))
        .sin_ancho_maximo()
        .junto_al_titulo(cruz)
        .accion(cancelar)
        .accion(guardar)
        .prioridad(PRIORIDAD + 2)
        .into_any_element()
}

/// Un campo del editor con su etiqueta; la cita (0) y la nota (3) llevan la barra de formato.
fn campo_cita(e: &Edicion, (n, etiqueta): (usize, &'static str), tema: &Tema, window: &Window, cx: &App) -> Div {
    let entidad = &e.campos[n];
    let activo = entidad.read(cx).enfocado(window);
    let color = if activo { tema.m3_primario } else { tema.m3_variante };
    let titulo = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(4.0))
        .child(Texto::pequeno(etiqueta, color))
        .when(n == 0 || n == 3, |d| d.child(barra_formato(n, entidad, tema, cx)));
    div().flex().flex_col().gap(px(4.0)).child(titulo).child(marco::campo(tema, activo, None, entidad.clone(), None))
}

/// Nombre, letra y marca (o `None` para las comillas) de un botón de formato.
type BotonFormato = (&'static str, &'static str, Option<u8>);

fn barra_formato(n: usize, campo: &Entity<Campo>, tema: &Tema, cx: &App) -> Div {
    let botones: [BotonFormato; 5] = [
        ("Negrita", "N", Some(NEGRITA)),
        ("Cursiva", "C", Some(CURSIVA)),
        ("Subrayado", "S", Some(SUBRAYADO)),
        ("Tachado", "T", Some(TACHADO)),
        ("Comillas angulares", "«»", None),
    ];
    div().flex().gap(px(2.0)).children(botones.into_iter().map(|b| boton_formato(n, campo, b, tema, cx)))
}

fn boton_formato(n: usize, campo: &Entity<Campo>, (nombre, letra, marca): BotonFormato, tema: &Tema, cx: &App) -> Stateful<Div> {
    let hover = con_alfa(tema.m3_primario, 0.10);
    let fondo_activo = con_alfa(tema.m3_primario, 0.22);
    let activa = marca.is_some_and(|m| campo.read(cx).formato_activo(m));
    let campo = campo.clone();
    let texto = Texto::new(letra, tema.m3_sobre_menu).tam(14.0).peso(if marca == Some(NEGRITA) { 700 } else { 500 }).tachado(marca == Some(TACHADO));
    let texto = match marca {
        Some(CURSIVA) => texto.cursiva(),
        Some(SUBRAYADO) => texto.subrayado(),
        _ => texto,
    };
    div()
        .id((nombre, n))
        .size(px(30.0))
        .rounded(px(7.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(activa, |d| d.bg(fondo_activo))
        .hover(move |d| d.bg(hover))
        .tooltip(globo::de(nombre))
        .child(texto)
        .on_click(move |_, window, cx| {
            campo.update(cx, |c, cx| {
                c.enfocar(window, cx);
                if let Some(marca) = marca {
                    c.alternar_formato(marca, cx);
                } else {
                    c.entre_comillas(window, cx);
                }
            })
        })
}
