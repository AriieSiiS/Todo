//! Lo que dibuja el historial: rejilla de fotos, tarjetas y comparación.

use super::*;

impl Render for Historial {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let nombre = self.datos.read(cx).espacio.planta(&self.planta).map_or_else(|| "Planta".to_owned(), |p| p.nombre.clone());
        let fotos = self.fotos(cx);
        let cerrar_boton = boton::de_icono("cerrar-historial", i::CLOSE, tema.m3_variante).on_click(cx.listener(|_, _, _, cx| cx.emit(Cerrar)));
        let arriba = div()
            .flex()
            .items_center()
            .child(div().flex_1().min_w_0().child(Texto::titulo_grande(format!("Historial visual · {nombre}"), tema.texto_fuerte)))
            .child(cerrar_boton);
        let cuerpo = if fotos.is_empty() {
            div().size_full().flex().items_center().justify_center().child(Texto::cuerpo("Todavía no hay fotos fechadas de este ejemplar.", tema.texto_fuerte))
        } else {
            rejilla(self, fotos.len(), window, cx)
        };
        let ayuda = "Marca dos fotos para comparar la evolución. Pulsa una imagen para ampliarla.";
        let contenido = div()
            .size_full()
            .p(px(22.0))
            .flex()
            .flex_col()
            .child(arriba)
            .child(div().h(px(10.0)).flex_none())
            .child(self.botones(&fotos, &tema, cx))
            .child(div().h(px(12.0)).flex_none())
            .child(Texto::cuerpo(ayuda, tema.texto_fuerte))
            .child(div().h(px(12.0)).flex_none())
            .child(div().flex_1().min_h_0().child(cuerpo));
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        });
        let hueco = Hueco::con_margen(1040.0, 760.0, 28.0, (28.0, 28.0));
        let confirmacion = self.confirmacion(&tema, cx);
        div()
            .child(dialogo::libre("historial-planta", hueco, contenido, (cerrar, PRIORIDAD_ENCIMA)).dibujar(window, cx))
            .children(self.comparar.clone().map(|fotos| comparacion(fotos, &tema, window, cx)))
            .children(self.guardar.clone())
            .children(confirmacion)
    }
}

/// Rejilla perezosa de las fotos.
pub(super) fn rejilla(h: &Historial, cuantas: usize, window: &mut Window, cx: &mut Context<Historial>) -> Div {
    let ancho = f32::from(h.medida.limites().size.width);
    if ancho < 1.0 {
        window.request_animation_frame();
    }
    let (columnas, _, _) = medidas(ancho);
    let lista = uniform_list(
        "rejilla-historial",
        cuantas.div_ceil(columnas),
        cx.processor(move |h: &mut Historial, rango: std::ops::Range<usize>, _, cx| {
            let tema = Tema::actual(cx);
            let (columnas, ancho_t, alto_t) = medidas(f32::from(h.medida.limites().size.width));
            let fotos = h.fotos(cx);
            let llenas = h.elegidas.len() == 2;
            rango
                .map(|fila| {
                    let tarjetas = fotos.iter().skip(fila * columnas).take(columnas).enumerate().map(|(n, foto)| {
                        let marcada = h.elegidas.contains(&foto.id);
                        let x = n as f32 * (ancho_t + HUECO);
                        div().absolute().top_0().left(px(x)).child(tarjeta(foto, (marcada, llenas && !marcada), (ancho_t, alto_t), &tema, cx))
                    });
                    div().relative().h(px(alto_t + HUECO)).children(tarjetas)
                })
                .collect()
        }),
    )
    .track_scroll(&h.rejilla)
    .size_full();
    div().relative().size_full().child(h.medida.capa()).child(lista)
}

/// La miniatura (pulsarla la amplía), la casilla, la fecha, la papelera
/// y la nota.
pub(super) fn tarjeta(foto: &FotoPlanta, (marcada, bloqueada): (bool, bool), (ancho, alto): (f32, f32), tema: &Tema, cx: &Context<Historial>) -> Stateful<Div> {
    let ampliar = foto.clone();
    let imagen = div()
        .id(gpui_kit::SharedString::from(format!("foto-{}", foto.id)))
        .flex_1()
        .min_h_0()
        .cursor_pointer()
        .child(imagen::contenida(&foto.miniatura))
        .on_click(cx.listener(move |h, _, _, cx| {
            h.comparar = Some(vec![ampliar.clone()]);
            cx.notify();
        }));
    let fila = fila(foto, (marcada, bloqueada), tema, cx);
    let nota = (!foto.notas.is_empty())
        .then(|| div().flex_none().pt(px(0.0)).px(px(10.0)).pb(px(10.0)).child(Texto::cuerpo(foto.notas.clone(), tema.texto_fuerte).max_lineas(2)));
    div()
        .id(gpui_kit::SharedString::from(format!("tarjeta-{}", foto.id)))
        .relative()
        .w(px(ancho))
        .h(px(alto))
        .flex()
        .flex_col()
        .bg(tema.panel)
        .rounded(px(18.0))
        .overflow_hidden()
        .child(imagen)
        .child(fila)
        .children(nota)
        .child(borde_de_color(tema.borde_panel, 18.0))
}

/// Casilla para comparar, fecha y papelera.
pub(super) fn fila(foto: &FotoPlanta, (marcada, bloqueada): (bool, bool), tema: &Tema, cx: &Context<Historial>) -> Div {
    let id = foto.id.clone();
    let mut caja = casilla(format!("elegir-{}", foto.id), marcada, None, tema);
    caja = if bloqueada { caja.opacity(0.38).cursor_default() } else { caja.on_click(cx.listener(move |h, _, _, cx| h.elegir_foto(&id, cx))) };
    let id = foto.id.clone();
    let papelera = boton::de_icono(format!("borrar-{}", foto.id), i::DELETE_OUTLINE_ROUNDED, tema.m3_variante).on_click(cx.listener(move |h, _, _, cx| {
        h.borrar = Some(id.clone());
        cx.notify();
    }));
    div()
        .flex_none()
        .px(px(10.0))
        .flex()
        .items_center()
        .child(caja)
        .child(div().flex_1().min_w_0().child(Texto::cuerpo(fecha_corta(foto.tomada.componentes()), tema.texto_fuerte).una_linea()))
        .child(papelera)
}

/// `_comparePlantPhotos`: dos fotos (o una) con su fecha y su nota.
pub(super) fn comparacion(fotos: Vec<FotoPlanta>, tema: &Tema, window: &Window, cx: &mut Context<Historial>) -> gpui_kit::AnyElement {
    let titulo = if fotos.len() == 2 { "Comparar evolución" } else { "Foto del ejemplar" };
    let cerrar_boton = boton::de_icono("cerrar-comparar", i::CLOSE, tema.m3_variante).on_click(cx.listener(|h, _, _, cx| {
        h.comparar = None;
        cx.notify();
    }));
    let columnas = fotos.iter().map(|foto| {
        let nota = (!foto.notas.is_empty()).then(|| Texto::cuerpo(foto.notas.clone(), tema.texto_fuerte).max_lineas(4));
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .p(px(8.0))
            .flex()
            .flex_col()
            .items_center()
            .child(Texto::cuerpo(fecha_corta(foto.tomada.componentes()), tema.texto_fuerte).peso(700))
            .child(div().w_full().flex_1().min_h_0().child(imagen::contenida(&foto.imagen)))
            .children(nota)
    });
    let contenido = div()
        .size_full()
        .p(px(20.0))
        .flex()
        .flex_col()
        .child(div().flex().items_center().child(div().flex_1().child(Texto::titulo_grande(titulo, tema.texto_fuerte))).child(cerrar_boton))
        .child(div().flex_1().min_h_0().flex().children(columnas));
    let yo = cx.weak_entity();
    let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
        let _ = yo.update(cx, |h, cx| {
            h.comparar = None;
            cx.notify();
        });
    });
    dialogo::libre("comparar-fotos", Hueco::con_margen(1100.0, 760.0, 28.0, (28.0, 28.0)), contenido, (cerrar, PRIORIDAD_DIALOGO)).dibujar(window, cx)
}
