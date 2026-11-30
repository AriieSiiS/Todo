//! Orden a mano dentro de la saga: las portadas se arrastran dentro de su
//! apartado y las cabeceras cambian el orden de los apartados
//! (`_portadaArrastrable` y `_cabeceraArrastrable`). Mientras se arrastra, la
//! saga se dibuja ya con el orden que quedaría; al soltar se guarda.

use gpui_kit::{div, prelude::*, px, AnyElement, ClickEvent, Context, Div, DragMoveEvent, SharedString, Stateful, Window};
use todo_aplicacion::biblioteca::colecciones::{self as col, clave_orden, clave_orden_apartados};
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::TipoBiblioteca;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, sombra, Tema};

use super::super::{comun, PantallaBiblioteca};
use super::catalogo;
use super::detalle::Vista;
use super::tarjeta_obra::VERDE_CLARO;

/// Lo que se está arrastrando y dónde quedaría.
#[derive(Clone, Debug)]
pub enum Arrastre {
    Portada { grupo: String, obra: String, destino: usize },
    Apartado { nombre: String, destino: usize },
}

/// Portada que viaja bajo el puntero: 1,04 veces su tamaño, radio 8 y
/// elevación 14.
#[derive(Clone)]
struct PortadaArrastrada {
    grupo: String,
    obra: String,
    portada: Option<String>,
    tipo: TipoBiblioteca,
    tam: (f32, f32),
}

impl Render for PortadaArrastrada {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (ancho, alto) = self.tam;
        div()
            .ml(px(-ancho * 0.02))
            .mt(px(-alto * 0.02))
            .w(px(ancho * 1.04))
            .h(px(alto * 1.04))
            .rounded(px(8.0))
            .shadow(sombra::elevacion_14())
            .child(comun::portada_de(self.portada.as_deref(), self.tipo, 44.0, 8.0))
    }
}

/// Cabecera que viaja bajo el puntero: «Apartado · 6» sobre el panel.
#[derive(Clone)]
struct ApartadoArrastrado {
    nombre: String,
    texto: SharedString,
}

impl Render for ApartadoArrastrado {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        // Ancho de sobra para que el texto quepa en una línea.
        div().w(px(800.0)).flex().child(
            div()
                .flex_none()
                .px(px(14.0))
                .py(px(8.0))
                .rounded(px(8.0))
                .bg(tema.panel)
                .shadow(sombra::elevacion_10())
                .child(Texto::new(self.texto.clone(), tema.texto_fuerte).tam(15.0).peso(800)),
        )
    }
}

impl Vista {
    /// Aplica a los apartados el orden que mostraría el arrastre.
    pub fn con_arrastre(mut self, arrastre: Option<&Arrastre>) -> Self {
        match arrastre {
            Some(Arrastre::Portada { grupo, obra, destino }) => {
                let obras = &self.obras;
                if let Some((_, lista)) = self.grupos.iter_mut().find(|(n, _)| n == grupo) {
                    if let Some(i) = lista.iter().copied().find(|i| obras[i].id == *obra) {
                        col::mover_a(lista, &i, *destino);
                    }
                }
            }
            Some(Arrastre::Apartado { nombre, destino }) => {
                if let Some(i) = self.grupos.iter().position(|(n, _)| n == nombre) {
                    let grupo = self.grupos.remove(i);
                    self.grupos.insert((*destino).min(self.grupos.len()), grupo);
                }
            }
            None => {}
        }
        self
    }
}

/// `_HuecoPortada`: el sitio de la portada arrastrada, con borde verde y la
/// imagen al 25 %.
fn hueco(obra: &ElementoBiblioteca, (ancho, alto): (f32, f32)) -> Div {
    let imagen = div().absolute().top(px(3.0)).left(px(3.0)).right(px(3.0)).bottom(px(3.0)).opacity(0.25).child(comun::portada_de(
        obra.portada.as_deref(),
        obra.tipo,
        44.0,
        6.0,
    ));
    let borde = div().absolute().inset_0().rounded(px(9.0)).border_2().border_color(argb(VERDE_CLARO));
    div().relative().flex_none().w(px(ancho)).h(px(alto)).child(imagen).child(borde)
}

/// Dónde está una portada: su apartado, su posición en él y su tamaño.
pub struct Sitio<'a> {
    pub grupo: &'a str,
    pub indice: usize,
    pub tam: (f32, f32),
}

/// Portada que se arrastra dentro de su apartado; las demás le hacen sitio.
pub fn portada(tarjeta: Stateful<Div>, obra: &ElementoBiblioteca, s: &Sitio, arrastre: Option<&Arrastre>, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let carga = PortadaArrastrada { grupo: s.grupo.to_owned(), obra: obra.id.clone(), portada: obra.portada.clone(), tipo: obra.tipo, tam: s.tam };
    let yo = cx.weak_entity();
    let tarjeta = tarjeta.on_drag(carga, move |carga, _, _, cx| {
        let a = Arrastre::Portada { grupo: carga.grupo.clone(), obra: carga.obra.clone(), destino: usize::MAX };
        let _ = yo.update(cx, |p, cx| p.empezar_arrastre(a, cx));
        cx.new(|_| carga.clone())
    });
    let arrastrada = matches!(arrastre, Some(Arrastre::Portada { obra: o, .. }) if *o == obra.id);
    let hijo = if arrastrada { hueco(obra, s.tam).into_any_element() } else { tarjeta.into_any_element() };
    let (grupo, aceptar, indice) = (s.grupo.to_owned(), s.grupo.to_owned(), s.indice);
    div()
        .id(SharedString::from(format!("coleccion-hueco-{}", obra.id)))
        .flex_none()
        .child(hijo)
        .can_drop(move |carga, _, _| carga.downcast_ref::<PortadaArrastrada>().is_some_and(|c| c.grupo == aceptar))
        .on_drag_move(cx.listener(move |p, ev: &DragMoveEvent<PortadaArrastrada>, _, cx| {
            if ev.bounds.contains(&ev.event.position) {
                p.mover_arrastre(&grupo, indice, cx);
            }
        }))
        .on_drop(cx.listener(|p, _: &PortadaArrastrada, _, cx| p.soltar_portada(cx)))
        .into_any_element()
}

/// Un clic que en realidad acabó un arrastre no pliega el apartado.
pub fn fue_arrastre(ev: &ClickEvent) -> bool {
    match ev {
        ClickEvent::Mouse(m) => (m.up.position - m.down.position).magnitude() > 2.0,
        _ => false,
    }
}

/// Cabecera de un apartado que se arrastra para cambiar su orden: con el
/// asa delante y al 35 % mientras se arrastra.
pub fn cabecera(
    boton: Stateful<Div>,
    (nombre, cuantas, posicion): (&str, usize, usize),
    arrastre: Option<&Arrastre>,
    cx: &Context<PantallaBiblioteca>,
) -> AnyElement {
    let tema = Tema::actual(cx);
    let carga = ApartadoArrastrado { nombre: nombre.to_owned(), texto: format!("{nombre} · {cuantas}").into() };
    let yo = cx.weak_entity();
    let arrastrado = matches!(arrastre, Some(Arrastre::Apartado { nombre: n, .. }) if n == nombre);
    let asa = div().pr(px(2.0)).child(Icono::new(i::DRAG_INDICATOR_ROUNDED, tema.texto_suave).tam(18.0));
    let grupo = nombre.to_owned();
    div()
        .id(SharedString::from(format!("coleccion-arrastrar-apartado-{nombre}")))
        .flex_none()
        .pr(px(6.0))
        .pb(px(6.0))
        .flex()
        .items_center()
        .when(arrastrado, |d| d.opacity(0.35))
        .child(asa)
        .child(boton)
        .on_drag(carga, move |carga, _, _, cx| {
            let a = Arrastre::Apartado { nombre: carga.nombre.clone(), destino: usize::MAX };
            let _ = yo.update(cx, |p, cx| p.empezar_arrastre(a, cx));
            cx.new(|_| carga.clone())
        })
        .on_drag_move(cx.listener(move |p, ev: &DragMoveEvent<ApartadoArrastrado>, _, cx| {
            if ev.bounds.contains(&ev.event.position) {
                p.mover_arrastre(&grupo, posicion, cx);
            }
        }))
        .on_drop(cx.listener(|p, _: &ApartadoArrastrado, _, cx| p.soltar_apartado(cx)))
        .into_any_element()
}

impl PantallaBiblioteca {
    /// Empieza en su sitio: el destino se fija con el primer movimiento.
    fn empezar_arrastre(&mut self, mut a: Arrastre, cx: &mut Context<Self>) {
        let Some(d) = &self.colecciones.detalle else { return };
        let Some(v) = Vista::new(d, &self.datos.read(cx).espacio) else { return };
        match &mut a {
            Arrastre::Portada { grupo, obra, destino } => {
                let lista = v.grupos.iter().find(|(n, _)| n == grupo).map(|(_, l)| l.as_slice()).unwrap_or_default();
                *destino = lista.iter().position(|i| v.obras[i].id == *obra).unwrap_or(0);
            }
            Arrastre::Apartado { nombre, destino } => *destino = v.grupos.iter().position(|(n, _)| n == nombre).unwrap_or(0),
        }
        self.con_detalle(cx, |d| d.arrastre = Some(a));
    }

    /// El puntero pasa sobre la portada `indice` del apartado `grupo` (o
    /// sobre la cabecera del apartado `indice`).
    fn mover_arrastre(&mut self, grupo: &str, indice: usize, cx: &mut Context<Self>) {
        let Some(d) = &mut self.colecciones.detalle else { return };
        let destino = match &mut d.arrastre {
            Some(Arrastre::Portada { grupo: g, destino, .. }) if g == grupo => destino,
            Some(Arrastre::Apartado { destino, .. }) => destino,
            _ => return,
        };
        if *destino != indice {
            *destino = indice;
            cx.notify();
        }
    }

    /// `_soltar`: guarda el orden que mostraba la vista previa.
    fn soltar_portada(&mut self, cx: &mut Context<Self>) {
        let Some(d) = &mut self.colecciones.detalle else { return };
        let Some(a @ Arrastre::Portada { .. }) = d.arrastre.take() else { return };
        let Arrastre::Portada { grupo, obra, .. } = &a else { return };
        let e = &self.datos.read(cx).espacio;
        let Some(v) = Vista::new(d, e).map(|v| v.con_arrastre(Some(&a))) else { return };
        let Some(g) = v.c.grupos.iter().find(|g| g.nombre == *grupo) else { return };
        let ids = |lista: &[usize]| -> Vec<String> { lista.iter().map(|i| catalogo().obras[*i].id.clone()).collect() };
        let vista = v.grupos.iter().find(|(n, _)| n == grupo).map(|(_, l)| ids(l)).unwrap_or_default();
        let orden = col::orden_tras_soltar(ids(&catalogo().obras_del_apartado(e, v.c, g)), &vista, obra);
        let clave = clave_orden(v.c, grupo);
        self.cambiar(cx, |e| e.poner_orden_coleccion(&clave, &orden));
    }

    /// `_soltarApartado`: los apartados que se ven en su orden nuevo y, al
    /// final, los ocultos por los filtros.
    fn soltar_apartado(&mut self, cx: &mut Context<Self>) {
        let Some(d) = &mut self.colecciones.detalle else { return };
        let Some(a @ Arrastre::Apartado { .. }) = d.arrastre.take() else { return };
        let Arrastre::Apartado { nombre, destino } = &a else { return };
        let e = &self.datos.read(cx).espacio;
        let Some(v) = Vista::new(d, e).map(|v| v.con_arrastre(Some(&a))) else { return };
        let visibles: Vec<String> = v.grupos.iter().map(|(n, _)| n.clone()).collect();
        let nombres = v.c.grupos.iter().map(|g| g.nombre.clone()).collect();
        let clave = clave_orden_apartados(v.c);
        let mut todos = col::segun_orden(nombres, e.orden_coleccion(&clave).as_deref(), Clone::clone);
        col::mover_a(&mut todos, nombre, *destino);
        let orden: Vec<String> = visibles.iter().cloned().chain(todos.into_iter().filter(|n| !visibles.contains(n))).collect();
        self.cambiar(cx, |e| e.poner_orden_coleccion(&clave, &orden));
    }
}
