//! «Importar»: el menú con «Desde una dirección web» y «Desde un archivo
//! JSON», y la importación en segundo plano (`_importFromUrl`,
//! `_importFromFile` e `importRecipeFromUrl`).

use gpui_kit::{prelude::*, AnyElement, App, Context, PathPromptOptions, Window};
use todo_almacen::recetas::{descargar, importar_de_internet, FalloDescarga};
use todo_aplicacion::recetas::DatosReceta;
use todo_aplicacion::recetas_importar::{desde_json, desde_pagina, direccion};
use todo_ui_kit::iconos as i;
use todo_ui_kit::menu::{Menu, Opcion};

use super::PantallaRecetas;

pub(super) fn menu(p: &PantallaRecetas, cx: &Context<PantallaRecetas>) -> Option<AnyElement> {
    if !p.menu_importar {
        return None;
    }
    let yo = cx.weak_entity();
    let opcion = |texto: &'static str, icono: char, accion: fn(&mut PantallaRecetas, &mut Window, &mut Context<PantallaRecetas>)| {
        let yo = yo.clone();
        Opcion::new(texto, move |window: &mut Window, cx: &mut App| {
            let _ = yo.update(cx, |p, cx| {
                p.menu_importar = false;
                accion(p, window, cx);
                cx.notify();
            });
        })
        .con_icono(icono)
    };
    let opciones = vec![
        opcion("Desde una dirección web", i::LINK_ROUNDED, |p, window, cx| p.abrir_direccion(window, cx)),
        opcion("Desde un archivo JSON", i::DATA_OBJECT_ROUNDED, |p, _, cx| p.importar_archivo(cx)),
    ];
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| {
            p.menu_importar = false;
            cx.notify();
        });
    };
    Some(Menu::new(opciones, p.medida_importar.ancla(), cerrar).into_any_element())
}

/// Descarga la página y lee su receta.
fn receta_de(url: &str) -> Result<DatosReceta, String> {
    let url = direccion(url)?;
    let pagina = descargar(&url).map_err(|f| match f {
        FalloDescarga::Estado(c) => format!("No se pudo abrir la receta ({c})."),
        FalloDescarga::Red(e) => e,
    })?;
    desde_pagina(&String::from_utf8_lossy(&pagina), &url)
}

impl PantallaRecetas {
    /// Crea la receta importada; da su id y su título ya limpio.
    fn crear_importada(&mut self, d: DatosReceta, cx: &mut Context<Self>) -> (String, String) {
        let mut id = String::new();
        self.datos.update(cx, |datos, cx| datos.cambiar(cx, |e| id = e.crear_receta(d)));
        let titulo = self.datos.read(cx).espacio.receta(&id).map(|r| r.titulo.clone()).unwrap_or_default();
        (id, titulo)
    }

    fn terminar(&mut self, resultado: Result<String, String>, cx: &mut Context<Self>) {
        self.importando = false;
        let texto = match resultado {
            Ok(titulo) => format!("«{titulo}» se ha importado correctamente."),
            Err(error) => format!("No se pudo importar la receta: {error}"),
        };
        self.avisar(texto, false, cx);
    }

    /// `importRecipeFromUrl`: la receta y, si la página la da, su imagen
    /// (si la imagen falla, la receta se queda igual).
    pub(super) fn importar_direccion(&mut self, url: String, cx: &mut Context<Self>) {
        self.importando = true;
        cx.notify();
        cx.spawn(async move |pantalla, cx| {
            let leida = cx.background_executor().spawn(async move { receta_de(&url) }).await;
            let Ok(datos) = leida else {
                let _ = pantalla.update(cx, |p, cx| p.terminar(leida.map(|_| String::new()), cx));
                return;
            };
            let imagen = datos.fuente_imagen.clone();
            let Ok((id, titulo)) = pantalla.update(cx, |p, cx| p.crear_importada(datos, cx)) else { return };
            if !imagen.is_empty() {
                let clave = id.clone();
                let origen = imagen.clone();
                let copia = cx.background_executor().spawn(async move { importar_de_internet(&clave, &origen) }).await;
                if let Ok(g) = copia {
                    let _ = pantalla.update(cx, |p, cx| {
                        p.datos.update(cx, |d, cx| {
                            d.cambiar(cx, |e| {
                                e.poner_imagen_receta(&id, (&g.imagen, &g.miniatura, &g.sha), Some(&imagen));
                            })
                        });
                    });
                }
            }
            let _ = pantalla.update(cx, |p, cx| p.terminar(Ok(titulo), cx));
        })
        .detach();
    }

    /// `_importFromFile`: un `.json` con una receta.
    fn importar_archivo(&mut self, cx: &mut Context<Self>) {
        let opciones = PathPromptOptions { files: true, directories: false, multiple: false, prompt: None };
        let respuesta = cx.prompt_for_paths(opciones);
        cx.spawn(async move |pantalla, cx| {
            let Ok(Ok(Some(rutas))) = respuesta.await else { return };
            let Some(ruta) = rutas.into_iter().next() else { return };
            let _ = pantalla.update(cx, |p, cx| {
                let leida = std::fs::read_to_string(&ruta).map_err(|e| e.to_string()).and_then(|t| desde_json(&t));
                match leida {
                    Ok(d) => {
                        let (_, titulo) = p.crear_importada(d, cx);
                        p.terminar(Ok(titulo), cx);
                    }
                    Err(e) => p.terminar(Err(e), cx),
                }
            });
        })
        .detach();
    }
}
