//! Contenido de cada aviso en el formato de Windows (XML de «toast»).

use chrono::Local;
use todo_dominio::avisos::PlanAviso;

/// Una alarma suena en bucle y sigue en pantalla hasta pulsar un botón.
const ALARMA: &str = concat!(
    r#"<audio src="ms-winsoundevent:Notification.Looping.Alarm" loop="true"/>"#,
    "<actions>",
    r#"<input id="posponer" type="selection" defaultInput="5"><selection id="5" content="5 minutos"/></input>"#,
    r#"<action activationType="system" arguments="snooze" hint-inputId="posponer" content="Posponer"/>"#,
    r#"<action activationType="system" arguments="dismiss" content="Detener"/>"#,
    "</actions>",
);

pub fn toast(plan: &PlanAviso) -> String {
    let textos = format!(
        r#"<visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual>"#,
        escapar(&plan.titulo),
        escapar(&plan.cuerpo)
    );
    let enlace = match &plan.tarea {
        Some(id) => format!("todo-rust:tarea/{}", escapar(id)),
        None => "todo-rust:hoy".into(),
    };
    let apertura = format!(r#"launch="{enlace}" activationType="protocol""#);
    if plan.importante {
        format!(r#"<toast {apertura} scenario="alarm">{textos}{ALARMA}</toast>"#)
    } else {
        format!("<toast {apertura}>{textos}</toast>")
    }
}

fn escapar(texto: &str) -> String {
    texto.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// La de `NotificationServiceRepository.showTest`.
pub fn prueba() -> PlanAviso {
    inmediato("Todo está listo", "Las notificaciones de Windows funcionan correctamente.", false)
}

pub fn prueba_alarma() -> PlanAviso {
    inmediato("Prueba de alarma importante", "Pulsa «Detener» para apagarla o «Posponer» para que vuelva en 5 minutos.", true)
}

fn inmediato(titulo: &str, cuerpo: &str, importante: bool) -> PlanAviso {
    PlanAviso { id: 919_999, titulo: titulo.into(), cuerpo: cuerpo.into(), cuando: Local::now().naive_local(), tarea: None, importante }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn escapa_el_texto_y_marca_las_alarmas() {
        let mut plan = prueba();
        plan.titulo = "Pan & <leche>".into();
        let normal = toast(&plan);
        assert!(normal.contains("<text>Pan &amp; &lt;leche&gt;</text>"));
        assert!(!normal.contains("scenario"));
        plan.tarea = Some("t1".into());
        assert!(toast(&plan).starts_with(r#"<toast launch="todo-rust:tarea/t1" "#));
        plan.importante = true;
        let alarma = toast(&plan);
        assert!(alarma.starts_with(r#"<toast launch="todo-rust:tarea/t1" activationType="protocol" scenario="alarm">"#));
        assert!(alarma.contains(r#"arguments="snooze""#) && alarma.contains(r#"arguments="dismiss""#));
    }
}
