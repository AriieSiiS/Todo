//! La fecha de finalización y la portada del editor (elegir archivo o pegar).

use super::*;

impl EditorObra {
    /// `showDatePicker` entre 1990 y 2100.
    pub(super) fn abrir_fecha(&mut self, cx: &mut Context<Self>) {
        let hoy = self.datos.read(cx).espacio.ahora().date();
        let primera = NaiveDate::from_ymd_opt(1990, 1, 1).unwrap_or(hoy);
        let ultima = NaiveDate::from_ymd_opt(2100, 12, 31).unwrap_or(hoy);
        let inicial = self.fecha().clamp(primera, ultima);
        let selector = cx.new(|cx| SelectorFecha::new(inicial, primera, ultima, hoy, cx));
        cx.subscribe(&selector, |e, _, evento: &EventoFecha, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                e.d.completado = Some(FechaHora::local(dia.and_time(NaiveTime::MIN)));
            }
            e.selector = None;
            cx.notify();
        })
        .detach();
        self.selector = Some(selector);
        cx.notify();
    }

    /// Fecha de finalización que se ve (hoy si no hay).
    pub(super) fn fecha(&self) -> NaiveDate {
        self.d.completado.as_ref().map_or_else(|| chrono::Local::now().date_naive(), FechaHora::dia)
    }

    pub(super) fn elegir_portada(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |editor, cx| {
            let Some(elegida) = imagen_nueva::elegir(cx).await else { return };
            let _ = editor.update(cx, |e, cx| match elegida {
                Ok(nueva) => e.guardar_portada(&nueva.bytes, false, cx),
                Err(_) => e.avisar("No se pudo guardar la imagen seleccionada.", cx),
            });
        })
        .detach();
    }

    pub(super) fn pegar_portada(&mut self, cx: &mut Context<Self>) {
        match imagen_nueva::del_portapapeles(cx) {
            Ok(nueva) => self.guardar_portada(&nueva.bytes, true, cx),
            Err(texto) => self.avisar(texto, cx),
        }
    }

    /// `_copyLibraryCover`: la copia en `library_covers` y la pone.
    pub(super) fn guardar_portada(&mut self, bytes: &[u8], pegada: bool, cx: &mut Context<Self>) {
        match todo_almacen::imagenes::guardar_portada(bytes) {
            Ok(ruta) => {
                self.d.portada = ruta.to_string_lossy().into_owned();
                if pegada {
                    self.avisar("Imagen pegada.", cx);
                }
                cx.notify();
            }
            Err(error) if pegada => self.avisar(format!("No se pudo pegar la portada: {error}"), cx),
            Err(error) => self.avisar(format!("No se pudo cambiar la portada: {error}"), cx),
        }
    }
}
