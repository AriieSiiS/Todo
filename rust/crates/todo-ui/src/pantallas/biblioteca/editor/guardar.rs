//! Leer los campos, validar y guardar la obra o el propósito.

use super::*;

impl EditorObra {
    /// Los campos de texto pasados a los datos.
    pub(super) fn leer(&self, cx: &App) -> DatosObra {
        let mut d = self.d.clone();
        for clave in CLAVES {
            *valor_mut(&mut d, clave) = self.texto(clave, cx);
        }
        if d.estado == EstadoBiblioteca::Completado && d.completado.is_none() && d.temporada.is_none() {
            d.completado = Some(FechaHora::local(self.fecha().and_time(NaiveTime::MIN)));
        }
        d
    }

    /// `_save`: sin título no hace nada.
    pub(super) fn guardar(&mut self, cx: &mut Context<Self>) {
        let d = self.leer(cx);
        if d.titulo.trim().is_empty() {
            return;
        }
        let modo = self.modo.clone();
        let anio = self.anio;
        let mut resultado = Ok(None);
        self.datos.update(cx, |datos, cx| {
            datos.cambiar(cx, |e| {
                resultado = match &modo {
                    Modo::Obra(Some(id)) => e.editar_obra(id, &d).map(|nueva| Some((id.clone(), nueva))),
                    Modo::Obra(None) => Ok(Some((e.crear_obra(&d), true))),
                    Modo::Catalogo { clave, obra } => {
                        let mut editada = (**obra).clone();
                        d.aplicar(&mut editada);
                        e.guardar_edicion_coleccion(clave, &editada);
                        Ok(None)
                    }
                    Modo::Proposito => {
                        e.crear_proposito(&d, anio);
                        Ok(None)
                    }
                };
            });
        });
        match resultado {
            Err(texto) => self.avisar(texto, cx),
            Ok(guardado) => {
                if let Some((id, completada)) = guardado {
                    cx.emit(Guardado { id, completada });
                }
                cx.emit(Cerrar);
            }
        }
    }

    /// Años del propósito: el elegido, este y el siguiente.
    pub(super) fn anios(&self) -> Vec<i32> {
        let actual = chrono::Local::now().year();
        let mut anios = vec![self.anio, actual, actual + 1];
        anios.sort_unstable();
        anios.dedup();
        anios
    }
}
