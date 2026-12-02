//! Acciones de la tarjeta «Conexión Kindle» (`settings_page.dart`).

use gpui_kit::{Context, PathPromptOptions};
use todo_almacen::kindle;
use todo_almacen::sistema as externo;

use super::PantallaAjustes;

impl PantallaAjustes {
    fn releer_kindle(&mut self, cx: &mut Context<Self>) {
        self.kindle = externo::kindle(&externo::carpeta_agente());
        cx.notify();
    }

    pub(super) fn alternar_kindle(&mut self, cx: &mut Context<Self>) {
        if self.kindle_ocupado {
            return;
        }
        if let Err(error) = kindle::poner_con_todo_cerrado(&externo::carpeta_agente(), !self.kindle.con_todo_cerrado) {
            self.avisar(error.to_string(), cx);
        }
        self.releer_kindle(cx);
    }

    pub(super) fn revocar_kindle(&mut self, id: &str, nombre: &str, cx: &mut Context<Self>) {
        match kindle::revocar(&externo::carpeta_agente(), id) {
            Ok(()) => self.avisar(format!("Acceso revocado para {nombre}."), cx),
            Err(error) => self.avisar(error.to_string(), cx),
        }
        self.releer_kindle(cx);
    }

    /// Pide la unidad del Kindle y copia el complemento en segundo plano.
    pub(super) fn instalar_kindle(&mut self, cx: &mut Context<Self>) {
        if self.kindle_ocupado {
            return;
        }
        let respuesta = cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: Some("Seleccionar Kindle".into()) });
        cx.spawn(async move |p, cx| {
            let Some(raiz) = respuesta.await.ok().and_then(Result::ok).flatten().and_then(|r| r.into_iter().next()) else { return };
            let _ = p.update(cx, |p, cx| {
                p.kindle_ocupado = true;
                cx.notify();
            });
            let resultado = cx.background_executor().spawn(async move { kindle::instalar(&raiz, &externo::carpeta_agente()) }).await;
            let _ = p.update(cx, |p, cx| {
                p.kindle_ocupado = false;
                let texto = match resultado {
                    Ok(()) => "Complemento copiado y verificado. Expulsa el Kindle y abre Todo desde KOReader para comprobar la conexión.".to_owned(),
                    Err(error) => error,
                };
                p.avisar(texto, cx);
                p.releer_kindle(cx);
            });
        })
        .detach();
    }
}
