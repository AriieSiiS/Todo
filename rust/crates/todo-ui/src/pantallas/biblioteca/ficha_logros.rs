//! Pestaña Logros de la ficha (`SteamGamePanel` con los datos guardados):
//! resumen, filtro, barra y rejilla de logros, con grupos de expansiones.

use std::collections::HashSet;
use std::rc::Rc;
use todo_ui_kit::imagen::nitida;

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, Entity, MouseButton, MouseDownEvent, ObjectFit, SharedString, WeakEntity, Window};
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

mod grupos;
mod tarjeta;

pub use grupos::capas;
use tarjeta::tarjeta;
pub(crate) use tarjeta::tarjeta_logro;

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
