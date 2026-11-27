//! Una maleta abierta: cabecera, «Disponibles», «En la maleta» y
//! «Descartadas», la búsqueda, las categorías y la rejilla.

use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Div, Entity, Window};
use todo_aplicacion::busqueda::normalizar;
use todo_aplicacion::ropa::{categorias_de, coincide, ordenar};
use todo_dominio::ropa::{Maleta, Prenda};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, pastilla, Tema};

use super::{Maletas, Vista};
use crate::datos::Datos;
use crate::pantallas::ropa::armario::aviso_vacio;
use crate::pantallas::ropa::rejilla::{boton_tonal, rejilla, ConPrendas};

/// `Icons.radio_button_unchecked_rounded`.
const SIN_MARCAR: char = todo_ui_kit::iconos::RADIO_BUTTON_UNCHECKED_ROUNDED;

impl Maletas {
    fn actual<'a>(&self, cx: &'a App) -> Option<&'a Maleta> {
        self.elegida.as_deref().and_then(|id| self.datos.read(cx).espacio.maleta(id))
    }

    /// Prendas activas del grupo que se ve (en el orden del armario).
    fn grupo<'a>(&self, cx: &'a App) -> Vec<&'a Prenda> {
        let Some(m) = self.actual(cx) else { return Vec::new() };
        let vista = self.vista;
        self.datos
            .read(cx)
            .espacio
            .prendas_activas()
            .filter(|p| match vista {
                Vista::Disponibles => !m.incluye(&p.id) && !m.descartadas.contains(&p.id),
                Vista::EnLaMaleta => m.incluye(&p.id),
                Vista::Descartadas => m.descartadas.contains(&p.id),
            })
            .collect()
    }

    fn cuenta(&self, vista: Vista, cx: &App) -> usize {
        let Some(m) = self.actual(cx) else { return 0 };
        self.datos
            .read(cx)
            .espacio
            .prendas_activas()
            .filter(|p| match vista {
                Vista::Disponibles => !m.incluye(&p.id) && !m.descartadas.contains(&p.id),
                Vista::EnLaMaleta => m.incluye(&p.id),
                Vista::Descartadas => m.descartadas.contains(&p.id),
            })
            .count()
    }

    fn con_maleta(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut todo_aplicacion::Espacio, &str)) {
        let Some(id) = self.elegida.clone() else { return };
        self.cambiar(cx, |e| cambio(e, &id));
    }
}

impl ConPrendas for Maletas {
    fn datos(&self) -> &Entity<Datos> {
        &self.datos
    }

    fn visibles(&self, cx: &App) -> Vec<String> {
        let consulta = normalizar(self.busqueda.read(cx).texto().trim());
        let mut lista: Vec<&Prenda> =
            self.grupo(cx).into_iter().filter(|p| self.categoria.as_ref().is_none_or(|c| *c == p.categoria)).filter(|p| coincide(p, &consulta)).collect();
        ordenar(&mut lista);
        lista.into_iter().map(|p| p.id.clone()).collect()
    }

    fn medida(&self) -> &Medida {
        &self.medida
    }

    /// Los botones de cada grupo (`actionsForItem`).
    fn accion(&self, prenda: &Prenda, tema: &Tema, cx: &Context<Self>) -> AnyElement {
        let id = prenda.id.clone();
        let boton = |nombre: &str, icono: char, cambio: fn(&mut todo_aplicacion::Espacio, &str, &str)| {
            let id = id.clone();
            boton_tonal(format!("{nombre}-{id}"), icono, tema).on_click(cx.listener(move |m, _, _, cx| {
                cx.stop_propagation();
                let id = id.clone();
                m.con_maleta(cx, |e, maleta| cambio(e, maleta, &id));
            }))
        };
        let fila = div().flex().gap(px(4.0));
        let fila = match self.vista {
            Vista::Disponibles => {
                fila.child(boton("anadir", i::LUGGAGE_ROUNDED, |e, m, p| e.anadir_a_maleta(m, p)))
                    .child(boton("descartar", i::CLOSE_ROUNDED, |e, m, p| e.descartar_de_maleta(m, p)))
            }
            Vista::EnLaMaleta => {
                let preparada = self.actual(cx).and_then(|m| m.prendas.iter().find(|e| e.prenda == prenda.id)).is_some_and(|e| e.preparada);
                let icono = if preparada { i::CHECK_CIRCLE_ROUNDED } else { SIN_MARCAR };
                fila.child(boton("preparada", icono, |e, m, p| e.alternar_preparada(m, p))).child(boton(
                    "quitar",
                    i::REMOVE_CIRCLE_OUTLINE_ROUNDED,
                    |e, m, p| e.quitar_de_maleta(m, p),
                ))
            }
            Vista::Descartadas => fila.child(boton("recuperar", i::UNDO_ROUNDED, |e, m, p| e.recuperar_en_maleta(m, p))),
        };
        fila.into_any_element()
    }

    /// En Flutter pulsar la tarjeta abre la ficha; aquí no hay ficha en la
    /// pestaña, así que no hace nada.
    fn al_pulsar(&mut self, _: &str, _: &mut Window, _: &mut Context<Self>) {}
}

pub(super) fn vista(m: &mut Maletas, tema: &Tema, window: &mut Window, cx: &mut Context<Maletas>) -> AnyElement {
    let Some(maleta) = m.actual(cx).cloned() else { return div().into_any_element() };
    let cuerpo = if m.visibles(cx).is_empty() {
        vacio(m, tema, cx).into_any_element()
    } else {
        let desplazamiento = m.desplazamiento.clone();
        rejilla(m, "rejilla-maleta", &desplazamiento, window, cx).into_any_element()
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(cabecera(&maleta, tema, cx))
        .child(div().h(px(12.0)).flex_none())
        .child(grupos(m, tema, cx))
        .child(div().h(px(10.0)).flex_none())
        .child(div().flex_none().child(marco::con_etiqueta(tema, &m.busqueda, Some(i::SEARCH_ROUNDED), window, cx)))
        .child(div().h(px(10.0)).flex_none())
        .child(categorias(m, tema, cx))
        .child(div().h(px(10.0)).flex_none())
        .child(div().flex_1().min_h_0().child(cuerpo))
        .into_any_element()
}

/// Volver, nombre y cuántas hay preparadas, «Añadir conjunto» y duplicar.
fn cabecera(maleta: &Maleta, tema: &Tema, cx: &Context<Maletas>) -> Div {
    let volver = boton::de_icono("volver-maletas", i::ARROW_BACK_ROUNDED, tema.m3_variante).on_click(cx.listener(|m, _, _, cx| m.elegir(None, cx)));
    let textos = div()
        .flex_1()
        .flex()
        .flex_col()
        .child(Texto::titulo_grande(maleta.nombre.clone(), tema.m3_sobre_menu))
        .child(Texto::cuerpo(format!("{} de {} prendas preparadas", maleta.preparadas(), maleta.prendas.len()), tema.texto_suave));
    let conjunto = boton::secundario_cabecera("anadir-conjunto-maleta", i::STYLE_OUTLINED, "Añadir conjunto", tema)
        .on_click(cx.listener(|m, _, _, cx| m.abrir_anadir_conjunto(cx)));
    let id = maleta.id.clone();
    let duplicar =
        boton::de_icono("duplicar-maleta", i::COPY_OUTLINED, tema.m3_variante).on_click(cx.listener(move |m, _, window, cx| m.abrir_duplicar(&id, window, cx)));
    div().flex().items_center().child(volver).child(div().w(px(4.0))).child(textos).child(conjunto).child(duplicar)
}

fn grupos(m: &Maletas, tema: &Tema, cx: &Context<Maletas>) -> Div {
    let pildora = |vista: Vista, texto: &str| {
        let etiqueta = format!("{texto} ({})", m.cuenta(vista, cx));
        pastilla::filtro(format!("vista-{texto}"), etiqueta, None, m.vista == vista, tema).on_click(cx.listener(move |m, _, _, cx| {
            m.vista = vista;
            m.categoria = None;
            cx.notify();
        }))
    };
    div()
        .flex()
        .flex_wrap()
        .gap(px(8.0))
        .child(pildora(Vista::Disponibles, "Disponibles"))
        .child(pildora(Vista::EnLaMaleta, "En la maleta"))
        .child(pildora(Vista::Descartadas, "Descartadas"))
}

fn categorias(m: &Maletas, tema: &Tema, cx: &Context<Maletas>) -> impl IntoElement {
    let grupo = m.grupo(cx);
    let todo = pastilla::filtro("maleta-todo", format!("Todo ({})", grupo.len()), None, m.categoria.is_none(), tema).on_click(cx.listener(|m, _, _, cx| {
        m.categoria = None;
        cx.notify();
    }));
    let resto = categorias_de(grupo.iter().copied()).into_iter().map(|c| {
        let n = grupo.iter().filter(|p| p.categoria == c).count();
        let valor = c.clone();
        pastilla::filtro(format!("maleta-{c}"), format!("{c} ({n})"), None, m.categoria.as_deref() == Some(c.as_str()), tema).on_click(cx.listener(
            move |m, _, _, cx| {
                m.categoria = Some(valor.clone());
                cx.notify();
            },
        ))
    });
    div().id("categorias-maleta").h(px(40.0)).flex_none().flex().items_center().gap(px(7.0)).overflow_x_scroll().child(todo).children(resto)
}

fn vacio(m: &Maletas, tema: &Tema, cx: &App) -> Div {
    let filtrando = !m.busqueda.read(cx).texto().trim().is_empty() || m.categoria.is_some();
    let icono = if m.vista == Vista::EnLaMaleta { i::LUGGAGE_OUTLINED } else { i::SEARCH_OFF_ROUNDED };
    if filtrando {
        return aviso_vacio(icono, "No hay prendas con estos filtros", "Prueba otra categoría o cambia la búsqueda.", tema);
    }
    match m.vista {
        Vista::Disponibles => {
            aviso_vacio(icono, "No quedan prendas disponibles", "Puedes recuperar prendas desde Descartadas o quitar alguna de la maleta.", tema)
        }
        Vista::EnLaMaleta => aviso_vacio(icono, "La maleta está vacía", "Añade prendas desde Disponibles.", tema),
        Vista::Descartadas => aviso_vacio(icono, "No hay prendas descartadas", "Descarta prendas desde Disponibles para ocultarlas de este viaje.", tema),
    }
}
