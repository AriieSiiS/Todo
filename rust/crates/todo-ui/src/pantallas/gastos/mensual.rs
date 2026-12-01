//! «Vista mensual» (`_MonthlyExpenseView`): gasto por categoría, balance con
//! el mes anterior e historial; y la columna lateral con el resumen, los
//! últimos movimientos, los filtros y la exportación.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, Window};
use todo_aplicacion::gastos::{compacto, compacto_con_signo, dinero, dinero_con_signo, fecha_corta, mes_anterior, nombre_mes};
use todo_dominio::gastos::{CategoriaGasto, Gasto};
use todo_ui_kit::desplegable::{self, Opcion};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::interruptor::interruptor;
use todo_ui_kit::lista::Fila;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, marco, Tema};

use super::piezas::{self, caja_fila, celda_categoria, circulo, panel, Celda, VERDE};
use super::{MenuGastos, PantallaGastos};

/// Icono de una categoría en su color, o el recibo verde si no existe.
pub(super) fn icono_categoria(c: Option<&CategoriaGasto>, tam: f32) -> (Icono, gpui_kit::Rgba) {
    match c {
        Some(c) => (Icono::guardado(c.icono, i::LABEL_ROUNDED, argb(c.color)).tam(tam), argb(c.color)),
        None => (Icono::new(i::RECEIPT_LONG_ROUNDED, VERDE).tam(tam), VERDE),
    }
}

pub(super) fn vista(p: &PantallaGastos, tema: &Tema, cx: &mut Context<PantallaGastos>) -> Div {
    div()
        .flex()
        .flex_col()
        .child(por_categoria(p, tema, cx))
        .child(div().h(px(14.0)))
        .child(balance(p, tema, cx))
        .child(div().h(px(14.0)))
        .child(historial(p, tema, cx))
}

/// `_MonthlyCategorySpendCard`.
fn por_categoria(p: &PantallaGastos, tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let e = p.espacio(cx);
    let filas = e.estado.categorias_gasto.iter().map(|c| {
        let gastado = e.total_categoria(&c.id, p.anio, Some(p.mes));
        let (icono, color) = icono_categoria(Some(c), 18.0);
        let nota = if gastado == 0.0 { "Sin gastos registrados este mes" } else { "Gasto registrado este mes" };
        let textos = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(Texto::cuerpo(c.nombre.clone(), tema.texto_fuerte).peso(800))
            .child(div().h(px(2.0)))
            .child(Texto::cuerpo(nota, tema.texto_suave));
        caja_fila(tema)
            .mb(px(10.0))
            .pt(px(12.0))
            .px(px(12.0))
            .pb(px(11.0))
            .flex()
            .items_center()
            .child(circulo(icono, color, 18.0))
            .child(div().w(px(11.0)).flex_none())
            .child(textos)
            .child(div().w(px(12.0)).flex_none())
            .child(Texto::cuerpo(dinero(gastado), tema.texto_fuerte).tam(18.0).peso(900).una_linea())
    });
    let titulo = format!("Gasto de {} por categoría", nombre_mes(p.mes));
    panel(titulo, i::PIE_CHART_OUTLINE_ROUNDED, None, div().flex().flex_col().children(filas), tema)
}

/// `_MonthlyBalanceTable`: este mes, el anterior y la diferencia.
fn balance(p: &PantallaGastos, tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let e = p.espacio(cx);
    let (anio_previo, previo) = mes_anterior(p.anio, p.mes);
    let pesos = [2.2, 1.15, 1.15, 1.15];
    let cabecera = div()
        .flex()
        .bg(argb(0xFFFF_D867))
        .child(Celda::new("Categoría").alto(44.0).fuerte(true).izquierda().dibujar(pesos[0]))
        .child(Celda::new(nombre_mes(p.mes)).alto(44.0).fuerte(true).dibujar(pesos[1]))
        .child(Celda::new(nombre_mes(previo)).alto(44.0).fuerte(true).dibujar(pesos[2]))
        .child(Celda::new("Diferencia").alto(44.0).fuerte(true).dibujar(pesos[3]));
    let filas = e.estado.categorias_gasto.iter().enumerate().map(|(n, c)| {
        let actual = e.total_categoria(&c.id, p.anio, Some(p.mes));
        let antes = e.total_categoria(&c.id, anio_previo, Some(previo));
        let diferencia = actual - antes;
        let tinta = match diferencia {
            d if d > 0.0 => argb(0xFF9D_4436),
            d if d < 0.0 => argb(0xFF5D_8A64),
            _ => argb(0xFF2D_2A25),
        };
        let fondo = if n % 2 == 0 { argb(0xFFF3_F7EF) } else { argb(0xFFEA_F2E4) };
        div()
            .flex()
            .bg(fondo)
            .border_b_1()
            .border_color(argb(0xFFE2_D8CA))
            .child(celda_categoria(icono_categoria(Some(c), 18.0).0, &c.nombre, pesos[0]))
            .child(Celda::new(compacto(actual)).dibujar(pesos[1]))
            .child(Celda::new(compacto(antes)).dibujar(pesos[2]))
            .child(Celda::new(compacto_con_signo(diferencia)).fuerte(true).tinta(tinta).dibujar(pesos[3]))
    });
    panel("Balance mensual por categoría", i::COMPARE_ARROWS_ROUNDED, None, div().flex().flex_col().child(cabecera).children(filas), tema)
}

/// `_RecentExpensesTable`: los gastos del mes que pasan los filtros.
fn historial(p: &PantallaGastos, tema: &Tema, cx: &mut Context<PantallaGastos>) -> Div {
    let filtro = p.filtro(cx);
    let gastos: Vec<Gasto> = p.espacio(cx).gastos_filtrados(p.anio, p.mes, &filtro).into_iter().cloned().collect();
    let contenido = if gastos.is_empty() {
        div().p(px(18.0)).child(Texto::cuerpo("No hay gastos con estos filtros.", tema.texto_fuerte))
    } else {
        div().flex().flex_col().children(gastos.iter().map(|g| fila_historial(p, g, tema, cx)))
    };
    panel("Historial de gastos recientes", i::HISTORY_ROUNDED, None, contenido, tema)
}

/// `_ExpenseHistoryRow`.
fn fila_historial(p: &PantallaGastos, g: &Gasto, tema: &Tema, cx: &mut Context<PantallaGastos>) -> Div {
    let e = p.espacio(cx);
    let categoria = e.categoria_gasto(&g.categoria);
    let metodo = g.metodo.as_deref().and_then(|m| e.metodo_pago(m)).map_or("Sin método", |m| m.nombre.as_str());
    let detalle = format!("{} · {} · {metodo}", fecha_corta(g.fecha.dia()), categoria.map_or("Sin categoría", |c| c.nombre.as_str()));
    let proyectos = e.proyectos_del_gasto(g);
    let extra = if proyectos == "-" { g.nota.clone().unwrap_or_else(|| "-".into()) } else { proyectos };
    let (icono, color) = icono_categoria(categoria, 18.0);
    let textos = div()
        .flex_grow(3.0)
        .flex_shrink(1.0)
        .flex_basis(px(0.0))
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::cuerpo(g.concepto.clone(), tema.texto_fuerte).peso(800).una_linea())
        .child(div().h(px(3.0)))
        .child(Texto::cuerpo(detalle, tema.texto_suave).una_linea());
    caja_fila(tema)
        .mb(px(10.0))
        .px(px(12.0))
        .py(px(10.0))
        .flex()
        .items_center()
        .child(circulo(icono, color, 19.0))
        .child(div().w(px(12.0)).flex_none())
        .child(textos)
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_grow(1.0).flex_shrink(1.0).flex_basis(px(0.0)).min_w_0().child(Texto::cuerpo(extra, tema.texto_suave).una_linea()))
        .child(div().w(px(12.0)).flex_none())
        .child(div().w(px(92.0)).flex_none().flex().justify_end().child(Texto::cuerpo(dinero(g.importe), tema.texto_fuerte).peso(900).una_linea()))
        .child(div().w(px(8.0)).flex_none())
        .children(acciones_gasto(&g.id, tema, cx))
}

/// «Editar», «Duplicar» y «Borrar» (sin confirmar, como en Flutter).
fn acciones_gasto(id: &str, tema: &Tema, cx: &mut Context<PantallaGastos>) -> Vec<AnyElement> {
    let botones = [(0, i::EDIT_OUTLINED), (1, i::COPY_ROUNDED), (2, i::DELETE_OUTLINE_ROUNDED)];
    botones
        .into_iter()
        .map(|(accion, icono)| {
            let id = id.to_owned();
            boton::de_icono_tam(format!("gasto-{accion}-{id}"), icono, tema.m3_variante, 18.0)
                .on_click(cx.listener(move |p, _, window, cx| match accion {
                    0 => p.abrir_gasto(Some(id.clone()), window, cx),
                    1 => p.cambiar(cx, |e| e.duplicar_gasto(&id)),
                    _ => p.cambiar(cx, |e| e.borrar_gasto(&id)),
                }))
                .into_any_element()
        })
        .collect()
}

// --- Columna lateral -------------------------------------------------------

pub(super) fn lateral(p: &PantallaGastos, tema: &Tema, window: &mut Window, cx: &mut Context<PantallaGastos>) -> Div {
    div()
        .flex()
        .flex_col()
        .child(resumen(p, tema, cx))
        .child(div().h(px(12.0)))
        .child(ultimos(p, tema, cx))
        .child(div().h(px(12.0)))
        .child(filtros(p, tema, window, cx))
        .child(div().h(px(12.0)))
        .child(exportar(tema, cx))
}

/// `_QuickExpenseSummary`.
fn resumen(p: &PantallaGastos, tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let r = p.espacio(cx).resumen_mes(p.anio, p.mes);
    let (_, previo) = mes_anterior(p.anio, p.mes);
    let contenido = div()
        .flex()
        .flex_col()
        .child(piezas::heroe(dinero(r.total), format!("{} {}", nombre_mes(p.mes), p.anio), tema))
        .child(piezas::linea("Promedio diario".into(), dinero(r.promedio_diario), tema))
        .child(piezas::linea("Mayor categoría".into(), r.mayor_categoria, tema))
        .child(piezas::linea(format!("Comparado con {}", nombre_mes(previo)), dinero_con_signo(r.diferencia), tema))
        .child(piezas::linea("Gastos registrados".into(), r.registrados.to_string(), tema));
    panel("Resumen rápido", i::INSIGHTS_OUTLINED, None, contenido, tema)
}

/// `_RecentExpenseAside`: los seis primeros del historial filtrado.
fn ultimos(p: &PantallaGastos, tema: &Tema, cx: &mut Context<PantallaGastos>) -> Div {
    let filtro = p.filtro(cx);
    let e = p.espacio(cx);
    let filas: Vec<AnyElement> = e
        .gastos_filtrados(p.anio, p.mes, &filtro)
        .into_iter()
        .take(6)
        .map(|g| {
            let categoria = e.categoria_gasto(&g.categoria);
            let (icono, color) = icono_categoria(categoria, 24.0);
            let subtitulo = format!("{} - {}", fecha_corta(g.fecha.dia()), categoria.map_or("", |c| c.nombre.as_str()));
            let importe = Texto::cuerpo(dinero(g.importe), tema.texto_fuerte).peso(800).una_linea();
            let fila = Fila::new(g.concepto.clone()).subtitulo(subtitulo).inicio(circulo(icono, color, 20.0)).fin(importe).sin_margen().dibujar(tema);
            let id = g.id.clone();
            div()
                .id(format!("ultimo-{id}"))
                .cursor_pointer()
                .child(fila)
                .on_click(cx.listener(move |p, _, window, cx| p.abrir_gasto(Some(id.clone()), window, cx)))
                .into_any_element()
        })
        .collect();
    let contenido =
        if filas.is_empty() { div().child(Texto::cuerpo("Sin movimientos visibles.", tema.texto_fuerte)) } else { div().flex().flex_col().children(filas) };
    panel("Últimos movimientos", i::RECEIPT_LONG_ROUNDED, None, contenido, tema)
}

/// `_ExpenseFiltersPanel`.
fn filtros(p: &PantallaGastos, tema: &Tema, window: &mut Window, cx: &mut Context<PantallaGastos>) -> Div {
    let e = p.espacio(cx);
    let categoria = p.categoria.as_deref().and_then(|c| e.categoria_gasto(c)).map_or("Todas".to_owned(), |c| c.nombre.clone());
    let metodo = p.metodo.as_deref().and_then(|m| e.metodo_pago(m)).map_or("Todos".to_owned(), |m| m.nombre.clone());
    let recurrentes = div()
        .id("solo-recurrentes")
        .h(px(56.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .child(div().flex_1().child(Texto::new("Solo pagos recurrentes", tema.texto_fuerte).tam(16.0)))
        .child(interruptor("interruptor-recurrentes", p.solo_recurrentes, tema))
        .on_click(cx.listener(|p, _, _, cx| {
            p.solo_recurrentes = !p.solo_recurrentes;
            cx.notify();
        }));
    let limpiar = boton::texto_con_icono("limpiar-filtros", i::CLEANING_SERVICES_OUTLINED, "Limpiar filtros", tema)
        .on_click(cx.listener(|p, _, _, cx| p.limpiar_filtros(cx)));
    let contenido = div()
        .flex()
        .flex_col()
        .child(marco::con_etiqueta(tema, &p.busqueda, Some(i::SEARCH_ROUNDED), window, cx))
        .child(div().h(px(10.0)))
        .child(lista_filtro(p, true, categoria, tema, cx))
        .child(div().h(px(10.0)))
        .child(lista_filtro(p, false, metodo, tema, cx))
        .child(recurrentes)
        .child(div().h(px(4.0)))
        .child(div().flex().justify_end().child(limpiar));
    panel("Filtros", i::FILTER_ALT_OUTLINED, None, contenido, tema)
}

/// `DropdownButtonFormField` de la categoría (`categoria`) o del método.
fn lista_filtro(p: &PantallaGastos, categoria: bool, valor: String, tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let (id, etiqueta, medida) =
        if categoria { ("filtro-categoria", "Categoría", &p.medida_categoria) } else { ("filtro-metodo", "Método de pago", &p.medida_metodo) };
    let lista = desplegable::campo(id, &Opcion::texto(valor), None, medida, tema).on_click(cx.listener(move |p, _, _, cx| {
        p.menu = Some(if categoria { MenuGastos::Categoria } else { MenuGastos::Metodo });
        cx.notify();
    }));
    div().relative().w_full().child(lista).child(marco::etiqueta_flotante(etiqueta, tema.m3_variante, tema.panel, 17.0))
}

/// `_ExportPanel`: copiar el JSON o el CSV.
fn exportar(tema: &Tema, cx: &Context<PantallaGastos>) -> Div {
    let json = boton::contorno_con_icono("exportar-json", i::DATA_OBJECT_ROUNDED, "Copiar JSON IA/MCP", tema).w_full().on_click(cx.listener(|p, _, _, cx| {
        let texto = p.espacio(cx).exportar_gastos_json();
        p.copiar(texto, "JSON financiero copiado.", cx);
    }));
    let csv = boton::contorno_con_icono("exportar-csv", i::TABLE_CHART_OUTLINED, "Copiar CSV Excel", tema).w_full().on_click(cx.listener(|p, _, _, cx| {
        let texto = p.espacio(cx).exportar_gastos_csv();
        p.copiar(texto, "CSV financiero copiado.", cx);
    }));
    panel("Exportación", i::IOS_SHARE_ROUNDED, None, div().flex().flex_col().child(json).child(div().h(px(8.0))).child(csv), tema)
}
