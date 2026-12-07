//! Lo que dibuja Biblioteca: la página, sus capas y el buscador.

use super::*;

impl Render for PantallaBiblioteca {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !cx.has_active_drag() {
            if let Some(d) = &mut self.colecciones.detalle {
                d.arrastre = None;
            }
        }
        let tema = Tema::actual(cx);
        let areas: Vec<Area> = self.datos.read(cx).espacio.pestanas_visibles(Seccion::Biblioteca).into_iter().filter_map(Area::de_id).collect();
        if !areas.contains(&self.area) {
            self.area = areas.first().copied().unwrap_or(Area::Biblioteca);
        }
        let estados = (self.area != Area::Colecciones).then(|| div().pt(px(12.0)).child(cabecera::estados(self, &tema, cx)));
        let menu = self.menu.clone().and_then(|(m, ancla)| barra::menu(self, &m, ancla, cx));
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(cabecera::cabecera(self, &tema, cx))
            .child(div().h(px(6.0)).flex_none())
            .child(cabecera::pestanas(self.area, &areas, &tema, cx))
            .children(estados)
            .child(div().h(px(14.0)).flex_none())
            .child(div().flex_1().min_h_0().child(self.cuerpo(&tema, window, cx)))
            .children(menu)
            .children(lista_tipo::dialogo(self, window, cx))
            .children(citas_cabecera::capas(self, window, cx))
            .children(anual::capas(self, window, cx))
            .children(colecciones::capas(self, window, cx))
            .children(club::capas(self, window, cx))
            .children(wrapped::capas(self, window, cx))
            .children(ficha_ui::capas(self, window, cx))
            .children(acciones::capas(self, window, cx))
            .children(self.elegir_wiki.clone())
            .children(self.editor.clone())
            .children(self.dibujar_aviso(cx))
    }
}

pub(super) fn buscador(window: &mut Window, cx: &mut Context<PantallaBiblioteca>) -> Entity<Campo> {
    let tema = Tema::actual(cx);
    let campo = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx));
    cx.subscribe(&campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
    campo
}

/// Logros guardados por Flutter de los juegos con enlace a Steam.
pub(super) fn logros_guardados(espacio: &Espacio) -> HashMap<String, (usize, usize)> {
    let juegos = espacio.estado.biblioteca.iter().filter(|e| e.tipo == TipoBiblioteca::Juego);
    juegos.filter_map(|e| Some((e.id.clone(), todo_almacen::steam::logros(e.enlace.as_deref()?)?))).collect()
}
