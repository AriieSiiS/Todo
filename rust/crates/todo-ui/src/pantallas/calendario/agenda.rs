//! Vista Agenda (`_CalendarAgendaView`): grupos por fechas a la izquierda y,
//! a la derecha, el mes pequeño, el resumen de la semana y las dos listas.

use chrono::{Datelike, Duration, NaiveDate};
use gpui_kit::{div, prelude::*, px, relative, Context, Div, SharedString};
use todo_aplicacion::calendario::{dias_rejilla, fin_del_dia, fin_semana, inicio_semana, rango, titulo_dia, titulo_mes, Entrada, IconoEntrada};
use todo_aplicacion::formato;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::divisor;
use todo_ui_kit::tema::{argb, con_alfa};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::piezas::{self, VERDE};
use super::PantallaCalendario;

/// Un grupo de la agenda (`_CalendarAgendaGroup`).
struct Grupo<'a> {
    titulo: &'static str,
    subtitulo: String,
    entradas: Vec<&'a Entrada>,
}

pub(super) fn vista(p: &PantallaCalendario, entradas: &[Entrada], tema: &Tema, cx: &Context<PantallaCalendario>) -> Div {
    let hoy = p.hoy(cx);
    let desde = hoy.and_time(chrono::NaiveTime::MIN);
    let proximas: Vec<&Entrada> = entradas.iter().filter(|e| !e.completada && e.inicio >= desde).collect();
    let grupos = grupos(&proximas, hoy);
    let mut izquierda = div().id("agenda-grupos").flex_1().min_w_0().h_full().overflow_y_scroll().flex().flex_col();
    let mut hay = false;
    for grupo in grupos.iter().filter(|g| !g.entradas.is_empty()) {
        hay = true;
        izquierda = izquierda.child(div().pb(px(14.0)).child(tarjeta_grupo(grupo, tema, cx)));
    }
    if !hay {
        izquierda = izquierda.child(piezas::tarjeta(tema, 18.0).child(piezas::vacia("No hay tareas ni eventos programados en la agenda.", tema)));
    }
    let vencimientos: Vec<&Entrada> = proximas.iter().copied().filter(|e| e.es_tarea).collect();
    let eventos: Vec<&Entrada> = proximas.iter().copied().filter(|e| !e.es_tarea).collect();
    let hora_fin = p.datos.read(cx).espacio.hora_fin_del_dia();
    let derecha = div()
        .id("agenda-lateral")
        .w(px(330.0))
        .flex_none()
        .h_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .child(mes_pequeno(p, entradas, tema, cx))
        .child(div().h(px(14.0)).flex_none())
        .child(resumen(&proximas, hoy, hora_fin, tema))
        .child(div().h(px(14.0)).flex_none())
        .child(lista(Lista::Vencimientos, &vencimientos, p.todos_vencimientos, tema, cx))
        .child(div().h(px(14.0)).flex_none())
        .child(lista(Lista::Eventos, &eventos, p.todos_eventos, tema, cx));
    div().size_full().flex().child(izquierda).child(div().w(px(18.0)).flex_none()).child(derecha)
}

/// Hoy, Mañana, Esta semana, Próxima semana y Más adelante (30 como mucho).
fn grupos<'a>(proximas: &[&'a Entrada], hoy: NaiveDate) -> Vec<Grupo<'a>> {
    let manana = hoy + Duration::days(1);
    let fin_esta = fin_semana(hoy);
    let siguiente = hoy + Duration::days(7);
    let fin_siguiente = fin_semana(siguiente);
    let filtrar = |f: &dyn Fn(&Entrada) -> bool| proximas.iter().copied().filter(|e| f(e)).collect::<Vec<_>>();
    vec![
        Grupo { titulo: "Hoy", subtitulo: titulo_dia(hoy), entradas: filtrar(&|e| e.inicio.date() == hoy) },
        Grupo { titulo: "Mañana", subtitulo: titulo_dia(manana), entradas: filtrar(&|e| e.inicio.date() == manana) },
        Grupo {
            titulo: "Esta semana",
            subtitulo: rango(hoy + Duration::days(2), fin_esta.date()),
            entradas: filtrar(&|e| e.inicio > fin_del_dia(manana) && e.inicio <= fin_esta),
        },
        Grupo {
            titulo: "Próxima semana",
            subtitulo: rango(inicio_semana(siguiente), fin_siguiente.date()),
            entradas: filtrar(&|e| e.inicio > fin_esta && e.inicio <= fin_siguiente),
        },
        Grupo {
            titulo: "Más adelante",
            subtitulo: "Los próximos 30 elementos".into(),
            entradas: filtrar(&|e| e.inicio > fin_siguiente).into_iter().take(30).collect(),
        },
    ]
}

/// `_CalendarAgendaGroupCard`.
fn tarjeta_grupo(grupo: &Grupo, tema: &Tema, cx: &Context<PantallaCalendario>) -> Div {
    let contador = div()
        .h(px(26.0))
        .min_w(px(28.0))
        .px(px(9.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(tema.panel_alt)
        .child(Texto::new(grupo.entradas.len().to_string(), tema.texto_fuerte).tam(13.0).peso(700).una_linea());
    let cabeza = div()
        .h(px(56.0))
        .px(px(20.0))
        .flex()
        .items_center()
        .child(Texto::new(grupo.titulo, tema.texto_fuerte).tam(18.0).peso(700).una_linea())
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(Texto::new(grupo.subtitulo.clone(), tema.texto_suave).tam(14.0).una_linea()))
        .child(contador);
    let mut tarjeta = piezas::tarjeta(tema, 0.0).overflow_hidden().flex().flex_col().child(cabeza);
    for e in &grupo.entradas {
        tarjeta = tarjeta.child(divisor(tema)).child(fila(e, tema, cx));
    }
    tarjeta
}

/// `_CalendarAgendaRow`: 60 de alto con la barra, la hora y el título.
fn fila(e: &Entrada, tema: &Tema, cx: &Context<PantallaCalendario>) -> impl IntoElement {
    let fondo = argb(e.fondo);
    let mut fila = div()
        .id(SharedString::from(format!("agenda-{}", e.id)))
        .h(px(60.0))
        .flex_none()
        .flex()
        .items_center()
        .child(div().w(px(20.0)).flex_none())
        .child(div().w(px(4.0)).h(px(34.0)).flex_none().rounded_full().bg(argb(e.punto)))
        .child(div().w(px(16.0)).flex_none())
        .child(div().w(px(116.0)).flex_none().child(Texto::new(e.hora(), tema.texto_fuerte).peso(600).tabular().una_linea()))
        .child(div().flex_1().min_w_0().child(Texto::new(e.titulo.clone(), tema.texto_fuerte).tam(16.0).peso(500).una_linea()));
    if let Some(categoria) = &e.categoria {
        fila = fila.child(div().w(px(10.0)).flex_none()).child(div().max_w(px(150.0)).flex().child(piezas::insignia(
            categoria.clone(),
            fondo,
            argb(e.tinta),
            tema,
        )));
    }
    if let Some(proyecto) = &e.proyecto {
        fila = fila.child(div().w(px(8.0)).flex_none()).child(div().max_w(px(170.0)).flex().child(piezas::insignia(
            proyecto.clone(),
            tema.panel_alt,
            tema.texto_suave,
            tema,
        )));
    }
    if let Some(detalle) = &e.detalle {
        fila = fila
            .child(div().w(px(12.0)).flex_none())
            .child(div().max_w(px(160.0)).child(Texto::cuerpo(detalle.clone(), tema.texto_suave).una_linea().a_la_derecha()));
    }
    let flecha = e.abrible.then(|| Icono::new(i::CHEVRON_RIGHT_ROUNDED, tema.texto_suave));
    fila = fila.child(div().w(px(44.0)).flex_none().flex().justify_center().children(flecha));
    if e.abrible {
        let id = e.id.clone();
        fila = fila.cursor_pointer().on_click(cx.listener(move |p, _, window, cx| p.editar_evento(Some(id.clone()), None, window, cx)));
    }
    fila
}

/// `_CalendarMiniMonthPanel`: cinco semanas con puntos por entrada.
fn mes_pequeno(p: &PantallaCalendario, entradas: &[Entrada], tema: &Tema, cx: &Context<PantallaCalendario>) -> Div {
    let flecha = |id: &'static str, icono: char| boton::de_icono(id, icono, tema.texto_fuerte);
    let cabeza = div()
        .h(px(44.0))
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(piezas::titular(titulo_mes(p.mes), tema)))
        .child(flecha("mini-anterior", i::CHEVRON_LEFT_ROUNDED).on_click(cx.listener(|p, _, _, cx| p.mover_mes(-1, false, cx))))
        .child(flecha("mini-siguiente", i::CHEVRON_RIGHT_ROUNDED).on_click(cx.listener(|p, _, _, cx| p.mover_mes(1, false, cx))));
    let nombres = ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"];
    let semana = div().flex().children(nombres.map(|n| div().flex_1().flex().justify_center().child(Texto::new(n, tema.texto_suave).tam(12.0).peso(600))));
    let dias = dias_rejilla(p.mes);
    let mut rejilla = div().flex().flex_col();
    for fila in dias.chunks(7).take(5) {
        rejilla = rejilla.child(div().h(px(46.0)).flex().children(fila.iter().map(|&dia| dia_pequeno(p, entradas, dia, tema, cx))));
    }
    piezas::tarjeta(tema, 18.0).flex().flex_col().child(cabeza).child(div().h(px(6.0))).child(semana).child(div().h(px(6.0))).child(rejilla)
}

fn dia_pequeno(p: &PantallaCalendario, entradas: &[Entrada], dia: NaiveDate, tema: &Tema, cx: &Context<PantallaCalendario>) -> impl IntoElement {
    let elegido = dia == p.elegido;
    let del_mes = dia.month() == p.mes.month();
    let n = entradas.iter().filter(|e| e.inicio.date() == dia).count().min(3);
    let (tinta, peso) = match (elegido, del_mes) {
        (true, _) => (argb(0xFFFF_FFFF), 700),
        (false, true) => (tema.texto_fuerte, 500),
        (false, false) => (con_alfa(tema.texto_suave, 0.55), 500),
    };
    let circulo = div()
        .size(px(32.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .when(elegido, |d| d.bg(argb(VERDE)))
        .child(Texto::new(dia.day().to_string(), tinta).peso(peso).una_linea());
    let puntos = div().h(px(5.0)).flex().children((0..n).map(|k| div().when(k > 0, |d| d.ml(px(2.0))).child(piezas::punto(5.0, 0xFFB0_8BEA))));
    let velo = tema.velo_raton();
    div()
        .id(SharedString::from(format!("mini-{dia}")))
        .flex_1()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded(px(12.0))
        .cursor_pointer()
        .hover(move |s| s.bg(velo))
        .child(circulo)
        .child(div().h(px(3.0)))
        .child(puntos)
        .on_click(cx.listener(move |p, _, _, cx| p.elegir(dia, cx)))
}

/// `_CalendarAgendaSummaryPanel`: lo que queda de la semana.
fn resumen(proximas: &[&Entrada], hoy: NaiveDate, hora_fin: u32, tema: &Tema) -> Div {
    let desde = hoy.and_time(chrono::NaiveTime::MIN);
    let fin = fin_semana(hoy);
    let semana: Vec<&&Entrada> = proximas.iter().filter(|e| e.inicio >= desde && e.inicio <= fin).collect();
    let tareas = semana.iter().filter(|e| e.es_tarea).count();
    let eventos = semana.len() - tareas;
    let rutinas = semana.iter().filter(|e| e.rutina).count();
    let maximo = tareas.max(eventos).max(rutinas).max(1);
    let fechas = format!("{} {} - {} {}", hoy.day(), formato::mes_corto(hoy), fin.day(), formato::mes_corto(fin.date()));
    let pie = div()
        .flex()
        .items_center()
        .child(div().flex_1().min_w_0().child(Texto::cuerpo(format!("Día real cierra a las {hora_fin}:00"), tema.texto_suave)))
        .child(Icono::new(i::INFO_OUTLINE_ROUNDED, tema.texto_suave).tam(18.0));
    piezas::tarjeta(tema, 18.0)
        .flex()
        .flex_col()
        .child(piezas::titular("Resumen de la semana", tema))
        .child(div().h(px(4.0)))
        .child(Texto::cuerpo(fechas, tema.texto_suave))
        .child(div().h(px(16.0)))
        .child(barra("Tareas", tareas, maximo, 0xFF7A_915E, tema))
        .child(div().h(px(10.0)))
        .child(barra("Eventos", eventos, maximo, 0xFF9A_84DA, tema))
        .child(div().h(px(10.0)))
        .child(barra("Rutinas", rutinas, maximo, 0xFFF1_A340, tema))
        .child(div().h(px(14.0)))
        .child(pie)
}

/// `_CalendarSummaryBar`.
fn barra(etiqueta: &'static str, valor: usize, maximo: usize, color: u32, tema: &Tema) -> Div {
    let parte = valor as f32 / maximo as f32;
    div()
        .flex()
        .items_center()
        .child(div().w(px(72.0)).flex_none().child(Texto::cuerpo(etiqueta, tema.texto_fuerte)))
        .child(div().w(px(24.0)).flex_none().child(Texto::new(valor.to_string(), tema.texto_fuerte).peso(500).a_la_derecha()))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().h(px(6.0)).rounded_full().overflow_hidden().bg(tema.panel_alt).child(div().h_full().w(relative(parte)).bg(argb(color))))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lista {
    Vencimientos,
    Eventos,
}

impl Lista {
    fn titulo(self) -> &'static str {
        match self {
            Self::Vencimientos => "Próximos vencimientos",
            Self::Eventos => "Próximos eventos",
        }
    }

    fn limite(self) -> usize {
        match self {
            Self::Vencimientos => 6,
            Self::Eventos => 4,
        }
    }

    fn vacia(self) -> &'static str {
        match self {
            Self::Vencimientos => "No hay vencimientos próximos.",
            Self::Eventos => "No hay eventos próximos.",
        }
    }
}

/// `_CalendarAgendaSidebarList` con su «Ver todos».
fn lista(tipo: Lista, entradas: &[&Entrada], todas: bool, tema: &Tema, cx: &Context<PantallaCalendario>) -> Div {
    let limite = tipo.limite();
    let mut tarjeta = piezas::tarjeta(tema, 18.0).flex().flex_col().child(piezas::titular(tipo.titulo(), tema)).child(div().h(px(14.0)));
    if entradas.is_empty() {
        return tarjeta.child(piezas::vacia(tipo.vacia(), tema));
    }
    let visibles = if todas { entradas.len() } else { limite };
    tarjeta = tarjeta.children(entradas.iter().take(visibles).map(|e| fila_lista(e, tema)));
    if entradas.len() > limite {
        let texto = if todas { "Ver menos".to_owned() } else { format!("Ver todos los {} ({})", tipo.titulo().to_lowercase(), entradas.len()) };
        let ver = div()
            .id(tipo.titulo())
            .flex()
            .items_center()
            .cursor_pointer()
            .child(div().flex_1().min_w_0().child(Texto::cuerpo(texto, tema.texto_suave)))
            .child(Icono::new(i::CHEVRON_RIGHT_ROUNDED, tema.texto_fuerte))
            .on_click(cx.listener(move |p, _, _, cx| {
                match tipo {
                    Lista::Vencimientos => p.todos_vencimientos = !p.todos_vencimientos,
                    Lista::Eventos => p.todos_eventos = !p.todos_eventos,
                }
                cx.notify();
            }));
        tarjeta = tarjeta.child(ver);
    }
    tarjeta
}

fn fila_lista(e: &Entrada, tema: &Tema) -> Div {
    let dia = e.inicio.date();
    let cuando = if e.todo_el_dia { "Todo el día".to_owned() } else { e.hora() };
    let fecha = format!("{} {} {} · {cuando}", formato::dia_corto(dia), dia.day(), formato::mes_corto(dia));
    let icono = match e.icono {
        IconoEntrada::Tarea => i::RADIO_BUTTON_CHECKED_ROUNDED,
        IconoEntrada::Rutina => i::REFRESH_ROUNDED,
        IconoEntrada::Evento => i::EVENT_ROUNDED,
        IconoEntrada::EventoDia => i::EVENT_AVAILABLE_ROUNDED,
        IconoEntrada::Viaje => i::LUGGAGE_ROUNDED,
    };
    div()
        .pb(px(16.0))
        .flex()
        .items_start()
        .child(Icono::new(icono, argb(e.punto)).tam(20.0))
        .child(div().w(px(12.0)).flex_none())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(Texto::new(e.titulo.clone(), tema.texto_fuerte).peso(500))
                .child(div().h(px(4.0)))
                .child(Texto::cuerpo(fecha, tema.texto_suave)),
        )
        .children(piezas::insignia_categoria(e, tema))
}
