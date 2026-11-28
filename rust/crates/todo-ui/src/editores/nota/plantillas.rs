//! Plantillas del diálogo «Nueva nota» (`_aplicarPlantilla`).

use chrono::{Datelike, NaiveDate};
use gpui_kit::{prelude::*, Context, Window};
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::{boton, Tema};

use super::{categorias, EditorNota, Encima};

/// Valor y texto de cada opción del menú «Plantillas».
pub(super) const TIPOS: [(&str, &str); 4] = [("ideas", "Ideas"), ("reunion", "Reunión"), ("compras", "Compras"), ("diario", "Diario")];

/// Título, emoji y contenido de una plantilla.
fn plantilla(tipo: &str, dia: NaiveDate) -> (String, &'static str, &'static str) {
    match tipo {
        "reunion" => ("Reunión".into(), "📝", "## Participantes\n\n## Temas\n- \n\n## Acuerdos\n- \n\n## Próximos pasos\n- [ ] "),
        "compras" => ("Lista de compra".into(), "🛒", "## Productos\n- [ ] \n\n## Tiendas\n- \n\n## Presupuesto\n"),
        "diario" => (
            format!("Diario · {}/{}/{}", dia.day(), dia.month(), dia.year()),
            "📚",
            "## Cómo me encuentro\n\n## Lo que ha pasado\n\n## Algo que agradezco\n\n## Para mañana\n- ",
        ),
        _ => ("Ideas".into(), "💡", "## La idea\n\n## Por qué me interesa\n\n## Qué necesito\n- \n\n## Primer paso\n- [ ] "),
    }
}

impl EditorNota {
    /// Con algo escrito, primero pregunta si se sustituye.
    pub(super) fn elegir_plantilla(&mut self, tipo: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let escrito = !self.titulo.read(cx).texto().trim().is_empty() || !self.cuerpo.read(cx).markdown(cx).trim().is_empty();
        if escrito {
            self.encima = Some(Encima::Plantilla(tipo));
            cx.notify();
        } else {
            self.aplicar_plantilla(tipo, window, cx);
        }
    }

    pub(super) fn aplicar_plantilla(&mut self, tipo: &str, window: &mut Window, cx: &mut Context<Self>) {
        let dia = self.datos.read(cx).espacio.dia_logico();
        let (titulo, emoji, cuerpo) = plantilla(tipo, dia);
        self.titulo.update(cx, |c, cx| c.poner_texto(titulo, cx));
        self.emoji = emoji.to_owned();
        self.cuerpo.update(cx, |c, cx| c.poner_markdown(cuerpo, window, cx));
        self.encima = None;
        cx.notify();
    }

    /// «Aplicar plantilla»: Cancelar o Sustituir.
    pub(super) fn dialogo_plantilla(&self, tipo: &'static str, tema: &Tema, cx: &mut Context<Self>) -> Dialogo {
        let yo = cx.weak_entity();
        let cerrar = move |_: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
            let _ = yo.update(cx, |e, cx| e.quitar_encima(cx));
        };
        let texto = dialogo::texto("La plantilla sustituirá el título y el contenido del borrador.", tema);
        Dialogo::new("Aplicar plantilla", texto, cerrar)
            .prioridad(categorias::PRIORIDAD)
            .accion(boton::texto("cancelar-plantilla", "Cancelar", tema).on_click(cx.listener(|e, _, _, cx| e.quitar_encima(cx))))
            .accion(
                super::relleno("sustituir-plantilla", "Sustituir", tema).on_click(cx.listener(move |e, _, window, cx| e.aplicar_plantilla(tipo, window, cx))),
            )
    }
}
