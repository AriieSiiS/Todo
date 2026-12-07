//! Guardar el artículo y copiar su imagen y sus PDF a la carpeta de Hogar.

use super::*;

impl EditorObjeto {
    pub(super) fn texto(campo: &Entity<Campo>, cx: &App) -> String {
        campo.read(cx).texto().to_owned()
    }

    /// Lo escrito en el formulario, listo para guardar.
    pub(super) fn datos_objeto(&self, categoria: String, precio: Option<f64>, cx: &Context<Self>) -> DatosObjeto {
        DatosObjeto {
            nombre: Self::texto(&self.campos.nombre, cx),
            categoria,
            marca: Self::texto(&self.campos.marca, cx),
            modelo: Self::texto(&self.campos.modelo, cx),
            serie: Self::texto(&self.campos.serie, cx),
            ubicacion: Self::texto(&self.campos.ubicacion, cx),
            tienda: Self::texto(&self.campos.tienda, cx),
            precio,
            compra: self.compra,
            garantia: self.garantia,
            manual_web: Self::texto(&self.campos.manual_web, cx),
            etiquetas: leer_etiquetas(&Self::texto(&self.campos.etiquetas, cx)),
            notas: Self::texto(&self.campos.notas, cx),
        }
    }

    /// Copia la foto y los PDF nuevos a la carpeta de Hogar, los enlaza con
    /// el objeto `id` y cierra el editor.
    pub(super) fn importar_archivos(
        &mut self,
        id: String,
        (nueva, manual, factura): (Option<Nueva>, Option<PathBuf>, Option<PathBuf>),
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |editor, cx| {
            let clave = id.clone();
            let resultado = cx.background_executor().spawn(async move { importar(&clave, nueva, manual, factura) }).await;
            let _ = editor.update(cx, |e, cx| {
                let mut sobrantes = Vec::new();
                e.datos.update(cx, |d, cx| {
                    d.cambiar(cx, |es| {
                        if let Some((imagen, miniatura, sha)) = &resultado.imagen {
                            sobrantes.extend(es.poner_imagen_hogar(&id, imagen, miniatura, sha));
                        }
                        for (documento, ruta) in &resultado.documentos {
                            sobrantes.extend(es.poner_documento_hogar(&id, *documento, ruta));
                        }
                    })
                });
                sobrantes.iter().for_each(|r| imagenes::borrar(SECCION, r));
                if let Some(error) = resultado.error {
                    cx.emit(Aviso(format!("La ficha se guardó, pero no se pudo importar un recurso: {error}")));
                }
                e.guardando = false;
                cx.emit(Cerrar);
            });
        })
        .detach();
    }

    /// `_save`: valida, guarda la ficha y después la imagen y los PDF (en
    /// segundo plano). Si algo de eso falla, la ficha ya está guardada.
    pub(super) fn guardar(&mut self, cx: &mut Context<Self>) {
        let texto_precio = Self::texto(&self.campos.precio, cx).trim().to_owned();
        let categoria = if self.editando() { self.categoria_elegida.clone() } else { Self::texto(&self.campos.categoria, cx) };
        self.errores = Errores {
            nombre: Self::texto(&self.campos.nombre, cx).trim().is_empty(),
            categoria: categoria.trim().is_empty(),
            precio: !texto_precio.is_empty() && leer_precio(&texto_precio).is_none(),
        };
        if self.errores.nombre || self.errores.categoria || self.errores.precio || self.guardando {
            cx.notify();
            return;
        }
        let datos = self.datos_objeto(categoria, leer_precio(&texto_precio), cx);
        let mut id = self.id.clone().unwrap_or_default();
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match &self.id {
                Some(actual) => e.editar_objeto_hogar(actual, &datos),
                None => id = e.crear_objeto_hogar(&datos),
            })
        });
        let (nueva, manual, factura) = (self.nueva.clone(), self.manual.clone(), self.factura.clone());
        if nueva.is_none() && manual.is_none() && factura.is_none() {
            cx.emit(Cerrar);
            return;
        }
        self.id = Some(id.clone());
        self.guardando = true;
        cx.notify();
        self.importar_archivos(id, (nueva, manual, factura), cx);
    }
}

/// Lo que se copió a la carpeta de Hogar.
pub(super) struct Importado {
    imagen: Option<(String, String, String)>,
    documentos: Vec<(Documento, String)>,
    /// El primer error; lo anterior a él ya quedó guardado.
    error: Option<String>,
}

pub(super) fn importar(id: &str, nueva: Option<Nueva>, manual: Option<PathBuf>, factura: Option<PathBuf>) -> Importado {
    let mut hecho = Importado { imagen: None, documentos: Vec::new(), error: None };
    if let Some(nueva) = nueva {
        match imagenes::importar(SECCION, id, &nueva.bytes) {
            Ok(g) => hecho.imagen = Some((g.imagen, g.miniatura, g.sha)),
            Err(e) => {
                hecho.error = Some(e.to_string());
                return hecho;
            }
        }
    }
    for (documento, ruta) in [(Documento::Manual, manual), (Documento::Factura, factura)] {
        let Some(ruta) = ruta else { continue };
        let copia = std::fs::read(&ruta)
            .map_err(|_| "No se encuentra el documento.".to_owned())
            .and_then(|bytes| imagenes::importar_pdf(SECCION, id, documento.carpeta(), &bytes));
        match copia {
            Ok(relativa) => hecho.documentos.push((documento, relativa)),
            Err(e) => {
                hecho.error = Some(e);
                return hecho;
            }
        }
    }
    hecho
}
