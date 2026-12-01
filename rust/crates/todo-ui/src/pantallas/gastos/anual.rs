//! «Resumen anual» (`_AnnualExpenseView`): cuatro métricas y la tabla de
//! cada categoría por meses (`_AnnualCategoryTable`).

use gpui_kit::{div, prelude::*, px, Context, Div};
use todo_aplicacion::gastos::{compacto, compacto_o_guion, dinero, mes_corto, nombre_mes};
use todo_ui_kit::tema::argb;
use todo_ui_kit::{iconos as i, Tema};

use super::mensual::icono_categoria;
use super::piezas::{celda_categoria, metrica, panel, Celda};
use super::PantallaGastos;

const PESO_CATEGORIA: f32 = 2.2;
const PESO_TOTAL: f32 = 1.15;

pub(super) fn vista(p: &PantallaGastos, tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let r = p.espacio(cx).resumen_anio(p.anio);
    let metricas = div()
        .flex()
        .flex_wrap()
        .gap(px(12.0))
        .child(metrica("Total anual", dinero(r.total), tema))
        .child(metrica("Mes con más gasto", nombre_mes(r.mes_mayor), tema))
        .child(metrica("Mes con menos gasto", nombre_mes(r.mes_menor), tema))
        .child(metrica("Categoría mayor", r.mayor_categoria, tema));
    div().flex().flex_col().child(metricas).child(div().h(px(14.0))).child(tabla(p, tema, cx))
}

fn tabla(p: &PantallaGastos, tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let caja = div()
        .bg(tema.panel)
        .rounded(px(18.0))
        .border_1()
        .border_color(argb(0xFFE8_DCCB))
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(cabecera(p.mes))
        .children(filas(p, cx))
        .child(totales(p, cx));
    panel("Tabla anual por categoría", i::GRID_ON_ROUNDED, None, caja, tema)
}

fn cabecera(activo: u32) -> Div {
    let meses = (1..=12).map(|m| {
        let nombre = if m == activo { nombre_mes(m) } else { mes_corto(m) };
        Celda::new(nombre).alto(44.0).fuerte(true).resaltada(m == activo).tinta(argb(0xFF20_1D19)).dibujar(1.0)
    });
    div()
        .flex()
        .bg(argb(0xFFFF_D867))
        .child(Celda::new("Categoría").alto(44.0).fuerte(true).izquierda().dibujar(PESO_CATEGORIA))
        .children(meses)
        .child(Celda::new("Total").alto(44.0).fuerte(true).dibujar(PESO_TOTAL))
}

/// Una fila por categoría: las inactivas en crema.
fn filas(p: &PantallaGastos, cx: &Context<PantallaGastos>) -> Vec<Div> {
    let e = p.espacio(cx);
    e.estado
        .categorias_gasto
        .iter()
        .enumerate()
        .map(|(n, c)| {
            let fondo = match (c.activa, n % 2) {
                (false, _) => argb(0xFFF0_E9DE),
                (true, 0) => argb(0xFFF4_F1FA),
                _ => argb(0xFFEE_EAF6),
            };
            let meses = (1..=12).map(|m| {
                let valor = e.total_categoria(&c.id, p.anio, Some(m));
                let tinta = if valor == 0.0 { argb(0xFF9A_9287) } else { argb(0xFF20_1D19) };
                Celda::new(compacto_o_guion(valor)).resaltada(m == p.mes).fuerte(m == p.mes).tinta(tinta).dibujar(1.0)
            });
            div()
                .flex()
                .bg(fondo)
                .border_b_1()
                .border_color(argb(0xFFE2_D8CA))
                .child(celda_categoria(icono_categoria(Some(c), 18.0).0, &c.nombre, PESO_CATEGORIA))
                .children(meses)
                .child(Celda::new(compacto(e.total_categoria(&c.id, p.anio, None))).fuerte(true).dibujar(PESO_TOTAL))
        })
        .collect()
}

fn totales(p: &PantallaGastos, cx: &Context<PantallaGastos>) -> Div {
    let e = p.espacio(cx);
    let meses = (1..=12).map(|m| {
        let valor = e.total_mes(p.anio, m);
        let tinta = if valor == 0.0 { argb(0xFF8F_6F72) } else { argb(0xFF20_1D19) };
        Celda::new(compacto_o_guion(valor)).alto(48.0).resaltada(m == p.mes).fuerte(true).tinta(tinta).dibujar(1.0)
    });
    div()
        .flex()
        .bg(argb(0xFFF1_C1C4))
        .child(Celda::new("Total").alto(48.0).fuerte(true).izquierda().dibujar(PESO_CATEGORIA))
        .children(meses)
        .child(Celda::new(compacto(e.total_anio(p.anio))).alto(48.0).fuerte(true).dibujar(PESO_TOTAL))
}
