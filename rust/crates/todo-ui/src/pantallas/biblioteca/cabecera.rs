//! Cabecera (`_LibraryHeader`), pestañas y pastillas de estado
//! (`_LibraryStatusTabs`).

use chrono::Datelike;
use gpui_kit::{div, prelude::*, px, Context, Div, SharedString};
use todo_aplicacion::biblioteca::textos;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
use todo_ui_kit::{boton, globo, iconos as i, pagina, pastilla, pestanas, Tema};

use super::{comun, Area, PantallaBiblioteca};

pub fn cabecera(p: &PantallaBiblioteca, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let f = &p.filtros[p.cual()];
    let mut acciones = div().flex().flex_wrap().justify_end().items_center().gap(px(12.0));
    let tipo = (p.area != Area::Colecciones).then_some(f.tipo).flatten();
    if tipo == Some(TipoBiblioteca::Juego) {
        let ocupado = p.actualizando == Some(super::steam::Actualizando::Vista);
        acciones = acciones.child(super::steam::boton_actualizar("actualizar-logros", super::steam::ICONO_VISTA, ocupado, tema, cx));
    }
    acciones = acciones.child(
        boton::de_icono("wrapped-biblioteca", i::AUTO_AWESOME_ROUNDED, tema.m3_icono)
            .tooltip(globo::de("Wrapped de Biblioteca"))
            .on_click(cx.listener(|p, _, _, cx| p.abrir_centro_wrapped(cx))),
    );
    if tipo == Some(TipoBiblioteca::Libro) {
        let club = p.datos.read(cx).espacio.club_lectura_visible();
        if club {
            let club = boton::de_icono("club-lectura", i::GROUPS_OUTLINED, tema.m3_icono)
                .tooltip(globo::de("Club de lectura"))
                .on_click(cx.listener(|p, _, _, cx| p.abrir_club(cx)));
            acciones = acciones.child(club);
        }
        let citas = boton::de_icono("citas-libros", i::FORMAT_QUOTE_ROUNDED, tema.m3_icono)
            .tooltip(globo::de("Citas de tus libros"))
            .on_click(cx.listener(|p, _, window, cx| p.abrir_citas(window, cx)));
        let anual = boton::de_icono("estadisticas-lectura", i::INSIGHTS_OUTLINED, tema.m3_icono)
            .tooltip(globo::de("Estadísticas de lectura"))
            .on_click(cx.listener(|p, _, _, cx| p.abrir_anual(cx)));
        acciones = acciones.child(citas).child(anual);
    }
    if p.propositos() || f.estado == Some(EstadoBiblioteca::Completado) {
        acciones = acciones.child(anios(p, tema, cx));
    }
    let texto = if p.propositos() { "Añadir propósito" } else { "Añadir a Biblioteca" };
    let anadir =
        boton::accion_cabecera("anadir-biblioteca", i::ADD_ROUNDED, texto).h(px(38.0)).min_w(px(0.0)).px(px(15.0)).on_click(cx.listener(|p, _, window, cx| {
            let estado = p.filtros[0].estado.unwrap_or(EstadoBiblioteca::Completado);
            p.anadir(None, estado, window, cx);
        }));
    pagina::cabecera("Biblioteca", acciones.child(anadir), tema)
}

/// Años uno al lado del otro, de menor a mayor (`_LibraryGoalYearButton`).
fn anios(p: &PantallaBiblioteca, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let espacio = &p.datos.read(cx).espacio;
    let actual = espacio.ahora().year();
    let f = &p.filtros[p.cual()];
    let elegido = f.explorado.unwrap_or(f.anio);
    let mut anios = espacio.biblioteca_anios(p.propositos());
    anios.extend([actual, elegido]);
    anios.sort_unstable();
    anios.dedup();
    let pastillas = anios.into_iter().map(|anio| {
        let texto = if anio < actual { format!("Histórico · {anio}") } else { anio.to_string() };
        pastilla::filtro(SharedString::from(format!("anio-{anio}")), texto, Some(i::CALENDAR_TODAY_OUTLINED), anio == elegido, tema)
            .on_click(cx.listener(move |p, _, _, cx| p.poner_anio(anio, cx)))
    });
    div().flex().flex_wrap().gap(px(8.0)).children(pastillas)
}

pub fn pestanas(actual: Area, areas: &[Area], tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    pestanas::barra(
        areas.iter().map(|&a| pestanas::pestana(a.id(), a.texto(), a == actual, tema).on_click(cx.listener(move |p, _, _, cx| p.poner_area(a, cx)))),
    )
}

/// Completados, En curso, Pendientes y Todo.
pub fn estados(p: &PantallaBiblioteca, tema: &Tema, cx: &Context<PantallaBiblioteca>) -> Div {
    let elegido = p.filtros[p.cual()].estado;
    let opciones = [Some(EstadoBiblioteca::Completado), Some(EstadoBiblioteca::EnCurso), Some(EstadoBiblioteca::Pendiente), None];
    let pastillas = opciones.into_iter().map(|estado| {
        let icono = estado.map_or(i::SELECT_ALL_ROUNDED, comun::icono_estado);
        let id = SharedString::from(format!("estado-{}", estado.map_or("todo", EstadoBiblioteca::texto)));
        pastilla::filtro(id, textos::estado_plural(estado), Some(icono), estado == elegido, tema)
            .on_click(cx.listener(move |p, _, _, cx| p.poner_estado(estado, cx)))
    });
    div().flex().flex_wrap().gap(px(8.0)).children(pastillas)
}
