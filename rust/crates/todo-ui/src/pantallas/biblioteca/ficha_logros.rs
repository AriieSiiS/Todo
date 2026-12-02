//! Pestaña Logros de la ficha (`SteamGamePanel` con los datos guardados):
//! resumen, filtro, barra y rejilla de logros, con grupos de expansiones.

use std::collections::HashSet;
use std::rc::Rc;
use todo_ui_kit::imagen::nitida;

use gpui_kit::{
    div, prelude::*, px, AnyElement, App, AppContext, Context, Div, Entity, MouseButton, MouseDownEvent, ObjectFit, SharedString, WeakEntity, Window,
};
use todo_almacen::steam::{self, Logro, Logros};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::menu::{Ancla, Menu, Opcion};
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::ficha_ui::{superficie, PRIORIDAD};
use super::PantallaBiblioteca;

const BASE: &str = "Juego base";
const VERDE: u32 = 0xFF60_7A4D;
const FILTROS: [(char, &str); 3] = [(i::APPS_ROUNDED, "Todos"), (i::EMOJI_EVENTS_OUTLINED, "Desbloqueados"), (i::LOCK_OUTLINE, "Pendientes")];

/// Logros guardados del juego de la ficha y lo que se está viendo.
#[derive(Default)]
pub struct EstadoLogros {
    datos: Option<Logros>,
    grupos: Vec<(String, Vec<String>)>,
    filtro: usize,
    plegados: HashSet<String>,
    /// Menú del botón derecho sobre un logro.
    menu: Option<(String, Ancla)>,
    /// «Nuevo grupo de logros» para ese logro.
    nuevo: Option<(String, Entity<Campo>)>,
    /// Se están pidiendo a Steam.
    pub actualizando: bool,
}

impl EstadoLogros {
    pub fn cargar(enlace: Option<&str>) -> Self {
        let datos = enlace.and_then(steam::logros_de);
        let grupos = datos.as_ref().map_or(Vec::new(), |d| steam::grupos(d.app));
        Self { datos, grupos, ..Self::default() }
    }

    fn grupo_de(&self, logro: &Logro) -> &str {
        self.grupos.iter().find(|(_, ids)| ids.contains(&logro.id)).map_or(BASE, |(n, _)| n.as_str())
    }

    fn nombres(&self) -> Vec<String> {
        std::iter::once(BASE.to_owned()).chain(self.grupos.iter().map(|(n, _)| n.clone())).collect()
    }
}

/// `_compare`: desbloqueados del más reciente al más antiguo; después los
/// pendientes, de los más comunes a los más raros.
pub(crate) fn ordenar(lista: &mut [&Logro]) {
    lista.sort_by(|a, b| {
        let (sa, sb) = (a.desbloqueado == Some(true), b.desbloqueado == Some(true));
        if sa != sb {
            return sb.cmp(&sa);
        }
        if sa {
            return b.momento.cmp(&a.momento);
        }
        b.rareza.unwrap_or(-1.0).total_cmp(&a.rareza.unwrap_or(-1.0))
    });
}

pub(crate) fn decimal(valor: f64) -> String {
    format!("{valor:.1}").replace('.', ",")
}

pub fn panel(estado: &EstadoLogros, ancho: f32, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let tema = Tema::actual(cx);
    let Some(datos) = &estado.datos else {
        let texto = Texto::cuerpo("Este juego aún no tiene logros guardados.", tema.texto_suave);
        let actualizar = super::steam::boton_actualizar("actualizar-logros-ficha", super::steam::ICONO_FICHA, estado.actualizando, &tema, cx);
        return div().size_full().flex().flex_col().gap(px(8.0)).items_center().justify_center().child(texto).child(actualizar).into_any_element();
    };
    let mut visibles: Vec<&Logro> = datos
        .lista
        .iter()
        .filter(|l| match estado.filtro {
            1 => l.desbloqueado == Some(true),
            2 => l.desbloqueado != Some(true),
            _ => true,
        })
        .collect();
    ordenar(&mut visibles);
    let cuerpo: AnyElement = if datos.total == 0 {
        centrado("Este juego no tiene logros en Steam.", &tema)
    } else if visibles.is_empty() {
        centrado("No hay logros en esta lista.", &tema)
    } else {
        lista(estado, &visibles, ancho, &tema, cx).into_any_element()
    };
    let barra = barra_logros(datos, &tema);
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(resumen(estado, datos, &tema, cx))
        .child(div().h(px(10.0)).flex_none())
        .child(barra)
        .child(div().h(px(14.0)).flex_none())
        .child(div().flex_1().min_h_0().child(cuerpo))
        .into_any_element()
}

/// `LinearProgressIndicator` de 8 con lo desbloqueado.
pub(crate) fn barra_logros(datos: &Logros, tema: &Tema) -> Div {
    let fraccion = if datos.total == 0 { 0.0 } else { datos.desbloqueados as f32 / datos.total as f32 };
    div()
        .h(px(8.0))
        .flex_none()
        .rounded(px(6.0))
        .overflow_hidden()
        .bg(tema.m3_contenedor_maximo)
        .child(div().h_full().w(gpui_kit::relative(fraccion.clamp(0.0, 1.0))).bg(tema.m3_primario))
}

fn centrado(texto: &'static str, tema: &Tema) -> AnyElement {
    div().size_full().flex().items_center().justify_center().child(Texto::cuerpo(texto, tema.texto_fuerte)).into_any_element()
}

/// «12 de 40 logros», el porcentaje, el filtro y actualizar.
fn resumen(estado: &EstadoLogros, datos: &Logros, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let cifras = div()
        .flex()
        .items_baseline()
        .child(Texto::new(datos.desbloqueados.to_string(), tema.texto_fuerte).tam(26.0).peso(800))
        .child(Texto::new(format!(" de {} logros", datos.total), tema.texto_fuerte).tam(16.0).peso(600));
    let detalle = datos.porcentaje.map_or(String::new(), |p| format!("{} % completado", decimal(p)));
    let textos = div().flex_1().min_w_0().flex().flex_col().child(cifras).child(div().h(px(2.0))).child(Texto::new(detalle, tema.m3_variante).tam(13.0));
    let actualizar = super::steam::boton_actualizar("actualizar-logros-ficha", super::steam::ICONO_FICHA, estado.actualizando, tema, cx);
    div().flex().items_center().child(textos).child(div().w(px(12.0))).child(filtros(estado.filtro, tema, cx)).child(actualizar)
}

/// `_FilterTabs`: Todos, Desbloqueados y Pendientes.
fn filtros(elegido: usize, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let botones = FILTROS.iter().enumerate().map(|(n, (icono, texto))| {
        let color = if n == elegido { tema.acento } else { tema.texto_suave };
        div()
            .id(SharedString::from(format!("filtro-logros-{n}")))
            .h_full()
            .px(px(16.0))
            .flex()
            .items_center()
            .rounded(px(7.0))
            .when(n == elegido, |d| d.bg(superficie(tema)))
            .cursor_pointer()
            .child(Icono::new(*icono, color).tam(16.0))
            .child(div().w(px(6.0)))
            .child(Texto::new(*texto, color).tam(13.0).peso(700).una_linea())
            .on_click(cx.listener(move |p, _, _, cx| p.con_logros(cx, |l| l.filtro = n)))
    });
    div().h(px(44.0)).p(px(4.0)).flex().rounded(px(10.0)).bg(con_alfa(tema.acento, 0.06)).children(botones)
}

/// Rejilla (`maxCrossAxisExtent` 480, filas de 112 y 10 de hueco); con
/// grupos, cada uno con su cabecera plegable.
fn lista(estado: &EstadoLogros, visibles: &[&Logro], ancho: f32, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let columnas = ((ancho / 490.0).ceil() as usize).max(1);
    let mut contenido = div().flex().flex_col();
    if estado.grupos.is_empty() {
        contenido = contenido.child(rejilla(visibles, columnas, tema, cx));
    } else {
        let todos = estado.datos.as_ref().map_or(&[][..], |d| d.lista.as_slice());
        for nombre in estado.nombres() {
            let del_grupo: Vec<&Logro> = visibles.iter().copied().filter(|l| estado.grupo_de(l) == nombre).collect();
            if del_grupo.is_empty() {
                continue;
            }
            let miembros: Vec<&Logro> = todos.iter().filter(|l| estado.grupo_de(l) == nombre).collect();
            let abierto = !estado.plegados.contains(&nombre);
            contenido = contenido.child(cabecera_grupo(&nombre, &miembros, abierto, tema, cx));
            if abierto {
                contenido = contenido.child(div().pt(px(6.0)).child(rejilla(&del_grupo, columnas, tema, cx)));
            }
            contenido = contenido.child(div().h(px(12.0)));
        }
    }
    div().id("lista-logros").size_full().overflow_y_scroll().child(contenido)
}

fn rejilla(logros: &[&Logro], columnas: usize, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let mut filas = div().flex().flex_col().gap(px(10.0));
    for trozo in logros.chunks(columnas) {
        let mut fila = div().flex().gap(px(10.0));
        for n in 0..columnas {
            let celda = div().flex_1().min_w_0();
            fila = fila.child(match trozo.get(n) {
                Some(l) => celda.child(tarjeta(l, tema, cx)),
                None => celda,
            });
        }
        filas = filas.child(fila);
    }
    filas
}

fn cabecera_grupo(nombre: &str, miembros: &[&Logro], abierto: bool, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let hechos = miembros.iter().filter(|l| l.desbloqueado == Some(true)).count();
    let fraccion = if miembros.is_empty() { 0.0 } else { hechos as f32 / miembros.len() as f32 };
    let barra = div()
        .flex_1()
        .h(px(5.0))
        .rounded(px(4.0))
        .overflow_hidden()
        .bg(tema.m3_contenedor_maximo)
        .child(div().h_full().w(gpui_kit::relative(fraccion)).bg(tema.m3_primario));
    let clave = nombre.to_owned();
    div()
        .id(SharedString::from(format!("grupo-logros-{nombre}")))
        .py(px(6.0))
        .flex()
        .items_center()
        .rounded(px(8.0))
        .cursor_pointer()
        .hover(|s| s.bg(tema.velo_raton()))
        .child(Icono::new(if abierto { i::EXPAND_MORE_ROUNDED } else { i::CHEVRON_RIGHT_ROUNDED }, tema.m3_variante))
        .child(div().w(px(4.0)))
        .child(Texto::new(nombre.to_owned(), tema.texto_fuerte).tam(16.0).peso(800))
        .child(div().w(px(10.0)))
        .child(Texto::new(format!("{hechos} de {}", miembros.len()), tema.m3_variante).tam(13.0))
        .child(div().w(px(12.0)))
        .child(barra)
        .on_click(cx.listener(move |p, _, _, cx| {
            let clave = clave.clone();
            p.con_logros(cx, move |l| {
                if !l.plegados.remove(&clave) {
                    l.plegados.insert(clave);
                }
            });
        }))
}

/// Icono del logro (gris si falta) a 64 de lado.
fn icono_logro(l: &Logro, hecho: bool, tema: &Tema) -> Div {
    let reserva = {
        let tema = *tema;
        move || {
            div().size_full().bg(tema.m3_contenedor_maximo).flex().items_center().justify_center().child(Icono::new(i::EMOJI_EVENTS_OUTLINED, tema.m3_variante))
        }
    };
    let imagen: AnyElement = match &l.icono {
        Some(r) => nitida(r.clone()).object_fit(ObjectFit::Cover).with_fallback(move || reserva().into_any_element()).into_any_element(),
        None => div()
            .size_full()
            .bg(tema.m3_contenedor_maximo)
            .flex()
            .items_center()
            .justify_center()
            .child(Icono::new(if hecho { i::EMOJI_EVENTS } else { i::LOCK_OUTLINE }, tema.m3_variante))
            .into_any_element(),
    };
    div().size(px(64.0)).flex_none().rounded(px(8.0)).overflow_hidden().opacity(if hecho { 1.0 } else { 0.6 }).child(imagen)
}

/// Nombre, descripción (dos líneas) y pie.
fn textos_logro(l: &Logro, hecho: bool, tema: &Tema) -> Div {
    let descripcion = if !l.descripcion.is_empty() {
        l.descripcion.clone()
    } else if l.oculto {
        "Logro oculto".to_owned()
    } else {
        "Sin descripción".to_owned()
    };
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .child(Texto::new(l.nombre.clone(), tema.texto_fuerte).tam(14.5).peso(700).una_linea())
        .child(div().h(px(2.0)))
        .child(div().flex_1().min_h_0().child(Texto::new(descripcion, tema.m3_variante).tam(12.5).max_lineas(2)))
        .child(Texto::new(pie(l), if hecho { argb(VERDE) } else { tema.m3_variante }).tam(11.0).peso(600).una_linea())
}

/// `_AchievementTile` con el menú del botón derecho (grupos).
fn tarjeta(l: &Logro, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> impl IntoElement {
    let id = l.id.clone();
    tarjeta_logro(l, tema).on_mouse_down(
        MouseButton::Right,
        cx.listener(move |p, ev: &MouseDownEvent, _, cx| {
            let menu = (id.clone(), Ancla::Raton(ev.position));
            p.con_logros(cx, move |l| l.menu = Some(menu));
        }),
    )
}

/// `_AchievementTile`.
pub(crate) fn tarjeta_logro(l: &Logro, tema: &Tema) -> Div {
    let hecho = l.desbloqueado == Some(true);
    let verde = argb(VERDE);
    let (icono, textos) = (icono_logro(l, hecho, tema), textos_logro(l, hecho, tema));
    let borde = if hecho { borde_de_color(verde, 12.0).border(px(1.6)) } else { borde_de_color(tema.m3_divisor, 12.0) };
    div()
        .relative()
        .h(px(112.0))
        .p(px(10.0))
        .flex()
        .items_center()
        .rounded(px(12.0))
        .bg(superficie(tema))
        .child(borde)
        .child(icono)
        .child(div().w(px(12.0)).flex_none())
        .child(textos)
}

/// Fecha, «Estado no disponible» y rareza.
fn pie(l: &Logro) -> String {
    let mut partes = Vec::new();
    if l.desbloqueado == Some(true) && l.momento > 0 {
        if let Some(fecha) = chrono::DateTime::from_timestamp(l.momento, 0) {
            let local = fecha.with_timezone(&chrono::Local);
            partes.push(local.format("%-d/%-m/%Y").to_string());
        }
    } else if l.desbloqueado.is_none() {
        partes.push("Estado no disponible".to_owned());
    }
    partes.extend(l.rareza.map(|r| format!("{} %", decimal(r))));
    partes.join("  ·  ")
}

impl PantallaBiblioteca {
    fn con_logros(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut EstadoLogros)) {
        if let Some(f) = &mut self.ficha {
            cambio(&mut f.logros);
        }
        cx.notify();
    }

    /// `_assignMenu`: mueve el logro a otro grupo y lo guarda.
    fn mover_logro(&mut self, logro: &str, grupo: &str, cx: &mut Context<Self>) {
        let Some(f) = &mut self.ficha else { return };
        let l = &mut f.logros;
        let Some(app) = l.datos.as_ref().map(|d| d.app) else { return };
        for (_, ids) in &mut l.grupos {
            ids.retain(|i| i != logro);
        }
        if grupo != BASE {
            match l.grupos.iter_mut().find(|(n, _)| n == grupo) {
                Some((_, ids)) => ids.push(logro.to_owned()),
                None => l.grupos.push((grupo.to_owned(), vec![logro.to_owned()])),
            }
        }
        l.grupos.retain(|(_, ids)| !ids.is_empty());
        let guardado = steam::guardar_grupos(app, &l.grupos);
        cx.notify();
        if guardado.is_err() {
            self.avisar("No se pudieron guardar los grupos de logros.", cx);
        }
    }

    fn pedir_grupo_nuevo(&mut self, logro: String, window: &mut Window, cx: &mut Context<Self>) {
        let estilo = Estilo::campo(&Tema::actual(cx));
        let campo = cx.new(|cx| Campo::new("", estilo, window, cx).etiqueta("Nombre de la expansión"));
        cx.subscribe(&campo, |p, _, ev: &EventoCampo, cx| {
            if *ev == EventoCampo::Enviar {
                p.crear_grupo(cx);
            }
            cx.notify();
        })
        .detach();
        campo.update(cx, |c, cx| c.enfocar(window, cx));
        self.con_logros(cx, |l| l.nuevo = Some((logro, campo)));
    }

    fn crear_grupo(&mut self, cx: &mut Context<Self>) {
        let Some((logro, campo)) = self.ficha.as_mut().and_then(|f| f.logros.nuevo.take()) else { return };
        let nombre = campo.read(cx).texto().trim().to_owned();
        if !nombre.is_empty() {
            self.mover_logro(&logro, &nombre, cx);
        }
        cx.notify();
    }
}

/// Menú del botón derecho: mover el logro a un grupo o crear uno.
fn menu_grupos(estado: &EstadoLogros, id: &str, ancla: Ancla, yo: &WeakEntity<PantallaBiblioteca>) -> AnyElement {
    let id = id.to_owned();
    let yo = yo.clone();
    let actual = estado.datos.as_ref().and_then(|d| d.lista.iter().find(|l| l.id == id)).map_or(BASE, |l| estado.grupo_de(l)).to_owned();
    let mut opciones: Vec<Opcion> = estado
        .nombres()
        .into_iter()
        .map(|nombre| {
            let (yo, id, marcada) = (yo.clone(), id.clone(), nombre == actual);
            Opcion::new(nombre.clone(), move |_, cx| {
                let _ = yo.update(cx, |p, cx| {
                    p.con_logros(cx, |l| l.menu = None);
                    if !marcada {
                        p.mover_logro(&id, &nombre, cx);
                    }
                });
            })
            .marcada(marcada)
        })
        .collect();
    let (yo_nuevo, id_nuevo) = (yo.clone(), id.clone());
    opciones.push(
        Opcion::new("Nuevo grupo…", move |window, cx| {
            let _ = yo_nuevo.update(cx, |p, cx| {
                p.con_logros(cx, |l| l.menu = None);
                p.pedir_grupo_nuevo(id_nuevo.clone(), window, cx);
            });
        })
        .con_separador(),
    );
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| p.con_logros(cx, |l| l.menu = None));
    };
    Menu::new(opciones, ancla, cerrar).sobre(PRIORIDAD + 2).into_any_element()
}

/// «Nuevo grupo de logros» con su campo.
fn dialogo_nuevo(campo: &Entity<Campo>, window: &Window, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let yo = cx.weak_entity();
    let tema = Tema::actual(cx);
    let cerrar: dialogo::Accion = {
        let yo = yo.clone();
        Rc::new(move |_, cx| {
            let _ = yo.update(cx, |p, cx| p.con_logros(cx, |l| l.nuevo = None));
        })
    };
    let cancelar = {
        let cerrar = cerrar.clone();
        boton::texto("cancelar-grupo", "Cancelar", &tema).on_click(move |_, w, cx| cerrar(w, cx))
    };
    let crear = boton::relleno("crear-grupo", &tema).child(boton::etiqueta("Crear", tema.m3_sobre_primario)).on_click(move |_, _, cx| {
        let _ = yo.update(cx, |p, cx| p.crear_grupo(cx));
    });
    let contenido = marco::con_etiqueta(&tema, campo, None, window, cx);
    Dialogo::new("Nuevo grupo de logros", contenido, move |w, cx| cerrar(w, cx)).accion(cancelar).accion(crear).prioridad(PRIORIDAD + 2).into_any_element()
}

/// El menú de grupos y el diálogo de un grupo nuevo.
pub fn capas(estado: &EstadoLogros, window: &Window, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let yo = cx.weak_entity();
    let mut capas: Vec<AnyElement> = estado.menu.iter().map(|(id, ancla)| menu_grupos(estado, id, *ancla, &yo)).collect();
    capas.extend(estado.nuevo.iter().map(|(_, campo)| dialogo_nuevo(campo, window, cx)));
    capas
}
