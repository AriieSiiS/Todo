//! Los apartados de la colección: cabecera plegable y rejilla de portadas.

use super::*;

/// Logros conseguidos y totales de cada juego, por su id.
pub(super) type Logros = HashMap<String, (usize, usize)>;

/// Los apartados con su cabecera plegable y sus portadas.
pub(super) fn cuerpo(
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
pub(super) fn rejilla(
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
                return super::super::super::portadas::realzada(tarjeta, &format!("c-{}", obra.id), sobre);
            }
            let sitio = Sitio { grupo: nombre, indice: desde + j, tam: (lado, lado / 0.66) };
            arrastre::portada(tarjeta, obra, &sitio, (sobre, x.d.arrastre.as_ref()), cx)
        });
        rejilla = rejilla.child(div().flex().gap(px(20.0)).children(tarjetas));
    }
    rejilla
}

/// «Saga principal · 6» con la flecha; pliega o despliega el apartado.
pub(super) fn cabecera_grupo(c: &Coleccion, nombre: &str, cuantas: usize, plegado: bool, cx: &Context<PantallaBiblioteca>) -> gpui_kit::Stateful<Div> {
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
