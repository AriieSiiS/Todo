//! Comandos de Viajes (`todo_workspace_viajes.dart`). Los PDF se copian
//! aparte; aquí solo cambian las rutas, y los comandos que quitan documentos
//! devuelven las rutas que ya no se usan para borrarlas.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use todo_dominio::fecha::FechaHora;
use todo_dominio::viajes::{DocumentoViaje, Reserva, TipoReserva, Viaje};
use todo_dominio::Extra;

use crate::formato;
use crate::tareas::nuevo_id;
use crate::Espacio;

/// Lo que se edita en el diálogo del viaje.
pub struct DatosViaje {
    pub nombre: String,
    pub destino: String,
    pub ida: NaiveDate,
    pub vuelta: NaiveDate,
    pub notas: String,
}

/// Lo que se edita en el diálogo de una reserva.
pub struct DatosReserva {
    pub tipo: TipoReserva,
    pub titulo: String,
    pub fecha: Option<NaiveDateTime>,
    pub localizador: String,
    pub nota: String,
}

fn medianoche(dia: NaiveDate) -> FechaHora {
    FechaHora::local(dia.and_time(NaiveTime::MIN))
}

impl Espacio {
    pub fn viaje(&self, id: &str) -> Option<&Viaje> {
        self.estado.viajes.iter().find(|v| v.id == id)
    }

    /// Próximos (por fecha de ida) y pasados (del más reciente al más
    /// antiguo) de la pestaña elegida, como `TripsPage`.
    pub fn viajes_listados(&self, archivados: bool) -> (Vec<&Viaje>, Vec<&Viaje>) {
        let hoy = self.dia_logico();
        let (mut proximos, mut pasados): (Vec<&Viaje>, Vec<&Viaje>) =
            self.estado.viajes.iter().filter(|v| v.archivado == archivados).partition(|v| v.vuelta() >= hoy);
        proximos.sort_by_key(|v| v.ida());
        pasados.sort_by_key(|v| std::cmp::Reverse(v.ida()));
        (proximos, pasados)
    }

    /// `createTrip`; con `con_maleta` crea también la maleta de Ropa.
    pub fn crear_viaje(&mut self, datos: DatosViaje, con_maleta: bool) -> String {
        let ahora = FechaHora::local(self.ahora());
        let vuelta = datos.vuelta.max(datos.ida);
        let nombre = datos.nombre.trim();
        let maleta = con_maleta.then(|| {
            let para = if nombre.is_empty() { datos.destino.as_str() } else { nombre };
            self.crear_maleta_entre(para, datos.ida.and_time(NaiveTime::MIN), vuelta.and_time(NaiveTime::MIN))
        });
        let id = nuevo_id("trip");
        self.estado.viajes.push(Viaje {
            id: id.clone(),
            nombre: if nombre.is_empty() { "Viaje sin nombre".into() } else { nombre.into() },
            destino: datos.destino.trim().into(),
            inicio: medianoche(datos.ida),
            fin: medianoche(vuelta),
            notas: datos.notas.trim().into(),
            maleta,
            reservas: Vec::new(),
            documentos: Vec::new(),
            archivado: false,
            creado: Some(ahora.clone()),
            actualizado: Some(ahora),
            extra: Extra::new(),
        });
        self.marcar_cambio();
        id
    }

    /// Aplica un cambio al viaje y marca su `updatedAt`.
    fn cambiar_viaje(&mut self, id: &str, cambio: impl FnOnce(&mut Viaje)) {
        let ahora = FechaHora::local(self.ahora());
        let Some(v) = self.estado.viajes.iter_mut().find(|v| v.id == id) else { return };
        cambio(v);
        v.actualizado = Some(ahora);
        self.marcar_cambio();
    }

    /// `updateTrip` desde el editor.
    pub fn editar_viaje(&mut self, id: &str, datos: DatosViaje) {
        self.cambiar_viaje(id, |v| {
            v.nombre = datos.nombre.trim().into();
            v.destino = datos.destino.trim().into();
            v.inicio = medianoche(datos.ida);
            v.fin = medianoche(datos.vuelta.max(datos.ida));
            v.notas = datos.notas.trim().into();
        });
    }

    pub fn archivar_viaje(&mut self, id: &str, archivado: bool) {
        self.cambiar_viaje(id, |v| v.archivado = archivado);
    }

    /// Asocia una maleta de Ropa (o ninguna).
    pub fn poner_maleta_viaje(&mut self, id: &str, maleta: Option<String>) {
        self.cambiar_viaje(id, |v| v.maleta = maleta);
    }

    /// Botón «Crear» de la maleta: con el nombre y las fechas del viaje.
    pub fn crear_maleta_de_viaje(&mut self, id: &str) {
        let Some(v) = self.viaje(id) else { return };
        let (nombre, ida, vuelta) = (v.nombre.clone(), v.ida(), v.vuelta());
        let maleta = self.crear_maleta_entre(&nombre, ida.and_time(NaiveTime::MIN), vuelta.and_time(NaiveTime::MIN));
        self.poner_maleta_viaje(id, Some(maleta));
    }

    /// `saveTripReservation`: nueva o sustituye la del mismo id.
    pub fn guardar_reserva(&mut self, viaje: &str, reserva: Option<&str>, datos: DatosReserva) {
        let titulo = datos.titulo.trim();
        let nueva = Reserva {
            id: reserva.map_or_else(|| nuevo_id("trip-reservation"), str::to_owned),
            titulo: if titulo.is_empty() { datos.tipo.etiqueta().into() } else { titulo.into() },
            tipo: datos.tipo,
            fecha: datos.fecha.map(FechaHora::local),
            localizador: datos.localizador.trim().into(),
            nota: datos.nota.trim().into(),
            extra: Extra::new(),
        };
        self.cambiar_viaje(viaje, |v| match v.reservas.iter_mut().find(|r| r.id == nueva.id) {
            Some(r) => *r = Reserva { extra: std::mem::take(&mut r.extra), ..nueva },
            None => v.reservas.push(nueva),
        });
    }

    pub fn borrar_reserva(&mut self, viaje: &str, reserva: &str) {
        self.cambiar_viaje(viaje, |v| v.reservas.retain(|r| r.id != reserva));
    }

    /// `addTripPdf` con el PDF ya copiado en `relativa`.
    pub fn anadir_pdf_viaje(&mut self, viaje: &str, nombre_archivo: &str, relativa: &str) {
        self.anadir_documento(viaje, nombre_archivo, relativa, "");
    }

    /// `addTripLink`: sin título se usa la dirección.
    pub fn anadir_enlace_viaje(&mut self, viaje: &str, titulo: &str, url: &str) {
        let titulo = if titulo.trim().is_empty() { url } else { titulo };
        self.anadir_documento(viaje, titulo, "", url);
    }

    fn anadir_documento(&mut self, viaje: &str, titulo: &str, archivo: &str, url: &str) {
        let documento = DocumentoViaje {
            id: nuevo_id("trip-document"),
            titulo: titulo.trim().into(),
            archivo: archivo.into(),
            url: url.trim().into(),
            extra: Extra::new(),
        };
        self.cambiar_viaje(viaje, |v| v.documentos.push(documento));
    }

    /// Quita un documento; devuelve su PDF si ya no lo usa nadie.
    pub fn borrar_documento_viaje(&mut self, viaje: &str, documento: &str) -> Vec<String> {
        let mut quitados = Vec::new();
        self.cambiar_viaje(viaje, |v| {
            quitados = v.documentos.iter().filter(|d| d.id == documento).map(|d| d.archivo.clone()).collect();
            v.documentos.retain(|d| d.id != documento);
        });
        self.pdf_sin_usar(quitados)
    }

    /// `deleteTrip`; la maleta de Ropa se conserva. Devuelve sus PDF.
    pub fn borrar_viaje(&mut self, id: &str) -> Vec<String> {
        let Some(posicion) = self.estado.viajes.iter().position(|v| v.id == id) else { return Vec::new() };
        let viaje = self.estado.viajes.remove(posicion);
        self.marcar_cambio();
        self.pdf_sin_usar(viaje.documentos.into_iter().map(|d| d.archivo).collect())
    }

    /// El mismo PDF (misma huella) puede estar en otro documento.
    fn pdf_sin_usar(&self, rutas: Vec<String>) -> Vec<String> {
        let usado = |r: &str| self.estado.viajes.iter().flat_map(|v| &v.documentos).any(|d| d.archivo == r);
        let mut fuera: Vec<String> = Vec::new();
        for r in rutas {
            if !r.is_empty() && !usado(&r) && !fuera.contains(&r) {
                fuera.push(r);
            }
        }
        fuera
    }
}

/// Va de la ida a la vuelta, ambas incluidas.
pub fn en_curso(v: &Viaje, hoy: NaiveDate) -> bool {
    v.incluye(hoy)
}

/// `_tripCountdown`.
pub fn cuenta_atras(v: &Viaje, hoy: NaiveDate) -> String {
    if v.vuelta() < hoy {
        return "Terminado".into();
    }
    if v.ida() <= hoy {
        return format!("En curso · día {} de {}", (hoy - v.ida()).num_days() + 1, v.duracion());
    }
    match (v.ida() - hoy).num_days() {
        1 => "Mañana".into(),
        n => format!("Faltan {n} días"),
    }
}

/// `_tripRange`: «3 dic – 7 dic 2026» o, si es un solo día, «3 de diciembre de 2026».
pub fn rango(v: &Viaje) -> String {
    let (ida, vuelta) = (v.ida(), v.vuelta());
    if ida == vuelta {
        return formato::fecha_completa(ida);
    }
    use chrono::Datelike;
    format!("{} {} – {} {} {}", ida.day(), formato::mes_corto(ida), vuelta.day(), formato::mes_corto(vuelta), vuelta.year())
}

/// Línea de detalles de una reserva: tipo, fecha (con hora si la tiene) y
/// localizador.
pub fn detalles_reserva(r: &Reserva) -> String {
    let mut partes = vec![r.tipo.etiqueta().to_owned()];
    if let Some(f) = &r.fecha {
        let momento = f.componentes();
        let dia = formato::fecha_con_dia(momento.date());
        partes.push(if formato::tiene_hora(momento) { format!("{dia} · {}", formato::hora(momento)) } else { dia });
    }
    if !r.localizador.is_empty() {
        partes.push(format!("Ref. {}", r.localizador));
    }
    partes.join(" · ")
}

/// Reservas con fecha (en orden) y luego las que no la tienen.
pub fn reservas_ordenadas(v: &Viaje) -> Vec<&Reserva> {
    let mut con_fecha: Vec<&Reserva> = v.reservas.iter().filter(|r| r.fecha.is_some()).collect();
    con_fecha.sort_by_key(|r| r.fecha.as_ref().map(FechaHora::instante));
    con_fecha.extend(v.reservas.iter().filter(|r| r.fecha.is_none()));
    con_fecha
}

#[cfg(test)]
mod pruebas {
    use chrono::NaiveDate;
    use todo_dominio::viajes::TipoReserva;
    use todo_dominio::Estado;

    use super::*;

    fn espacio(json: &str) -> Espacio {
        let estado: Estado = serde_json::from_str(json).expect("estado");
        let ahora = NaiveDate::from_ymd_opt(2026, 12, 1).and_then(|d| d.and_hms_opt(10, 0, 0)).expect("fecha");
        Espacio::con_reloj(estado, ahora)
    }

    fn dia(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).expect("día")
    }

    const DATOS: &str = r#"{"trips": [
        {"id": "a", "name": "Lisboa", "destination": "Portugal", "startDate": "2026-12-08T00:00:00.000", "endDate": "2026-12-11T00:00:00.000", "notes": "", "packingListId": null, "reservations": [
            {"id": "r1", "title": "Hotel", "kind": "lodging", "date": null, "confirmation": "", "note": ""},
            {"id": "r2", "title": "Ida", "kind": "flight", "date": "2026-12-08T09:30:00.000", "confirmation": "XY1", "note": ""},
            {"id": "r3", "title": "Raro", "kind": "barco", "date": null, "confirmation": "", "note": ""}
        ], "documents": [{"id": "d1", "title": "Billete", "filePath": "documents/a-1.pdf", "url": ""}], "archived": false, "createdAt": "2026-11-01T10:00:00.000", "updatedAt": "2026-11-01T10:00:00.000", "otro": 1},
        {"id": "b", "name": "Madrid", "destination": "", "startDate": "2026-11-28T00:00:00.000", "endDate": "2026-12-02T00:00:00.000", "archived": false},
        {"id": "c", "name": "Roma", "startDate": "2026-10-01T00:00:00.000", "endDate": "2026-10-03T00:00:00.000", "archived": false},
        {"id": "d", "name": "Viejo", "startDate": "2025-10-01T00:00:00.000", "endDate": "2025-10-03T00:00:00.000", "archived": true}
    ]}"#;

    #[test]
    fn lee_y_reescribe_sin_perder_nada() {
        let e = espacio(DATOS);
        let a = e.viaje("a").expect("viaje");
        assert_eq!(a.reservas[2].tipo, TipoReserva::Other);
        let json = serde_json::to_value(a).expect("json");
        assert_eq!(json["otro"], 1);
        assert_eq!(json["packingListId"], serde_json::Value::Null);
        assert_eq!(json["reservations"][0]["date"], serde_json::Value::Null);
        assert_eq!(json["reservations"][1]["kind"], "flight");
    }

    #[test]
    fn listas_y_cuenta_atras() {
        let e = espacio(DATOS);
        let (proximos, pasados) = e.viajes_listados(false);
        let ids = |l: &[&Viaje]| l.iter().map(|v| v.id.clone()).collect::<Vec<_>>();
        assert_eq!((ids(&proximos), ids(&pasados)), (vec!["b".into(), "a".into()], vec!["c".into()]));
        let hoy = e.dia_logico();
        assert_eq!(cuenta_atras(proximos[0], hoy), "En curso · día 4 de 5");
        assert_eq!(cuenta_atras(proximos[1], hoy), "Faltan 7 días");
        assert_eq!(cuenta_atras(pasados[0], hoy), "Terminado");
        assert_eq!(rango(proximos[1]), "8 dic – 11 dic 2026");
        let orden: Vec<&str> = reservas_ordenadas(proximos[1]).iter().map(|r| r.id.as_str()).collect();
        assert_eq!(orden, ["r2", "r1", "r3"]);
        assert_eq!(detalles_reserva(&proximos[1].reservas[1]), "Vuelo · martes, 8 de diciembre · 09:30 · Ref. XY1");
    }

    #[test]
    fn crear_con_maleta_y_borrar() {
        let mut e = espacio(DATOS);
        let datos = DatosViaje { nombre: " ".into(), destino: "Oporto".into(), ida: dia(12, 20), vuelta: dia(12, 18), notas: String::new() };
        let id = e.crear_viaje(datos, true);
        let v = e.viaje(&id).expect("viaje").clone();
        assert_eq!((v.nombre.as_str(), v.vuelta()), ("Viaje sin nombre", dia(12, 20)));
        let maleta = e.estado.maletas.iter().find(|m| Some(&m.id) == v.maleta.as_ref()).expect("maleta");
        assert_eq!(maleta.nombre, "Oporto");
        e.guardar_reserva(
            &id,
            None,
            DatosReserva { tipo: TipoReserva::Transport, titulo: String::new(), fecha: None, localizador: String::new(), nota: String::new() },
        );
        assert_eq!(e.viaje(&id).expect("viaje").reservas[0].titulo, "Transporte");
        assert_eq!(e.borrar_viaje("a"), vec!["documents/a-1.pdf".to_owned()]);
        assert!(e.viaje("a").is_none());
    }
}
