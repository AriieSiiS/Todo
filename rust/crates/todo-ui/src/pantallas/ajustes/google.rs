//! Acciones de la tarjeta «Google Calendar» (`_CalendarSettingsCard`): los
//! campos del cliente OAuth, conectar, sincronizar y desconectar. El trabajo
//! lo hace `Datos` (ver `crate::google`).

use gpui_kit::{AppContext, Context, Entity, Window};
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::Tema;

use super::PantallaAjustes;

impl PantallaAjustes {
    /// Crea los campos del ID y el secreto la primera vez que se dibuja la
    /// tarjeta abierta.
    pub(super) fn preparar_google(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.google_campos.is_some() {
            return;
        }
        let estilo = Estilo::campo(&Tema::actual(cx));
        let (id, secreto) = self.datos.read(cx).espacio.google_cliente();
        let campo_id = cx.new(|cx| Campo::new(id, estilo, window, cx).lineas(1, Some(1)).etiqueta("ID de cliente"));
        let campo_secreto = cx.new(|cx| Campo::new(secreto, estilo, window, cx).lineas(1, Some(1)).oculto().etiqueta("Secreto de cliente"));
        for campo in [&campo_id, &campo_secreto] {
            cx.subscribe(campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        }
        self.google_campos = Some((campo_id, campo_secreto));
    }

    pub(super) fn campos_google(&self) -> Option<&(Entity<Campo>, Entity<Campo>)> {
        self.google_campos.as_ref()
    }

    pub(super) fn conectar_google(&mut self, cx: &mut Context<Self>) {
        let Some((id, secreto)) = &self.google_campos else { return };
        let (id, secreto) = (id.read(cx).texto().trim().to_owned(), secreto.read(cx).texto().trim().to_owned());
        if !id.ends_with(".apps.googleusercontent.com") {
            self.avisar("El ID de cliente debe terminar en .apps.googleusercontent.com.", cx);
            return;
        }
        self.datos.update(cx, |d, cx| d.conectar_google(&id, &secreto, cx));
    }

    pub(super) fn sincronizar_google(&mut self, cx: &mut Context<Self>) {
        self.datos.update(cx, |d, cx| d.sincronizar_google(cx));
    }

    pub(super) fn desconectar_google(&mut self, cx: &mut Context<Self>) {
        self.datos.update(cx, |d, cx| d.desconectar_google(cx));
    }
}
