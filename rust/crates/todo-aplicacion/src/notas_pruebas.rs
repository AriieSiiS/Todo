use chrono::NaiveDate;
use todo_dominio::enumerados::EstadoNota;
use todo_dominio::Estado;

use crate::notas::{resumen_cuerpo, texto_editada, FiltroNotas, OrdenNotas};
use crate::notas_cambios::DatosNota;
use crate::Espacio;

fn nota(id: &str, contenido: &str, editada: &str, resto: &str) -> String {
    format!(
        r#"{{"id":"{id}","content":"{contenido}","createdAt":"2026-10-01T09:00:00.000","status":"inbox","scheduledFor":null,"emoji":"","colorValue":null,"updatedAt":"{editada}"{resto}}}"#
    )
}

fn espacio() -> Espacio {
    let notas = [
        nota("a", "Alfa\\nuno", "2026-11-01T10:00:00.000", r#","categoryIds":["c1"]"#),
        nota("b", "Beta", "2026-11-20T10:00:00.000", ""),
        nota("c", "Canción", "2026-11-10T10:00:00.000", ""),
        nota("d", "Vieja", "2026-09-01T10:00:00.000", ""),
    ];
    let json = format!(r#"{{"notes":[{}]}}"#, notas.join(","));
    let mut estado: Estado = serde_json::from_str(&json).unwrap();
    estado.notas[3].estado = EstadoNota::Archivada;
    estado.notas[2].fijada = true;
    let ahora = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap().and_hms_opt(12, 0, 0).unwrap();
    Espacio::con_reloj(estado, ahora)
}

fn ids(notas: Vec<&todo_dominio::organizacion::Nota>) -> Vec<String> {
    notas.into_iter().map(|n| n.id.clone()).collect()
}

#[test]
fn filtrar_y_ordenar() {
    let e = espacio();
    let mut f = FiltroNotas::default();
    assert_eq!(ids(e.notas_filtradas(&f)), ["a", "b", "c"]);
    f.orden = OrdenNotas::Recientes;
    assert_eq!(ids(e.notas_filtradas(&f)), ["c", "b", "a"]);
    f.orden = OrdenNotas::Antiguas;
    assert_eq!(ids(e.notas_filtradas(&f)), ["c", "a", "b"]);
    f.consulta = "cancion".into();
    assert_eq!(ids(e.notas_filtradas(&f)), ["c"]);
    f = FiltroNotas { categoria: Some("c1".into()), ..FiltroNotas::default() };
    assert_eq!(ids(e.notas_filtradas(&f)), ["a"]);
    assert_eq!(ids(e.notas_archivadas()), ["d"]);
}

#[test]
fn crear_editar_y_reordenar() {
    let mut e = espacio();
    let datos = DatosNota { contenido: " Nueva \ncuerpo ".into(), emoji: "💡".into(), fijada: true, categorias: vec![] };
    let id = e.crear_nota(&datos);
    assert_eq!(e.estado.notas[0].id, id);
    assert_eq!(e.estado.notas[0].contenido, "Nueva \ncuerpo");
    e.cambiar_cuerpo_nota("a", "  dos ");
    assert_eq!(e.nota("a").unwrap().contenido, "Alfa\ndos");
    e.reordenar_notas(&["c".into(), "a".into()]);
    assert_eq!(e.estado.notas.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), [id.as_str(), "c", "b", "a", "d"]);
    e.archivar_nota("b");
    e.borrar_nota("c");
    assert_eq!(ids(e.notas_filtradas(&FiltroNotas::default())), [id.clone(), "a".into()]);
    let evento = e.evento_de_nota("a", NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()).unwrap();
    let creado = e.estado.eventos.iter().find(|ev| ev.id == evento).unwrap();
    assert_eq!(creado.titulo, "Alfa");
}

#[test]
fn textos() {
    assert_eq!(DatosNota::contenido_de(" ", "x"), Some("Sin título\nx".into()));
    assert_eq!(DatosNota::contenido_de("", " "), None);
    assert_eq!(resumen_cuerpo("## Hola\n- [ ] **uno**\n* dos\n3. tres\n\n`cuatro`"), "Hola uno dos tres cuatro");
    let ahora = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap().and_hms_opt(12, 0, 0).unwrap();
    assert_eq!(texto_editada(ahora - chrono::Duration::hours(2), ahora), "Hoy, 10:00");
    assert_eq!(texto_editada(ahora - chrono::Duration::hours(30), ahora), "Ayer, 06:00");
    assert_eq!(texto_editada(ahora - chrono::Duration::days(3), ahora), "Mié 25 nov");
}
