//! Lo que dibuja el editor de compras: formulario, ofertas, estado e imagen.

use super::*;

impl Render for EditorCompra {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        // `AlertDialog` dentro de la ventana con 24 arriba y abajo: título,
        // huecos y botones ocupan unos 160.
        let alto = (f32::from(window.viewport_size().height) - 48.0 - 160.0).max(200.0);
        let contenido = formulario(self, &tema, window, cx).max_h(px(alto));
        let apagado = if self.guardando { 0.38 } else { 1.0 };
        let cancelar = boton::texto("cancelar-compra", "Cancelar", &tema).opacity(apagado).on_click(cx.listener(|e, _, _, cx| e.cerrar(cx)));
        let texto = if self.guardando { "Guardando…" } else { "Guardar" };
        let guardar = boton::relleno("guardar-compra", &tema)
            .opacity(apagado)
            .child(boton::etiqueta(texto, boton::tinta_relleno(&tema)))
            .on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| e.cerrar(cx));
        };
        let titulo = if self.editando { "Editar compra" } else { "Añadir a compras" };
        let dialogo = Dialogo::new(titulo, contenido, cerrar).sin_ancho_maximo().accion(cancelar).accion(guardar).prioridad(PRIORIDAD);
        div().child(dialogo).children(menu_estado(self, cx))
    }
}

pub(super) fn hueco(alto: f32) -> Div {
    div().h(px(alto)).flex_none()
}

/// Texto de error bajo el campo (`errorText`): 12 px a 16 del borde.
pub(super) fn con_error(campo: impl IntoElement, error: Option<&'static str>, tema: &Tema) -> Div {
    let texto = error.map(|t| div().pt(px(4.0)).px(px(16.0)).child(Texto::new(t, tema.peligro).tam(12.0)));
    div().flex().flex_col().child(campo).children(texto)
}

/// Dos campos en una fila con 12 de separación.
pub(super) fn pareja(primero: impl IntoElement, segundo: impl IntoElement) -> Div {
    div()
        .flex()
        .items_start()
        .child(div().flex_1().min_w_0().child(primero))
        .child(div().w(px(12.0)).flex_none())
        .child(div().flex_1().min_w_0().child(segundo))
}

pub(super) fn formulario(e: &EditorCompra, tema: &Tema, window: &Window, cx: &Context<EditorCompra>) -> Stateful<Div> {
    let campo = |c: &Entity<Campo>, clave: Option<Clave>| con_error(marco::con_etiqueta(tema, c, None, window, cx), clave.and_then(|k| e.error(k)), tema);
    let precios = pareja(
        con_error(precio(&e.referencia, tema, window, cx), e.error(Clave::Referencia), tema),
        con_error(precio(&e.objetivo, tema, window, cx), e.error(Clave::Objetivo), tema),
    );
    div()
        .id("formulario-compra")
        .w(px(ANCHO))
        .overflow_y_scroll()
        .track_scroll(&e.desplazamiento)
        .flex()
        .flex_col()
        .child(campo(&e.nombre, Some(Clave::Nombre)))
        .child(hueco(14.0))
        .child(pareja(campo(&e.categoria, Some(Clave::Categoria)), campo(&e.subcategoria, None)))
        .child(hueco(6.0))
        .child(chips(e, tema, cx))
        .child(hueco(14.0))
        .children(e.ofertas.is_empty().then(|| campo(&e.enlace, Some(Clave::Enlace))))
        .child(hueco(10.0))
        .child(Texto::new("Opciones de compra", tema.texto_fuerte).peso(700))
        .children(ofertas(e, tema, window, cx))
        .child(div().flex().child(anadir_opcion(e, tema, cx)))
        .child(hueco(14.0))
        .child(campo(&e.tienda, None))
        .child(hueco(14.0))
        .child(precios)
        .child(hueco(14.0))
        .child(estado(e, tema, cx))
        .child(prioritaria(e, tema, cx))
        .child(imagen(e, tema, cx))
        .child(hueco(14.0))
        .child(campo(&e.notas, None))
        .child(hueco(14.0))
        .child(campo(&e.investigacion, None))
}

/// `ActionChip` de cada categoría: escribirla en el campo.
pub(super) fn chips(e: &EditorCompra, tema: &Tema, cx: &Context<EditorCompra>) -> Div {
    let chips = e.categorias.iter().map(|c| {
        let texto = c.clone();
        chip::simple(format!("categoria-compra-{c}"), c.clone(), tema).cursor_pointer().on_click(cx.listener(move |e, _, _, cx| {
            e.categoria.update(cx, |campo, cx| campo.poner_texto(texto.clone(), cx));
        }))
    });
    // Cada chip ocupa 48 de alto aunque mida 32 (`materialTapTargetSize`).
    div().py(px(8.0)).flex().flex_wrap().gap_x(px(5.0)).gap_y(px(16.0)).children(chips)
}

/// Nombre y enlace de cada opción, con «Quitar opción».
pub(super) fn ofertas(e: &EditorCompra, tema: &Tema, window: &Window, cx: &Context<EditorCompra>) -> Vec<Div> {
    let campo = |c: &Entity<Campo>, clave: Clave| con_error(marco::con_etiqueta(tema, c, None, window, cx), e.error(clave), tema);
    e.ofertas
        .iter()
        .enumerate()
        .map(|(n, (nombre, enlace))| {
            let columna = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(campo(nombre, Clave::NombreOpcion(n)))
                .child(hueco(8.0))
                .child(campo(enlace, Clave::EnlaceOpcion(n)));
            let quitar = boton::de_icono(format!("quitar-opcion-{n}"), i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(move |e, _, _, cx| {
                if n < e.ofertas.len() {
                    e.ofertas.remove(n);
                    e.errores.clear();
                }
                cx.notify();
            }));
            div().pt(px(10.0)).flex().items_start().child(columna).child(quitar)
        })
        .collect()
}

pub(super) fn anadir_opcion(e: &EditorCompra, tema: &Tema, cx: &Context<EditorCompra>) -> Stateful<Div> {
    let lleno = e.ofertas.len() >= MAXIMO_OPCIONES;
    boton::texto_con_icono("anadir-opcion", i::ADD_ROUNDED, "Añadir opción", tema)
        .opacity(if lleno { 0.38 } else { 1.0 })
        .on_click(cx.listener(|e, _, window, cx| e.nueva_oferta(window, cx)))
}

/// Precio con el sufijo «€».
pub(super) fn precio(campo: &Entity<Campo>, tema: &Tema, window: &Window, cx: &App) -> Div {
    let c = campo.read(cx);
    let enfocado = c.enfocado(window);
    let sufijo = Texto::new("€", tema.m3_variante).tam(16.0).into_any_element();
    let caja = marco::campo(tema, enfocado, None, campo.clone(), Some(div().pr(px(12.0)).child(sufijo).into_any_element()));
    let color = if enfocado { tema.m3_primario } else { tema.m3_variante };
    let etiqueta = c.texto_etiqueta().clone();
    let arriba = c.etiqueta_arriba(window) || !c.texto().is_empty();
    let flotante = arriba.then(|| marco::etiqueta_flotante(etiqueta, color, tema.panel, 17.0));
    div().relative().w_full().child(caja).children(flotante)
}

/// `DropdownButtonFormField` del estado.
pub(super) fn estado(e: &EditorCompra, tema: &Tema, cx: &Context<EditorCompra>) -> Div {
    let abrir = cx.listener(|e, _, _, cx| {
        e.menu_estado = true;
        cx.notify();
    });
    let lista = desplegable::campo("estado-compra", &Opcion::texto(e.estado.nombre()), None, &e.medida_estado, tema).on_click(abrir);
    div().relative().w_full().child(lista).child(marco::etiqueta_flotante("Estado", tema.m3_variante, tema.panel, 17.0))
}

pub(super) fn menu_estado(e: &EditorCompra, cx: &Context<EditorCompra>) -> Option<AnyElement> {
    if !e.menu_estado {
        return None;
    }
    let yo = cx.weak_entity();
    let cerrar = {
        let yo = yo.clone();
        Rc::new(move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| {
                e.menu_estado = false;
                cx.notify();
            });
        })
    };
    let opciones = EstadoCompra::TODOS.iter().map(|s| Opcion::texto(s.nombre())).collect();
    let elegida = EstadoCompra::TODOS.iter().position(|s| *s == e.estado).unwrap_or(0);
    let al_elegir = Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |e, cx| {
            if let Some(s) = EstadoCompra::TODOS.get(n) {
                e.estado = *s;
            }
            e.menu_estado = false;
            cx.notify();
        });
    });
    Some(desplegable::Menu::new(opciones, elegida, e.medida_estado.limites(), al_elegir, cerrar).prioridad(PRIORIDAD + 2).into_any_element())
}

/// `CheckboxListTile` sin márgenes: el texto y la casilla a la derecha.
pub(super) fn prioritaria(e: &EditorCompra, tema: &Tema, cx: &Context<EditorCompra>) -> Stateful<Div> {
    div()
        .id("compra-prioritaria")
        .h(px(56.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .child(div().flex_1().child(Texto::new("Compra prioritaria", tema.texto_fuerte).tam(16.0)))
        .child(casilla("casilla-prioritaria", e.prioritaria, None, tema))
        .on_click(cx.listener(|e, _, _, cx| {
            e.prioritaria = !e.prioritaria;
            cx.notify();
        }))
}

/// «Elegir imagen» (o el nombre del archivo) y su vista previa de 110.
pub(super) fn imagen(e: &EditorCompra, tema: &Tema, cx: &Context<EditorCompra>) -> Div {
    let texto = e.nombre_nueva.clone().unwrap_or_else(|| "Elegir imagen".to_owned());
    let boton = boton::contorno_con_icono("imagen-compra", i::ADD_PHOTO_ALTERNATE_OUTLINED, texto, tema)
        .opacity(if e.guardando { 0.38 } else { 1.0 })
        .on_click(cx.listener(|e, _, _, cx| e.elegir_imagen(cx)));
    let vista = e.nueva.as_ref().map(|n| div().pt(px(8.0)).child(div().h(px(110.0)).child(n.dibujar(tema))));
    div().flex().flex_col().items_start().child(boton).children(vista)
}
