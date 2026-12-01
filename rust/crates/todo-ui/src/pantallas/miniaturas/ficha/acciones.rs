//! Acciones de la ficha: menús, diálogos, confirmaciones, cambios en la
//! caja, fotos nuevas y avisos.

use std::path::Path;
use std::rc::Rc;

use gpui_kit::{prelude::*, AnyElement, App, AppContext, Context, Entity, PathPromptOptions, Window};
use todo_almacen::{imagenes, ropa_imagenes};
use todo_aplicacion::miniaturas::nuevo_id_foto;
use todo_dominio::miniaturas::{CajaMiniaturas, EstadoMiniatura};
use todo_ui_kit::dialogo::Accion;
use todo_ui_kit::menu::{Ancla, Menu, Opcion};
use todo_ui_kit::Tema;

use super::dialogos::{DialogoPaso, DialogoPintura, NuevaPintura, PasoGuardado};
use super::Ficha;
use crate::editores::Cerrar;
use crate::pantallas::miniaturas::comun::SECCION;
use crate::pantallas::miniaturas::dialogos::{confirmacion, PedirTexto, Respuesta};

/// Lo que hace una opción de menú.
type Hacer = Rc<dyn Fn(&mut Ficha, &mut Window, &mut Context<Ficha>)>;

/// Lo que se borra o se quita si se confirma.
pub(super) enum Confirmar {
    QuitarPintura(usize, String),
    EliminarPaso(usize, String),
    QuitarFigura(String, String),
    EliminarFoto(String),
}

/// Para qué se pide un texto.
pub(super) enum ParaTexto {
    NombreFigura(String),
    PieFoto(String),
}

pub(super) enum Abierto {
    Pintura(Entity<DialogoPintura>),
    Paso(Entity<DialogoPaso>),
    Texto(Entity<PedirTexto>, ParaTexto),
    Confirmar(Confirmar),
}

pub(super) enum MenuAbierto {
    /// «Más opciones» del paso de pintura.
    Paso,
    /// «Más opciones» de una figura.
    Figura(String),
    /// «Marcar todas».
    Todas,
}

impl Ficha {
    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut todo_aplicacion::Espacio, &str)) {
        let caja = self.caja.clone();
        self.datos.update(cx, |d, cx| d.cambiar(cx, |e| cambio(e, &caja)));
    }

    pub(super) fn alternar_pintura(&mut self, indice: usize, cx: &mut Context<Self>) {
        self.cambiar(cx, |e, c| e.alternar_pintura(c, indice));
    }

    pub(super) fn anadir_figura(&mut self, cx: &mut Context<Self>) {
        self.cambiar(cx, |e, c| e.anadir_figura(c));
    }

    pub(super) fn poner_estado(&mut self, figura: &str, estado: EstadoMiniatura, cx: &mut Context<Self>) {
        self.cambiar(cx, |e, c| e.poner_estado_figura(c, figura, estado));
    }

    pub(super) fn abrir_menu(&mut self, menu: MenuAbierto, cx: &mut Context<Self>) {
        self.menu = Some(menu);
        cx.notify();
    }

    fn cerrar_dialogo(&mut self, cx: &mut Context<Self>) {
        self.abierto = None;
        cx.notify();
    }

    pub(super) fn confirmar(&mut self, que: Confirmar, cx: &mut Context<Self>) {
        self.abierto = Some(Abierto::Confirmar(que));
        cx.notify();
    }

    fn confirmado(&mut self, cx: &mut Context<Self>) {
        let Some(Abierto::Confirmar(que)) = self.abierto.take() else { return };
        match que {
            Confirmar::QuitarPintura(n, _) => self.cambiar(cx, |e, c| e.quitar_pintura(c, n)),
            Confirmar::EliminarPaso(n, _) => {
                self.cambiar(cx, |e, c| e.quitar_paso(c, n));
                self.paso_pintura = n.saturating_sub(1);
            }
            Confirmar::QuitarFigura(id, _) => self.cambiar(cx, |e, c| e.quitar_figura(c, &id)),
            Confirmar::EliminarFoto(id) => {
                let mut rutas = Vec::new();
                self.cambiar(cx, |e, c| rutas = e.quitar_foto(c, &id));
                rutas.iter().for_each(|r| imagenes::borrar(SECCION, r));
                self.visor = None;
            }
        }
        cx.notify();
    }

    /// «Añadir pintura».
    pub(super) fn abrir_pintura(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dialogo = cx.new(|cx| DialogoPintura::new(window, cx));
        cx.subscribe(&dialogo, |f, _, _: &Cerrar, cx| f.cerrar_dialogo(cx)).detach();
        cx.subscribe(&dialogo, |f, _, ev: &NuevaPintura, cx| {
            let (nombre, tipo) = (ev.nombre.clone(), ev.tipo.clone());
            f.abierto = None;
            f.cambiar(cx, |e, c| e.anadir_pintura(c, &nombre, &tipo));
        })
        .detach();
        self.abierto = Some(Abierto::Pintura(dialogo));
        cx.notify();
    }

    /// «Añadir paso» (`None`) o «Editar paso».
    pub(super) fn abrir_paso(&mut self, indice: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(caja) = self.datos_caja(cx) else { return };
        let inicial = indice.and_then(|n| caja.guia.get(n).cloned());
        let pinturas = caja.pinturas.iter().map(|p| p.nombre.clone()).collect();
        let dialogo = cx.new(|cx| DialogoPaso::new(inicial, pinturas, window, cx));
        cx.subscribe(&dialogo, |f, _, _: &Cerrar, cx| f.cerrar_dialogo(cx)).detach();
        cx.subscribe(&dialogo, move |f, _, ev: &PasoGuardado, cx| {
            let paso = ev.0.clone();
            f.abierto = None;
            f.cambiar(cx, |e, c| e.guardar_paso(c, paso, indice));
        })
        .detach();
        self.abierto = Some(Abierto::Paso(dialogo));
        cx.notify();
    }

    fn pedir_texto(&mut self, (titulo, etiqueta, inicial): (&'static str, &'static str, &str), para: ParaTexto, window: &mut Window, cx: &mut Context<Self>) {
        let dialogo = cx.new(|cx| PedirTexto::new(titulo, etiqueta, inicial, window, cx));
        cx.subscribe(&dialogo, |f, _, ev: &Respuesta, cx| {
            let Some(Abierto::Texto(_, para)) = f.abierto.take() else { return };
            if let Respuesta::Texto(texto) = ev {
                match para {
                    ParaTexto::NombreFigura(id) => f.cambiar(cx, |e, c| e.renombrar_figura(c, &id, texto)),
                    ParaTexto::PieFoto(id) => f.cambiar(cx, |e, c| e.cambiar_pie(c, &id, texto)),
                }
            }
            cx.notify();
        })
        .detach();
        self.abierto = Some(Abierto::Texto(dialogo, para));
        cx.notify();
    }

    pub(super) fn editar_pie(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.foto_actual(cx) else { return };
        let pie = self.datos_caja(cx).and_then(|c| c.fotos.iter().find(|f| f.id == id).map(|f| f.pie.clone())).unwrap_or_default();
        self.pedir_texto(("Pie de foto", "Pie de foto", &pie), ParaTexto::PieFoto(id), window, cx);
    }

    /// `SnackBar` de 4 segundos.
    fn avisar(&mut self, texto: impl Into<String>, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |(_, n)| n + 1);
        self.aviso = Some((texto.into(), numero));
        cx.notify();
        cx.spawn(async move |ficha, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = ficha.update(cx, |f, cx| {
                if f.aviso.as_ref().is_some_and(|(_, n)| *n == numero) {
                    f.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// «Añadir fotos»: varias imágenes a la vez; avisa de las que fallan.
    pub(super) fn anadir_fotos(&mut self, cx: &mut Context<Self>) {
        if self.importando {
            return;
        }
        let opciones = PathPromptOptions { files: true, directories: false, multiple: true, prompt: None };
        let respuesta = cx.prompt_for_paths(opciones);
        let caja = self.caja.clone();
        cx.spawn(async move |ficha, cx| {
            let Some(rutas) = respuesta.await.ok().and_then(Result::ok).flatten().filter(|r| !r.is_empty()) else { return };
            let _ = ficha.update(cx, |f, cx| {
                f.importando = true;
                cx.notify();
            });
            let mut fallos = 0;
            for ruta in rutas {
                let caja = caja.clone();
                let guardada = cx.background_executor().spawn(async move { importar_foto(&caja, &ruta) }).await;
                match guardada {
                    Some((id, g)) => {
                        let _ = ficha.update(cx, |f, cx| f.cambiar(cx, |e, c| e.anadir_foto(c, &id, &g.imagen, &g.miniatura)));
                    }
                    None => fallos += 1,
                }
            }
            let _ = ficha.update(cx, |f, cx| {
                f.importando = false;
                match fallos {
                    0 => cx.notify(),
                    1 => f.avisar("No se pudo añadir una foto.", cx),
                    n => f.avisar(format!("No se pudieron añadir {n} fotos."), cx),
                }
            });
        })
        .detach();
    }

    pub(super) fn dibujar_menu(&self, caja: &CajaMiniaturas, cx: &mut Context<Self>) -> Option<AnyElement> {
        let menu = self.menu.as_ref()?;
        let yo = cx.weak_entity();
        // Cada opción cierra el menú y hace lo suyo.
        let opcion = |texto: String, hacer: Hacer| {
            let yo = yo.clone();
            Opcion::new(texto, move |window, cx: &mut App| {
                let hacer = hacer.clone();
                let _ = yo.update(cx, |f, cx| {
                    f.menu = None;
                    hacer(f, window, cx);
                    cx.notify();
                });
            })
        };
        let (opciones, ancla) = self.opciones_menu(menu, caja)?;
        let opciones = opciones.into_iter().map(|(texto, hacer)| opcion(texto, hacer)).collect();
        let cerrar = yo.clone();
        Some(
            Menu::new(opciones, ancla, move |_, cx| {
                let _ = cerrar.update(cx, |f, cx| {
                    f.menu = None;
                    cx.notify();
                });
            })
            .into_any_element(),
        )
    }

    /// Opciones del menú abierto y dónde se ancla.
    fn opciones_menu(&self, menu: &MenuAbierto, caja: &CajaMiniaturas) -> Option<(Vec<(String, Hacer)>, Ancla)> {
        Some(match menu {
            MenuAbierto::Paso => (self.opciones_paso(caja), self.boton_paso.ancla()),
            MenuAbierto::Todas => {
                let o = EstadoMiniatura::TODOS
                    .iter()
                    .copied()
                    .map(|estado| {
                        let hacer: Hacer = Rc::new(move |f, _, cx| f.cambiar(cx, |e, c| e.poner_estado_todas(c, estado)));
                        (format!("Todas: {}", estado.etiqueta().to_lowercase()), hacer)
                    })
                    .collect();
                (o, self.boton_todas.ancla())
            }
            MenuAbierto::Figura(id) => (opciones_figura(caja, id), self.botones_figura.borrow().get(id)?.ancla()),
        })
    }

    /// Editar, añadir, subir, bajar y eliminar el paso elegido.
    fn opciones_paso(&self, caja: &CajaMiniaturas) -> Vec<(String, Hacer)> {
        let n = self.paso_pintura;
        let titulo = caja.guia.get(n).map(|p| p.titulo.clone()).unwrap_or_default();
        let mut o: Vec<(String, Hacer)> = vec![
            ("Editar paso".into(), Rc::new(move |f, w, cx| f.abrir_paso(Some(n), w, cx))),
            ("Añadir paso al final".into(), Rc::new(|f, w, cx| f.abrir_paso(None, w, cx))),
        ];
        if n > 0 {
            o.push(("Subir".into(), Rc::new(move |f, _, cx| f.mover_paso(n, -1, cx))));
        }
        if n + 1 < caja.guia.len() {
            o.push(("Bajar".into(), Rc::new(move |f, _, cx| f.mover_paso(n, 1, cx))));
        }
        o.push(("Eliminar".into(), Rc::new(move |f, _, cx| f.confirmar(Confirmar::EliminarPaso(n, titulo.clone()), cx))));
        o
    }

    fn mover_paso(&mut self, indice: usize, desplazamiento: isize, cx: &mut Context<Self>) {
        self.cambiar(cx, |e, c| e.mover_paso(c, indice, desplazamiento));
        self.paso_pintura = indice.saturating_add_signed(desplazamiento);
    }

    pub(super) fn dibujar_abierto(&self, tema: &Tema, cx: &mut Context<Self>) -> Option<AnyElement> {
        Some(match self.abierto.as_ref()? {
            Abierto::Pintura(d) => d.clone().into_any_element(),
            Abierto::Paso(d) => d.clone().into_any_element(),
            Abierto::Texto(d, _) => d.clone().into_any_element(),
            Abierto::Confirmar(que) => {
                let (titulo, texto, accion) = match que {
                    Confirmar::QuitarPintura(_, n) => ("Quitar pintura", format!("Se quitará «{n}» de la lista."), "Quitar"),
                    Confirmar::EliminarPaso(_, t) => ("Eliminar paso", format!("Se borrará «{t}»."), "Eliminar"),
                    Confirmar::QuitarFigura(_, n) => ("Quitar figura", format!("Se quitará «{n}» de la caja."), "Quitar"),
                    Confirmar::EliminarFoto(_) => ("Eliminar foto", "Se borrará esta foto.".to_owned(), "Eliminar"),
                };
                let (yo, yo2) = (cx.weak_entity(), cx.weak_entity());
                let no: Accion = Rc::new(move |_, cx: &mut App| {
                    let _ = yo.update(cx, |f, cx| f.cerrar_dialogo(cx));
                });
                let si: Accion = Rc::new(move |_, cx: &mut App| {
                    let _ = yo2.update(cx, |f, cx| f.confirmado(cx));
                });
                confirmacion(titulo, texto, accion, tema, (no, si)).into_any_element()
            }
        })
    }
}

/// Copia una foto (png, jpg o webp) a la carpeta de la sección con un id nuevo.
fn importar_foto(caja: &str, ruta: &Path) -> Option<(String, ropa_imagenes::Guardada)> {
    let extension = ruta.extension().and_then(|e| e.to_str()).map(str::to_lowercase).unwrap_or_default();
    if !["png", "jpg", "jpeg", "webp"].contains(&extension.as_str()) {
        return None;
    }
    let id = nuevo_id_foto();
    let guardada = std::fs::read(ruta).ok().and_then(|b| imagenes::importar(SECCION, &format!("{caja}-{id}"), &b).ok())?;
    Some((id, guardada))
}

/// «Cambiar nombre» y «Quitar» de una figura.
fn opciones_figura(caja: &CajaMiniaturas, id: &str) -> Vec<(String, Hacer)> {
    let nombre = caja.figuras.iter().find(|f| f.id == id).map(|f| f.nombre.clone()).unwrap_or_default();
    let (id1, id2, nombre1) = (id.to_owned(), id.to_owned(), nombre.clone());
    vec![
        ("Cambiar nombre".into(), Rc::new(move |f, w, cx| f.pedir_texto(("Cambiar nombre", "Nombre", &nombre1), ParaTexto::NombreFigura(id1.clone()), w, cx))),
        ("Quitar".into(), Rc::new(move |f, _, cx| f.confirmar(Confirmar::QuitarFigura(id2.clone(), nombre.clone()), cx))),
    ]
}
