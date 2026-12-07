//! La saga abierta (`_abrirColeccion`, `_FondoColeccion` y
//! `_ColeccionDetalle`): cabecera con el progreso y los botones, y los
//! apartados plegables con sus portadas.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use todo_ui_kit::imagen::nitida;

use gpui_kit::{div, linear_color_stop, linear_gradient, prelude::*, px, relative, AnyElement, Context, Div, ObjectFit, SharedString, Window};
use todo_aplicacion::biblioteca::colecciones::{self as col, clave_grupo, clave_obra, es_tomo, estado_obra, obra_en_biblioteca, Catalogo, Coleccion};
use todo_aplicacion::Espacio;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Ancla, Medida};
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, dialogo, globo, iconos as i, Tema};

use super::super::ficha_pie::secundario;
use super::super::PantallaBiblioteca;
use super::arrastre::{self, Arrastre, Sitio};
use super::vista::VERDE;
use super::{catalogo, tarjeta_obra};

pub const PRIORIDAD: usize = 6;

/// Menús que se abren dentro de la saga.
#[derive(Clone, Debug)]
pub enum MenuDetalle {
    Ver,
    /// «Añadir seleccionadas» (`true`) o «Añadir todas».
    Estados(bool),
    /// Clic derecho sobre una portada.
    Obra(Box<ElementoBiblioteca>),
}

/// La saga abierta y sus filtros.
pub struct Detalle {
    pub id: String,
    pub temporadas: Option<Catalogo>,
    /// Tipo elegido en la pestaña al abrirla: solo se ven sus obras.
    pub tipo: Option<TipoBiblioteca>,
    pub ver_quitadas: bool,
    pub seleccionando: bool,
    pub seleccion: HashSet<String>,
    pub por_anio: bool,
    pub ocultar_tengo: bool,
    pub menu: Option<(MenuDetalle, Ancla)>,
    /// Obras y estado que falta confirmar en bloque.
    pub en_bloque: Option<(Vec<ElementoBiblioteca>, EstadoBiblioteca)>,
    pub obra: Option<super::obra::ObraAbierta>,
    pub medida: Medida,
    /// Portada o apartado que se está arrastrando.
    pub arrastre: Option<Arrastre>,
}

impl Detalle {
    pub fn new(id: &str, tipo: Option<TipoBiblioteca>) -> Self {
        Self {
            id: id.to_owned(),
            temporadas: None,
            tipo,
            ver_quitadas: false,
            seleccionando: false,
            seleccion: HashSet::new(),
            por_anio: false,
            ocultar_tengo: false,
            menu: None,
            en_bloque: None,
            obra: None,
            medida: Medida::default(),
            arrastre: None,
        }
    }

    pub fn catalogo(&self) -> &Catalogo {
        self.temporadas.as_ref().unwrap_or_else(|| catalogo())
    }
}

/// Lo que se ve de la saga: sus obras editadas y los apartados que tocan.
pub struct Vista<'a> {
    pub c: &'a Coleccion,
    pub obras: HashMap<usize, ElementoBiblioteca>,
    pub quitadas: Vec<usize>,
    pub ver_quitadas: bool,
    /// Apartados visibles con sus obras, en su orden.
    pub grupos: Vec<(String, Vec<usize>)>,
}

impl<'a> Vista<'a> {
    pub fn new(d: &'a Detalle, e: &Espacio) -> Option<Self> {
        let cat = d.catalogo();
        let c = cat.por_id(&d.id)?;
        let portadas = Catalogo::portadas_enlazadas(e);
        let de_tipo = c.de_tipo(d.tipo, cat);
        let obras: HashMap<usize, ElementoBiblioteca> = de_tipo
            .obras()
            .into_iter()
            .map(|i| {
                let original = &cat.obras[i];
                // En las temporadas manda la ficha de Biblioteca, si ya está.
                let mut obra = d.temporadas.as_ref().and_then(|_| e.obra(&original.id).cloned()).unwrap_or_else(|| cat.editada(e, c, i, &portadas));
                if d.temporadas.is_some() {
                    obra.claves_catalogo.clone_from(&original.claves_catalogo);
                }
                (i, obra)
            })
            .collect();
        let quitadas: Vec<usize> = de_tipo.obras().into_iter().filter(|&i| e.coleccion_oculta(&clave_obra(c, &cat.obras[i]))).collect();
        let ver_quitadas = d.ver_quitadas && !quitadas.is_empty();
        let filtrar = |lista: Vec<usize>| -> Vec<usize> {
            let mut lista: Vec<usize> = lista
                .into_iter()
                .filter(|i| quitadas.contains(i) == ver_quitadas)
                .filter(|i| !d.ocultar_tengo || estado_obra(e, &obras[i]).is_none())
                .collect();
            if d.por_anio {
                lista.sort_by_key(|i| obras[i].ficha.anio_salida.unwrap_or(9999));
            }
            lista
        };
        let mut grupos: Vec<(String, Vec<usize>)> = if d.por_anio {
            vec![("Por año de salida".to_owned(), filtrar(de_tipo.obras()))]
        } else {
            let lista = de_tipo.grupos.iter().map(|g| (g.nombre.clone(), filtrar(cat.obras_del_apartado(e, c, g)))).collect();
            col::segun_orden(lista, e.orden_coleccion(&col::clave_orden_apartados(c)).as_deref(), |(n, _)| n.clone())
        };
        grupos.retain(|(_, l)| !l.is_empty());
        Some(Self { c, obras, quitadas, ver_quitadas, grupos })
    }

    /// Las obras que se ven, en orden.
    pub fn en_orden(&self) -> Vec<ElementoBiblioteca> {
        self.grupos.iter().flat_map(|(_, l)| l.iter().map(|i| self.obras[i].clone())).collect()
    }

    /// Obras sin quitar con su estado.
    fn sin_quitar(&self, e: &Espacio) -> Vec<(&ElementoBiblioteca, Option<EstadoBiblioteca>)> {
        let mut lista: Vec<usize> = self.obras.keys().copied().filter(|i| !self.quitadas.contains(i)).collect();
        lista.sort_unstable();
        lista.iter().map(|i| (&self.obras[i], estado_obra(e, &self.obras[i]))).collect()
    }
}

pub fn dialogo(p: &PantallaBiblioteca, window: &mut Window, cx: &Context<PantallaBiblioteca>) -> Option<AnyElement> {
    let d = p.colecciones.detalle.as_ref()?;
    let e = &p.datos.read(cx).espacio;
    let v = Vista::new(d, e)?.con_arrastre(d.arrastre.as_ref());
    let tema = Tema::actual(cx);
    let contenido = div().relative().size_full().bg(tema.m3_dialogo).children(fondo(v.c, &tema)).child(
        div()
            .absolute()
            .inset_0()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(8.0))
            .flex()
            .flex_col()
            .child(cabecera(d, &v, e, cx))
            .child(div().h(px(14.0)))
            .child(cuerpo(d, &v, e, (&p.logros, &p.sobre), cx)),
    );
    let yo = cx.weak_entity();
    let cerrar: dialogo::Accion = Rc::new(move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.con_colecciones(cx, |c| c.detalle = None));
    });
    let ventana = window.viewport_size();
    let hueco = dialogo::Hueco::con_margen(f32::from(ventana.width), f32::from(ventana.height), 18.0, (28.0, 28.0));
    Some(dialogo::libre("coleccion", hueco, contenido, (cerrar, PRIORIDAD)).dibujar(window, cx))
}

/// `_FondoColeccion`: la imagen de la saga a la derecha, desvaída y fundida
/// con el diálogo. Sin imagen propia no se pinta nada (Flutter usaba la
/// primera portada desenfocada, y GPUI no desenfoca).
fn fondo(c: &Coleccion, tema: &Tema) -> Option<Div> {
    let ruta = todo_almacen::rutas::recurso(c.fondo.as_deref()?);
    let base = tema.m3_dialogo;
    let opacidad = if tema.oscuro { 0.42 } else { 0.5 };
    let imagen = div().absolute().top_0().right_0().h_full().w(relative(0.72)).opacity(opacidad).child(nitida(ruta).object_fit(ObjectFit::Cover));
    let (medio, final_) = if tema.oscuro { (0.55, 0.25) } else { (0.5, 0.3) };
    let tramo = |a: f32, b: f32, ancho: f32| {
        div().h_full().w(relative(ancho)).bg(linear_gradient(90.0, linear_color_stop(con_alfa(base, a), 0.0), linear_color_stop(con_alfa(base, b), 1.0)))
    };
    let horizontal =
        div().absolute().inset_0().flex().child(div().h_full().w(relative(0.28)).bg(base)).child(tramo(1.0, medio, 0.34)).child(tramo(medio, final_, 0.38));
    let tramo_v = |a: f32, b: f32, alto: f32| {
        div().w_full().h(relative(alto)).bg(linear_gradient(180.0, linear_color_stop(con_alfa(base, a), 0.0), linear_color_stop(con_alfa(base, b), 1.0)))
    };
    let vertical = div().absolute().inset_0().flex().flex_col().child(tramo_v(0.35, 0.0, 0.35)).child(tramo_v(0.0, 0.25, 0.65));
    Some(div().absolute().inset_0().child(imagen).child(horizontal).child(vertical))
}

/// Volver, nombre, resumen y progreso, y los botones de la derecha.
fn cabecera(d: &Detalle, v: &Vista, e: &Espacio, cx: &Context<PantallaBiblioteca>) -> Div {
    let tema = Tema::actual(cx);
    let sin_quitar = v.sin_quitar(e);
    let completadas = sin_quitar.iter().filter(|(_, s)| *s == Some(EstadoBiblioteca::Completado)).count();
    let parte = if sin_quitar.is_empty() { 0.0 } else { completadas as f32 / sin_quitar.len() as f32 };
    let barra = div().w(px(240.0)).h(px(6.0)).rounded_full().overflow_hidden().bg(tema.borde_panel).child(div().h_full().w(relative(parte)).bg(argb(VERDE)));
    let volver = boton::de_icono("coleccion-volver", i::ARROW_BACK_ROUNDED, tema.texto_fuerte)
        .w(px(36.0))
        .h(px(40.0))
        .justify_start()
        .tooltip(globo::de("Cerrar"))
        .on_click(cx.listener(|p, _, _, cx| p.con_colecciones(cx, |c| c.detalle = None)));
    let titulos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(v.c.nombre.clone(), tema.texto_fuerte).tam(22.0).peso(800).una_linea().seleccionable("titulo-coleccion"))
        .child(Texto::new(col::resumen(&sin_quitar), tema.texto_suave).tam(13.0).peso(600).una_linea())
        .child(div().h(px(6.0)))
        .child(barra);
    div().flex().items_center().child(div().w(px(6.0))).child(volver).child(titulos).child(botones(d, v, e, cx)).child(div().w(px(6.0)))
}

/// Ver, añadir o seleccionar, y Quitadas.
fn botones(d: &Detalle, v: &Vista, e: &Espacio, cx: &Context<PantallaBiblioteca>) -> Div {
    let tema = Tema::actual(cx);
    let filtrado = d.por_anio || d.ocultar_tengo;
    let mut fila = div().flex().items_center().gap(px(10.0));
    let ver = secundario("coleccion-ver", (Some((if filtrado { i::FILTER_ALT_ROUNDED } else { i::TUNE_ROUNDED }, 18.0)), None), "Ver", &tema);
    fila = fila.child(con_menu(ver, MenuDetalle::Ver, cx));
    let obras = v.en_orden();
    let tomos = !obras.is_empty() && obras.iter().all(es_tomo);
    if !v.ver_quitadas && d.seleccionando {
        fila = fila.child(div().pl(px(0.0)).pr(px(2.0)).child(Texto::cuerpo(format!("{} seleccionadas", d.seleccion.len()), tema.texto_suave).peso(700)));
        let anadir = secundario("coleccion-seleccion-anadir", (Some((i::LIBRARY_ADD_OUTLINED, 18.0)), None), "Añadir seleccionadas", &tema);
        fila = fila.child(con_menu_activo(anadir, MenuDetalle::Estados(true), !d.seleccion.is_empty(), cx));
        let cancelar = secundario("coleccion-seleccion-cancelar", (None, None), "Cancelar", &tema);
        fila = fila.child(cancelar.on_click(cx.listener(|p, _, _, cx| p.terminar_seleccion(cx))));
    } else if !v.ver_quitadas {
        let activo = tomos || obras.iter().any(|o| obra_en_biblioteca(e, o).is_none());
        let anadir =
            secundario("coleccion-anadir-todas", (Some((i::LIBRARY_ADD_OUTLINED, 18.0)), None), if tomos { "Marcar todos" } else { "Añadir todas" }, &tema);
        fila = fila.child(con_menu_activo(anadir, MenuDetalle::Estados(false), activo, cx));
        let seleccionar = secundario("coleccion-seleccionar", (Some((i::CHECKLIST_ROUNDED, 18.0)), None), "Seleccionar", &tema);
        fila = fila.child(seleccionar.on_click(cx.listener(|p, _, _, cx| p.con_detalle(cx, |d| d.seleccionando = true))));
    }
    if v.quitadas.is_empty() {
        // Flutter deja 10 tras «Seleccionar» aunque no haya «Quitadas».
        fila = fila.child(div());
    } else {
        let (icono, texto) = if v.ver_quitadas {
            (i::COLLECTIONS_BOOKMARK_OUTLINED, "Ver la colección".to_owned())
        } else {
            (i::VISIBILITY_OFF_OUTLINED, format!("Quitadas ({})", v.quitadas.len()))
        };
        let ver_quitadas = v.ver_quitadas;
        let boton = secundario("coleccion-ver-quitadas", (Some((icono, 18.0)), None), texto, &tema);
        fila = fila.child(boton.on_click(cx.listener(move |p, _, _, cx| p.con_detalle(cx, |d| d.ver_quitadas = !ver_quitadas))));
    }
    fila
}

fn con_menu(boton: gpui_kit::Stateful<Div>, menu: MenuDetalle, cx: &Context<PantallaBiblioteca>) -> Div {
    con_menu_activo(boton, menu, true, cx)
}

/// Botón que abre un menú debajo; apagado se ve atenuado y no responde.
fn con_menu_activo(boton: gpui_kit::Stateful<Div>, menu: MenuDetalle, activo: bool, cx: &Context<PantallaBiblioteca>) -> Div {
    let medida = Medida::default();
    let capa = medida.capa();
    let boton = if activo {
        boton.on_click(cx.listener(move |p, _, _, cx| {
            let menu = menu.clone();
            p.con_detalle(cx, |d| d.menu = Some((menu, medida.ancla())));
        }))
    } else {
        boton.opacity(0.38).cursor_default()
    };
    div().relative().child(boton).child(capa)
}

/// Logros conseguidos y totales de cada juego, por su id.
type Logros = HashMap<String, (usize, usize)>;

/// Los apartados con su cabecera plegable y sus portadas.
fn cuerpo(
    d: &Detalle,
    v: &Vista,
    e: &Espacio,
    (logros, sobre): (&Logros, &(Option<String>, Option<String>)),
    cx: &Context<PantallaBiblioteca>,
) -> Div {
    let ancho = f32::from(d.medida.limites().size.width) - 12.0;
    let extension = if ancho + 12.0 >= 980.0 {
        194.0
    } else if ancho + 12.0 >= 720.0 {
        176.0
    } else {
        154.0
    };
    let columnas = ((ancho / (extension + 20.0)).ceil() as usize).max(1);
    let lado = ((ancho - 20.0 * (columnas as f32 - 1.0)) / columnas as f32).max(1.0);
    let x = tarjeta_obra::Contexto { d, v, e, lista: Rc::new(v.en_orden()), logros, sobre };
    let mut lista = div().id("apartados-coleccion").absolute().top_0().left_0().size_full().overflow_y_scroll().flex().flex_col();
    // Se arrastra para reordenar solo en la vista normal de la saga.
    let arrastrable = !d.por_anio && !d.seleccionando && !v.ver_quitadas;
    let moviendo_apartado = matches!(d.arrastre, Some(Arrastre::Apartado { .. }));
    for (posicion, (nombre, indices)) in v.grupos.iter().enumerate() {
        let plegado = e.coleccion_oculta(&clave_grupo(v.c, nombre));
        let boton = cabecera_grupo(v.c, nombre, indices.len(), plegado, cx);
        lista = lista.child(if arrastrable && v.grupos.len() > 1 {
            arrastre::cabecera(boton, (nombre, indices.len(), posicion), d.arrastre.as_ref(), cx)
        } else {
            div().flex_none().pr(px(6.0)).pb(px(6.0)).flex().child(boton).into_any_element()
        });
        // Mientras se arrastra un apartado solo quedan las cabeceras.
        if plegado || moviendo_apartado {
            lista = lista.child(div().h(px(10.0)).flex_none());
        } else {
            lista = lista.child(rejilla(&x, (nombre, indices), (columnas, lado), arrastrable, cx));
        }
    }
    div().relative().flex_1().min_h_0().child(d.medida.capa_viva()).child(lista)
}

/// Portadas de un apartado en filas de `columnas`; con `arrastrable`, cada
/// una se puede arrastrar dentro del apartado.
fn rejilla(
    x: &tarjeta_obra::Contexto,
    (nombre, indices): (&str, &[usize]),
    (columnas, lado): (usize, f32),
    arrastrable: bool,
    cx: &Context<PantallaBiblioteca>,
) -> Div {
    let mut rejilla = div().pt(px(6.0)).px(px(6.0)).pb(px(26.0)).flex().flex_col().gap(px(24.0));
    for (fila, desde) in indices.chunks(columnas).zip((0..).step_by(columnas)) {
        let tarjetas = fila.iter().enumerate().map(|(j, i)| {
            let obra = &x.v.obras[i];
            let tarjeta = tarjeta_obra::tarjeta(x, obra, (lado, lado / 0.66), cx);
            let sobre = x.sobre_de(&obra.id);
            if !arrastrable {
                return super::super::portadas::realzada(tarjeta, &format!("c-{}", obra.id), sobre);
            }
            let sitio = Sitio { grupo: nombre, indice: desde + j, tam: (lado, lado / 0.66) };
            arrastre::portada(tarjeta, obra, &sitio, (sobre, x.d.arrastre.as_ref()), cx)
        });
        rejilla = rejilla.child(div().flex().gap(px(20.0)).children(tarjetas));
    }
    rejilla
}

/// «Saga principal · 6» con la flecha; pliega o despliega el apartado.
fn cabecera_grupo(c: &Coleccion, nombre: &str, cuantas: usize, plegado: bool, cx: &Context<PantallaBiblioteca>) -> gpui_kit::Stateful<Div> {
    let tema = Tema::actual(cx);
    let clave = clave_grupo(c, nombre);
    let aviso = if plegado { format!("Desplegar {nombre}") } else { format!("Plegar {nombre}") };
    div()
        .id(SharedString::from(format!("coleccion-grupo-{nombre}")))
        .flex()
        .items_center()
        .pl(px(4.0))
        .pr(px(10.0))
        .py(px(4.0))
        .rounded(px(6.0))
        .cursor_pointer()
        .hover(|s| s.bg(tema.velo_raton()))
        .tooltip(globo::de(aviso))
        .child(Icono::new(if plegado { i::CHEVRON_RIGHT_ROUNDED } else { i::EXPAND_MORE_ROUNDED }, tema.texto_suave).tam(22.0))
        .child(div().w(px(4.0)))
        .child(Texto::new(format!("{nombre} · {cuantas}"), tema.texto_fuerte).tam(15.0).peso(800))
        .on_click(cx.listener(move |p, ev, _, cx| {
            if !arrastre::fue_arrastre(ev) {
                p.cambiar(cx, |e| e.poner_coleccion_oculta(&clave, !plegado));
            }
        }))
}

impl PantallaBiblioteca {
    pub(super) fn con_detalle(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Detalle)) {
        if let Some(d) = &mut self.colecciones.detalle {
            cambio(d);
        }
        cx.notify();
    }

    pub(super) fn terminar_seleccion(&mut self, cx: &mut Context<Self>) {
        self.con_detalle(cx, |d| {
            d.seleccionando = false;
            d.seleccion.clear();
        });
    }

    /// Quita una obra de la saga o la recupera; con menos de dos obras la
    /// colección desaparece, también de las fichas.
    pub(super) fn alternar_obra(&mut self, obra: &ElementoBiblioteca, cx: &mut Context<Self>) {
        let Some(detalle) = &self.colecciones.detalle else { return };
        let Some(c) = detalle.catalogo().por_id(&detalle.id).cloned() else { return };
        let fija = detalle.temporadas.is_none();
        let clave = clave_obra(&c, obra);
        let mut cerrar = false;
        self.cambiar(cx, |e| {
            let quitada = e.coleccion_oculta(&clave);
            e.poner_coleccion_oculta(&clave, !quitada);
            if fija && !catalogo().vigente(e, &c) {
                catalogo().disolver_sin_obras(e);
                cerrar = true;
            }
        });
        if cerrar {
            self.con_colecciones(cx, |c| c.detalle = None);
        }
    }

    /// `_estado`: añade o cambia el estado y, al completar algo que no era
    /// un tomo, pide la nota.
    pub(super) fn estado_obra_coleccion(
        &mut self,
        obra: &ElementoBiblioteca,
        (estado, valorar): (EstadoBiblioteca, bool),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let antes = obra_en_biblioteca(&self.datos.read(cx).espacio, obra).map(|i| i.estado);
        self.poner_estado_obras(std::slice::from_ref(obra), estado, cx);
        let preguntar = valorar && estado == EstadoBiblioteca::Completado && !es_tomo(obra) && antes != Some(EstadoBiblioteca::Completado);
        if preguntar {
            if let Some(id) = obra_en_biblioteca(&self.datos.read(cx).espacio, obra).map(|i| i.id.clone()) {
                self.valorar_si_falta(&id, window, cx);
            }
        }
    }
}
