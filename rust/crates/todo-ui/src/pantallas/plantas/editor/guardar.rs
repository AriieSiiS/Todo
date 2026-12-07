//! Guardar la planta, su imagen y sus rutinas.

use super::*;

impl EditorPlanta {
    /// `_save`: valida, guarda la ficha (y sus tareas) y después la imagen
    /// en segundo plano. Si la imagen falla, la ficha ya está guardada.
    pub(super) fn guardar(&mut self, cx: &mut Context<Self>) {
        if self.guardando {
            return;
        }
        self.sin_nombre = self.texto(C::Nombre, cx).is_empty();
        for r in &mut self.rutinas {
            r.sin_titulo = r.titulo.read(cx).texto().trim().is_empty();
        }
        if self.sin_nombre || self.rutinas.iter().any(|r| r.sin_titulo) {
            cx.notify();
            return;
        }
        let datos = self.datos_planta(cx);
        let mut id = self.id.clone().unwrap_or_default();
        self.datos.update(cx, |d, cx| {
            d.cambiar(cx, |e| match &self.id {
                Some(actual) => e.editar_planta(actual, datos),
                None => id = e.crear_planta(datos),
            })
        });
        self.id = Some(id.clone());
        let Some(nueva) = self.nueva.clone() else {
            cx.emit(Cerrar);
            return;
        };
        self.guardando = true;
        cx.notify();
        self.guardar_imagen(id, nueva, cx);
    }

    /// Copia la imagen nueva en segundo plano y cierra; si falla, avisa.
    pub(super) fn guardar_imagen(&mut self, id: String, nueva: Nueva, cx: &mut Context<Self>) {
        cx.spawn(async move |editor, cx| {
            let clave = id.clone();
            let copia = cx.background_executor().spawn(async move { imagenes::importar(SECCION, &clave, &nueva.bytes) }).await;
            let _ = editor.update(cx, |e, cx| {
                e.guardando = false;
                match copia {
                    Ok(g) => {
                        let mut sobran = Vec::new();
                        e.datos.update(cx, |d, cx| d.cambiar(cx, |es| sobran = es.poner_imagen_planta(&id, &g.imagen, &g.miniatura, &g.sha)));
                        sobran.iter().for_each(|r| imagenes::borrar(SECCION, r));
                        cx.emit(Cerrar);
                    }
                    Err(error) => e.avisar(format!("No se pudo guardar la imagen: {error}"), cx),
                }
            });
        })
        .detach();
    }

    pub(super) fn datos_planta(&self, cx: &App) -> DatosPlanta {
        let t = |c: C| self.texto(c, cx);
        let rutinas = self.rutinas.iter().map(|r| rutina(r, cx)).collect();
        DatosPlanta {
            nombre: t(C::Nombre),
            nombre_comun: t(C::Comun),
            nombre_cientifico: t(C::Cientifico),
            cultivar: t(C::Cultivar),
            ubicacion: t(C::Ubicacion),
            adquirida: self.adquirida,
            descripcion: t(C::Descripcion),
            cuidados: Cuidados {
                luz: t(C::Luz),
                riego: t(C::Riego),
                humedad: t(C::Humedad),
                temperatura: t(C::Temperatura),
                sustrato: t(C::Sustrato),
                abonado: t(C::Abonado),
                poda: t(C::Poda),
                propagacion: t(C::Propagacion),
                trasplante: t(C::Trasplante),
                problemas: t(C::Problemas),
            },
            seguridad: self.seguridad,
            notas_seguridad: t(C::NotasSeguridad),
            fuentes: leer_fuentes(&t(C::Fuentes)),
            rutinas,
            etiquetas: t(C::Etiquetas).split(',').map(|e| e.trim().to_owned()).filter(|e| !e.is_empty()).collect(),
            notas: t(C::Notas),
        }
    }
}

/// La rutina que queda con lo escrito en su borrador.
pub(super) fn rutina(r: &Borrador, cx: &App) -> RutinaPlanta {
    let (titulo, instrucciones) = (r.titulo.read(cx).texto().to_owned(), r.instrucciones.read(cx).texto().to_owned());
    let (intervalo, meses) = (r.intervalo.read(cx).texto().to_owned(), r.meses.read(cx).texto().to_owned());
    rutina_de(&BorradorRutina {
        id: r.id.clone(),
        tipo: r.tipo,
        titulo: &titulo,
        instrucciones: &instrucciones,
        primera: r.primera,
        frecuencia: r.frecuencia,
        intervalo: &intervalo,
        meses: &meses,
        activa: r.activa,
    })
}
