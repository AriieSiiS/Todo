//! Mover logros entre grupos y crear grupos nuevos, con sus menús y diálogos.

use super::*;

impl PantallaBiblioteca {
    pub(super) fn con_logros(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut EstadoLogros)) {
        if let Some(f) = &mut self.ficha {
            cambio(&mut f.logros);
        }
        cx.notify();
    }

    /// `_assignMenu`: mueve el logro a otro grupo y lo guarda.
    pub(super) fn mover_logro(&mut self, logro: &str, grupo: &str, cx: &mut Context<Self>) {
        let Some(f) = &mut self.ficha else { return };
        let l = &mut f.logros;
        let Some(app) = l.datos.as_ref().map(|d| d.app) else { return };
        for (_, ids) in &mut l.grupos {
            ids.retain(|i| i != logro);
        }
        if grupo != BASE {
            match l.grupos.iter_mut().find(|(n, _)| n == grupo) {
                Some((_, ids)) => ids.push(logro.to_owned()),
                None => l.grupos.push((grupo.to_owned(), vec![logro.to_owned()])),
            }
        }
        l.grupos.retain(|(_, ids)| !ids.is_empty());
        let guardado = steam::guardar_grupos(app, &l.grupos);
        cx.notify();
        if guardado.is_err() {
            self.avisar("No se pudieron guardar los grupos de logros.", cx);
        }
    }

    pub(super) fn pedir_grupo_nuevo(&mut self, logro: String, window: &mut Window, cx: &mut Context<Self>) {
        let estilo = Estilo::campo(&Tema::actual(cx));
        let campo = cx.new(|cx| Campo::new("", estilo, window, cx).etiqueta("Nombre de la expansión"));
        cx.subscribe(&campo, |p, _, ev: &EventoCampo, cx| {
            if *ev == EventoCampo::Enviar {
                p.crear_grupo(cx);
            }
            cx.notify();
        })
        .detach();
        campo.update(cx, |c, cx| c.enfocar(window, cx));
        self.con_logros(cx, |l| l.nuevo = Some((logro, campo)));
    }

    pub(super) fn crear_grupo(&mut self, cx: &mut Context<Self>) {
        let Some((logro, campo)) = self.ficha.as_mut().and_then(|f| f.logros.nuevo.take()) else { return };
        let nombre = campo.read(cx).texto().trim().to_owned();
        if !nombre.is_empty() {
            self.mover_logro(&logro, &nombre, cx);
        }
        cx.notify();
    }
}

/// Menú del botón derecho: mover el logro a un grupo o crear uno.
pub(super) fn menu_grupos(estado: &EstadoLogros, id: &str, ancla: Ancla, yo: &WeakEntity<PantallaBiblioteca>) -> AnyElement {
    let id = id.to_owned();
    let yo = yo.clone();
    let actual = estado.datos.as_ref().and_then(|d| d.lista.iter().find(|l| l.id == id)).map_or(BASE, |l| estado.grupo_de(l)).to_owned();
    let mut opciones: Vec<Opcion> = estado
        .nombres()
        .into_iter()
        .map(|nombre| {
            let (yo, id, marcada) = (yo.clone(), id.clone(), nombre == actual);
            Opcion::new(nombre.clone(), move |_, cx| {
                let _ = yo.update(cx, |p, cx| {
                    p.con_logros(cx, |l| l.menu = None);
                    if !marcada {
                        p.mover_logro(&id, &nombre, cx);
                    }
                });
            })
            .marcada(marcada)
        })
        .collect();
    let (yo_nuevo, id_nuevo) = (yo.clone(), id.clone());
    opciones.push(
        Opcion::new("Nuevo grupo…", move |window, cx| {
            let _ = yo_nuevo.update(cx, |p, cx| {
                p.con_logros(cx, |l| l.menu = None);
                p.pedir_grupo_nuevo(id_nuevo.clone(), window, cx);
            });
        })
        .con_separador(),
    );
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| p.con_logros(cx, |l| l.menu = None));
    };
    Menu::new(opciones, ancla, cerrar).sobre(PRIORIDAD + 2).into_any_element()
}

/// «Nuevo grupo de logros» con su campo.
pub(super) fn dialogo_nuevo(campo: &Entity<Campo>, window: &Window, cx: &Context<PantallaBiblioteca>) -> AnyElement {
    let yo = cx.weak_entity();
    let tema = Tema::actual(cx);
    let cerrar: dialogo::Accion = {
        let yo = yo.clone();
        Rc::new(move |_, cx| {
            let _ = yo.update(cx, |p, cx| p.con_logros(cx, |l| l.nuevo = None));
        })
    };
    let cancelar = {
        let cerrar = cerrar.clone();
        boton::texto("cancelar-grupo", "Cancelar", &tema).on_click(move |_, w, cx| cerrar(w, cx))
    };
    let crear = boton::relleno("crear-grupo", &tema).child(boton::etiqueta("Crear", tema.m3_sobre_primario)).on_click(move |_, _, cx| {
        let _ = yo.update(cx, |p, cx| p.crear_grupo(cx));
    });
    let contenido = marco::con_etiqueta(&tema, campo, None, window, cx);
    Dialogo::new("Nuevo grupo de logros", contenido, move |w, cx| cerrar(w, cx)).accion(cancelar).accion(crear).prioridad(PRIORIDAD + 2).into_any_element()
}

/// El menú de grupos y el diálogo de un grupo nuevo.
pub fn capas(estado: &EstadoLogros, window: &Window, cx: &Context<PantallaBiblioteca>) -> Vec<AnyElement> {
    let yo = cx.weak_entity();
    let mut capas: Vec<AnyElement> = estado.menu.iter().map(|(id, ancla)| menu_grupos(estado, id, *ancla, &yo)).collect();
    capas.extend(estado.nuevo.iter().map(|(_, campo)| dialogo_nuevo(campo, window, cx)));
    capas
}
