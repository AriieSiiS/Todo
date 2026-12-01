//! Menús de Gastos (mes, año, filtros y «Más opciones» de un pago fijo) y
//! los diálogos pequeños: «Nueva categoría financiera», «Nuevo método de
//! pago» y «Eliminar pago fijo».

use std::rc::Rc;

use chrono::Datelike;
use gpui_kit::{div, prelude::*, px, AnyElement, App, AppContext, Context, WeakEntity, Window};
use todo_aplicacion::gastos::nombre_mes;
use todo_ui_kit::campo::{Campo, Estilo};
use todo_ui_kit::desplegable::{self, Opcion as OpcionLista};
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::menu::{Menu, Opcion};
use todo_ui_kit::{boton, marco, Tema};

use super::{MenuGastos, PantallaGastos, PRIORIDAD};

/// Qué se crea con el diálogo del nombre.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Nombre {
    Categoria,
    Metodo,
}

impl PantallaGastos {
    pub(super) fn abrir_nombre(&mut self, que: Nombre, window: &mut Window, cx: &mut Context<Self>) {
        let tema = Tema::actual(cx);
        let campo = cx.new(|cx| Campo::new("", Estilo::campo(&tema), window, cx).etiqueta("Nombre"));
        campo.update(cx, |c, cx| c.enfocar(window, cx));
        self.nombre = Some((que, campo));
        cx.notify();
    }

    fn cerrar_dialogos(&mut self, cx: &mut Context<Self>) {
        self.nombre = None;
        self.borrar = None;
        cx.notify();
    }

    /// «Crear»: sin nombre no hace nada.
    fn crear_nombre(&mut self, cx: &mut Context<Self>) {
        let Some((que, campo)) = self.nombre.clone() else { return };
        let texto = campo.read(cx).texto().trim().to_owned();
        if texto.is_empty() {
            return;
        }
        self.nombre = None;
        self.cambiar(cx, |e| match que {
            Nombre::Categoria => e.crear_categoria_gasto(&texto),
            Nombre::Metodo => e.crear_metodo_pago(&texto),
        });
    }

    fn cerrar_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        cx.notify();
    }
}

/// Acción que solo cierra (`Navigator.pop`).
fn cerrar_con(yo: gpui_kit::WeakEntity<PantallaGastos>) -> impl Fn(&mut Window, &mut App) + 'static {
    move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| p.cerrar_dialogos(cx));
    }
}

pub(super) fn nombre(p: &PantallaGastos, tema: &Tema, window: &mut Window, cx: &mut Context<PantallaGastos>) -> Option<AnyElement> {
    let (que, campo) = p.nombre.as_ref()?;
    let (titulo, ancho) = match que {
        Nombre::Categoria => ("Nueva categoría financiera", 420.0),
        Nombre::Metodo => ("Nuevo método de pago", 280.0),
    };
    let contenido = div().w(px(ancho)).child(marco::con_etiqueta(tema, campo, None, window, cx));
    let cancelar = boton::texto("nombre-cancelar", "Cancelar", tema).on_click(cx.listener(|p, _, _, cx| p.cerrar_dialogos(cx)));
    let crear = boton::relleno("nombre-crear", tema)
        .child(boton::etiqueta("Crear", boton::tinta_relleno(tema)))
        .on_click(cx.listener(|p, _, _, cx| p.crear_nombre(cx)));
    let dialogo = Dialogo::new(titulo, contenido, cerrar_con(cx.weak_entity())).accion(cancelar).accion(crear).prioridad(PRIORIDAD);
    Some(dialogo.into_any_element())
}

/// «Eliminar pago fijo»: los gastos ya registrados se conservan.
pub(super) fn borrar(p: &PantallaGastos, tema: &Tema, cx: &mut Context<PantallaGastos>) -> Option<AnyElement> {
    let id = p.borrar.clone()?;
    let nombre = p.espacio(cx).pago_fijo(&id)?.nombre.clone();
    let texto = dialogo::texto(format!("Se eliminará «{nombre}». Los gastos ya registrados se conservan."), tema);
    let cancelar = boton::texto("borrar-fijo-cancelar", "Cancelar", tema).on_click(cx.listener(|p, _, _, cx| p.cerrar_dialogos(cx)));
    let eliminar =
        boton::relleno("borrar-fijo", tema).child(boton::etiqueta("Eliminar", boton::tinta_relleno(tema))).on_click(cx.listener(move |p, _, _, cx| {
            p.borrar = None;
            p.cambiar(cx, |e| e.borrar_pago_fijo(&id));
        }));
    let dialogo = Dialogo::new("Eliminar pago fijo", texto, cerrar_con(cx.weak_entity())).accion(cancelar).accion(eliminar).prioridad(PRIORIDAD);
    Some(dialogo.into_any_element())
}

/// El menú abierto, dibujado en la raíz de la pantalla.
pub(super) fn menu(p: &PantallaGastos, cx: &mut Context<PantallaGastos>) -> Option<AnyElement> {
    let yo = cx.weak_entity();
    match p.menu.clone()? {
        MenuGastos::Mes => {
            let opciones = (1..=12).map(|m| Opcion::new(nombre_mes(m), elegir(&yo, move |p| p.mes = m))).collect();
            Some(Menu::new(opciones, p.medida_mes.ancla(), cerrar(&yo)).desplazado(0.0, Some(p.mes as usize - 1)).into_any_element())
        }
        MenuGastos::Anio => {
            let actual = chrono::Local::now().year();
            let anios: Vec<i32> = (actual - 3..=actual + 3).collect();
            let elegida = anios.iter().position(|a| *a == p.anio);
            let opciones = anios.iter().map(|&a| Opcion::new(a.to_string(), elegir(&yo, move |p| p.anio = a))).collect();
            Some(Menu::new(opciones, p.medida_anio.ancla(), cerrar(&yo)).desplazado(0.0, elegida).into_any_element())
        }
        MenuGastos::Categoria | MenuGastos::Metodo => Some(lista_filtro(p, cx)),
        MenuGastos::Fijo(id) => menu_fijo(p, &yo, id),
    }
}

/// Cierra el menú abierto.
fn cerrar(yo: &WeakEntity<PantallaGastos>) -> impl Fn(&mut Window, &mut App) + 'static {
    let yo = yo.clone();
    move |_, cx| {
        let _ = yo.update(cx, |p, cx| p.cerrar_menu(cx));
    }
}

/// Aplica `cambio` y cierra el menú.
fn elegir(yo: &WeakEntity<PantallaGastos>, cambio: impl Fn(&mut PantallaGastos) + 'static) -> impl Fn(&mut Window, &mut App) + 'static {
    let yo = yo.clone();
    move |_, cx| {
        let _ = yo.update(cx, |p, cx| {
            cambio(p);
            p.cerrar_menu(cx);
        });
    }
}

/// «Más opciones» de un pago fijo: Editar y Eliminar.
fn menu_fijo(p: &PantallaGastos, yo: &WeakEntity<PantallaGastos>, id: String) -> Option<AnyElement> {
    let medida = p.medidas_fijos.get(&id)?.clone();
    let editar = {
        let (yo, id) = (yo.clone(), id.clone());
        move |w: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |p, cx| {
                p.menu = None;
                p.abrir_pago(Some(id.clone()), w, cx);
            });
        }
    };
    let eliminar = elegir(yo, move |p| p.borrar = Some(id.clone()));
    let opciones = vec![Opcion::new("Editar", editar), Opcion::new("Eliminar", eliminar)];
    Some(Menu::new(opciones, medida.ancla(), cerrar(yo)).into_any_element())
}

/// Lista desplegable del filtro de categoría o de método («Todas»/«Todos»).
fn lista_filtro(p: &PantallaGastos, cx: &mut Context<PantallaGastos>) -> AnyElement {
    let categoria = p.menu == Some(MenuGastos::Categoria);
    let e = p.espacio(cx);
    let (primera, ids): (&str, Vec<(String, String)>) = if categoria {
        ("Todas", e.estado.categorias_gasto.iter().map(|c| (c.id.clone(), c.nombre.clone())).collect())
    } else {
        ("Todos", e.estado.metodos_pago.iter().map(|m| (m.id.clone(), m.nombre.clone())).collect())
    };
    let actual = if categoria { &p.categoria } else { &p.metodo };
    let elegida = actual.as_ref().and_then(|a| ids.iter().position(|(id, _)| id == a)).map_or(0, |n| n + 1);
    let opciones = std::iter::once(OpcionLista::texto(primera)).chain(ids.iter().map(|(_, n)| OpcionLista::texto(n.clone()))).collect();
    let medida = if categoria { &p.medida_categoria } else { &p.medida_metodo };
    let yo = cx.weak_entity();
    let al_elegir = {
        let yo = yo.clone();
        Rc::new(move |n: usize, _: &mut Window, cx: &mut App| {
            let valor = n.checked_sub(1).and_then(|i| ids.get(i)).map(|(id, _)| id.clone());
            let _ = yo.update(cx, |p, cx| {
                if categoria {
                    p.categoria = valor;
                } else {
                    p.metodo = valor;
                }
                p.cerrar_menu(cx);
            });
        })
    };
    let cerrar = Rc::new(move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| p.cerrar_menu(cx));
    });
    desplegable::Menu::new(opciones, elegida, medida.limites(), al_elegir, cerrar).into_any_element()
}
