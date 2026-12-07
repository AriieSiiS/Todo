//! Campos de texto del editor y borradores de rutina.

use super::*;

/// Campo de texto con su etiqueta y sus líneas (mínimo, máximo).
pub(super) fn campo<T: 'static>(
    valor: String,
    (etiqueta, pista): (&'static str, Option<&'static str>),
    (minimo, maximo): (usize, usize),
    window: &mut Window,
    cx: &mut Context<T>,
) -> Entity<Campo> {
    let tema = Tema::actual(cx);
    let entidad = cx.new(|cx| {
        let c = Campo::new(valor, Estilo::campo(&tema), window, cx).lineas(minimo, Some(maximo)).etiqueta(etiqueta);
        match pista {
            Some(p) => c.pista(p),
            None => c,
        }
    });
    cx.subscribe(&entidad, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
    entidad
}

/// Borrador de una rutina guardada, o uno nuevo (riego cada 7 días desde hoy).
pub(super) fn borrador(rutina: Option<&RutinaPlanta>, window: &mut Window, cx: &mut Context<EditorPlanta>) -> Borrador {
    let hoy = chrono::Local::now().date_naive();
    let texto = |f: fn(&RutinaPlanta) -> String| rutina.map(f).unwrap_or_default();
    let meses = texto(|r| r.recurrencia.meses_activos.iter().map(i64::to_string).collect::<Vec<_>>().join(", "));
    let intervalo = rutina.map_or_else(|| "7".to_owned(), |r| r.recurrencia.intervalo.to_string());
    Borrador {
        id: rutina.map(|r| r.id.clone()),
        tipo: rutina.map_or(TipoCuidado::Riego, |r| r.tipo),
        titulo: campo(texto(|r| r.titulo.clone()), ("Título de la tarea", None), (1, 1), window, cx),
        instrucciones: campo(texto(|r| r.instrucciones.clone()), ("Instrucciones", None), (2, 3), window, cx),
        primera: rutina.map_or(hoy, |r| r.primera.dia()),
        frecuencia: rutina.map_or(TipoRecurrencia::CadaXDias, |r| r.recurrencia.tipo),
        intervalo: campo(intervalo, ("Intervalo", None), (1, 1), window, cx),
        meses: campo(meses, ("Meses activos opcionales", Some("4, 5, 6, 7, 8, 9")), (1, 1), window, cx),
        activa: rutina.is_none_or(|r| r.activa),
        medida_tipo: Medida::default(),
        medida_frecuencia: Medida::default(),
        sin_titulo: false,
    }
}
