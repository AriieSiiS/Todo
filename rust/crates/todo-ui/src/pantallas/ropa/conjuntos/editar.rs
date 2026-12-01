//! «Editar conjunto» (`_showEditOutfit`): nombre, ocasión, etiquetas, la
//! tira de prendas elegidas y la rejilla para añadir más.

use gpui_kit::{div, prelude::*, px, AnyElement, App, AppContext, Context, Div, Entity, EventEmitter, ObjectFit, UniformListScrollHandle, Window};
use todo_almacen::ropa_imagenes;
use todo_almacen::rutas::imagen_ropa;
use todo_aplicacion::ropa_cambios::{separar_etiquetas, DatosConjunto};
use todo_dominio::ropa::Prenda;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::dialogo::Dialogo;
use todo_ui_kit::icono::Icono;
use todo_ui_kit::imagen::nitida;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, chip, iconos as i, marco, Tema};

use crate::datos::Datos;
use crate::editores::Cerrar;
use crate::pantallas::ropa::imagen::en_hueco;
use crate::pantallas::ropa::rejilla::{boton_tonal, rejilla, ConPrendas};

/// Se guardó: el texto del aviso que muestra la página.
pub struct Guardado(pub &'static str);

pub struct EditarConjunto {
    datos: Entity<Datos>,
    id: String,
    nombre: Entity<Campo>,
    ocasion: Entity<Campo>,
    etiquetas: Entity<Campo>,
    busqueda: Entity<Campo>,
    elegidas: Vec<String>,
    categorias: Vec<String>,
    /// `None` es «Todas».
    categoria: Option<String>,
    medida: Medida,
    desplazamiento: UniformListScrollHandle,
}

impl EventEmitter<Cerrar> for EditarConjunto {}
impl EventEmitter<Guardado> for EditarConjunto {}

impl EditarConjunto {
    pub fn new(datos: Entity<Datos>, id: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let espacio = &datos.read(cx).espacio;
        let c = espacio.estado.conjuntos.iter().find(|c| c.id == id).cloned().unwrap_or_default();
        let categorias = espacio.categorias_editor_conjunto(&c.prendas);
        let mut campo = |texto: String, etiqueta: &'static str, pista: &'static str, cx: &mut Context<Self>| {
            let entidad = cx.new(|cx| Campo::new(texto, Estilo::campo(&tema), window, cx).etiqueta(etiqueta).pista(pista));
            cx.subscribe(&entidad, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
            entidad
        };
        let nombre = campo(c.nombre.clone(), "Nombre", "", cx);
        let ocasion = campo(c.ocasion.clone(), "Ocasión", "Diario, trabajo, cena…", cx);
        let etiquetas = campo(c.etiquetas.join(", "), "Etiquetas", "casual, verano, cómodo", cx);
        let busqueda = campo(String::new(), "Buscar prendas para añadir", "Buscar: pantalón beige, camisa azul…", cx);
        Self {
            datos,
            id: c.id.clone(),
            nombre,
            ocasion,
            etiquetas,
            busqueda,
            elegidas: c.prendas,
            categorias,
            categoria: None,
            medida: Medida::default(),
            desplazamiento: UniformListScrollHandle::new(),
        }
    }

    fn guardar(&mut self, cx: &mut Context<Self>) {
        if self.elegidas.is_empty() {
            return;
        }
        let id = self.id.clone();
        let datos = DatosConjunto {
            nombre: self.nombre.read(cx).texto().to_owned(),
            prendas: self.elegidas.clone(),
            ocasion: self.ocasion.read(cx).texto().to_owned(),
            etiquetas: separar_etiquetas(self.etiquetas.read(cx).texto()),
        };
        let mut quitado = None;
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| quitado = e.editar_conjunto(&id, &datos)));
        let texto = match quitado {
            Some(render) => {
                ropa_imagenes::borrar(&render);
                "Conjunto actualizado. El render se quitó porque cambiaron las prendas."
            }
            None => "Conjunto actualizado.",
        };
        cx.emit(Guardado(texto));
        cx.emit(Cerrar);
    }
}

impl ConPrendas for EditarConjunto {
    fn datos(&self) -> &Entity<Datos> {
        &self.datos
    }

    fn visibles(&self, cx: &App) -> Vec<String> {
        let consulta = self.busqueda.read(cx).texto().to_owned();
        self.datos.read(cx).espacio.prendas_para_anadir(&consulta, self.categoria.as_deref(), &self.elegidas).into_iter().map(|p| p.id.clone()).collect()
    }

    fn medida(&self) -> &Medida {
        &self.medida
    }

    fn accion(&self, prenda: &Prenda, tema: &Tema, cx: &Context<Self>) -> AnyElement {
        let id = prenda.id.clone();
        boton_tonal(format!("anadir-{id}"), i::ADD_CIRCLE_OUTLINE_ROUNDED, tema)
            .on_click(cx.listener(move |e, _, window, cx| {
                cx.stop_propagation();
                e.al_pulsar(&id, window, cx);
            }))
            .into_any_element()
    }

    fn al_pulsar(&mut self, id: &str, _: &mut Window, cx: &mut Context<Self>) {
        if !self.elegidas.iter().any(|e| e == id) {
            self.elegidas.push(id.to_owned());
        }
        cx.notify();
    }
}

impl Render for EditarConjunto {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let fila_nombre = div()
            .flex()
            .child(div().w(px(618.0)).child(marco::con_etiqueta(&tema, &self.nombre, None, window, cx)))
            .child(div().w(px(10.0)))
            .child(div().flex_1().child(marco::con_etiqueta(&tema, &self.ocasion, None, window, cx)));
        let contenido = div()
            .w(px(1040.0))
            .h(px(680.0))
            .flex()
            .flex_col()
            .child(fila_nombre)
            .child(div().h(px(10.0)).flex_none())
            .child(marco::con_etiqueta(&tema, &self.etiquetas, None, window, cx))
            .child(div().h(px(16.0)).flex_none())
            .child(div().flex().items_center().child(Texto::titulo_medio("En el conjunto", tema.texto_fuerte)).child(div().w(px(8.0))).child(chip::simple(
                "n-elegidas",
                self.elegidas.len().to_string(),
                &tema,
            )))
            .child(div().h(px(6.0)).flex_none())
            .child(tira(self, &tema, cx))
            .child(div().h(px(16.0)).flex_none())
            .child(marco::con_etiqueta(&tema, &self.busqueda, Some(i::SEARCH_ROUNDED), window, cx))
            .child(div().h(px(10.0)).flex_none())
            .child(categorias(self, &tema, cx))
            .child(div().h(px(10.0)).flex_none())
            .child(div().flex_1().min_h_0().child(disponibles(self, &tema, window, cx)));
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |_, cx| cx.emit(Cerrar));
        };
        let cancelar = boton::texto("cancelar-editar-conjunto", "Cancelar", &tema).on_click(cx.listener(|_, _, _, cx| cx.emit(Cerrar)));
        let tinta = if tema.oscuro { tema.m3_sobre_primario } else { argb(0xFFFF_FFFF) };
        let guardar = boton::relleno_de_color("guardar-conjunto", "Guardar cambios", tema.acento, tinta)
            .when(self.elegidas.is_empty(), |b| b.opacity(0.38).cursor_default())
            .on_click(cx.listener(|e, _, _, cx| e.guardar(cx)));
        Dialogo::new("Editar conjunto", contenido, cerrar).sin_ancho_maximo().accion(cancelar).accion(guardar)
    }
}

/// Prendas elegidas en tarjetas de 224 (o el aviso si no hay ninguna).
fn tira(e: &EditarConjunto, tema: &Tema, cx: &Context<EditarConjunto>) -> AnyElement {
    if e.elegidas.is_empty() {
        let aviso = Texto::cuerpo("Selecciona al menos una prenda del catálogo.", tema.texto_fuerte);
        return div()
            .relative()
            .h(px(104.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .child(borde_de_color(tema.borde_panel, 14.0))
            .child(aviso)
            .into_any_element();
    }
    let espacio = &e.datos.read(cx).espacio;
    // En el orden del armario, como `wardrobeItems.where(...)`.
    let elegidas = espacio.estado.prendas.iter().filter(|p| e.elegidas.contains(&p.id));
    let tarjetas = elegidas.map(|p| tarjeta(p, tema, cx));
    div().id("tira-conjunto").h(px(104.0)).flex_none().flex().gap(px(8.0)).overflow_x_scroll().children(tarjetas).into_any_element()
}

/// Tarjeta de 224 de una prenda elegida, con su botón para quitarla.
fn tarjeta(p: &Prenda, tema: &Tema, cx: &Context<EditarConjunto>) -> Div {
    let id = p.id.clone();
    let quitar = boton::de_icono(format!("quitar-{}", p.id), i::CLOSE_ROUNDED, tema.m3_variante).on_click(cx.listener(move |e, _, _, cx| {
        e.elegidas.retain(|x| *x != id);
        cx.notify();
    }));
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(p.nombre.clone(), tema.m3_sobre_menu).tam(16.0).max_lineas(2))
        .child(Texto::cuerpo(p.categoria.clone(), tema.m3_variante).una_linea());
    div()
        .relative()
        .w(px(224.0))
        .h_full()
        .flex_none()
        .flex()
        .items_center()
        .pl(px(8.0))
        .pr(px(2.0))
        .py(px(6.0))
        .rounded(px(18.0))
        .bg(tema.panel)
        .child(miniatura(p, tema))
        .child(div().w(px(16.0)))
        .child(textos)
        .child(quitar)
        .child(borde_de_color(tema.borde_panel, 18.0))
}

/// `_OutfitPickerImage`: 48 × 58.
fn miniatura(p: &Prenda, tema: &Tema) -> Div {
    let contenido = match imagen_ropa(p.ruta_miniatura()) {
        Some(ruta) => en_hueco(nitida(ruta).object_fit(ObjectFit::Contain).into_element()).into_any_element(),
        None => div().size_full().flex().items_center().justify_center().child(Icono::new(i::CHECKROOM_OUTLINED, tema.m3_icono)).into_any_element(),
    };
    div().w(px(48.0)).h(px(58.0)).flex_none().child(contenido)
}

/// `FilterChip` de «Todas» y cada categoría.
fn categorias(e: &EditarConjunto, tema: &Tema, cx: &Context<EditarConjunto>) -> impl IntoElement {
    let todas = chip::filtro("cat-todas", "Todas", None, e.categoria.is_none(), tema).on_click(cx.listener(|e, _, _, cx| {
        e.categoria = None;
        cx.notify();
    }));
    let resto = e.categorias.iter().map(|c| {
        let valor = c.clone();
        chip::filtro(format!("cat-{c}"), c.clone(), None, e.categoria.as_deref() == Some(c.as_str()), tema).on_click(cx.listener(move |e, _, _, cx| {
            e.categoria = Some(valor.clone());
            cx.notify();
        }))
    });
    div().id("categorias-editar-conjunto").h(px(38.0)).flex_none().flex().items_center().gap(px(7.0)).overflow_x_scroll().child(todas).children(resto)
}

fn disponibles(e: &mut EditarConjunto, tema: &Tema, window: &mut Window, cx: &mut Context<EditarConjunto>) -> AnyElement {
    if e.visibles(cx).is_empty() {
        let texto = if e.busqueda.read(cx).texto().trim().is_empty() {
            "No quedan prendas en esta categoría."
        } else {
            "No hay prendas que coincidan con la búsqueda."
        };
        return div().size_full().flex().items_center().justify_center().child(Texto::cuerpo(texto, tema.texto_fuerte)).into_any_element();
    }
    let desplazamiento = e.desplazamiento.clone();
    rejilla(e, "rejilla-editar-conjunto", &desplazamiento, window, cx).into_any_element()
}
