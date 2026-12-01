//! Comandos del Diario (`todo_workspace_diario.dart`): una entrada por día.
//! Las fotos se copian aparte; aquí solo cambian las rutas, y los comandos
//! que las quitan devuelven las que ya no se usan para borrarlas.

use chrono::{Datelike, NaiveDate};
use todo_dominio::diario::EntradaDiario;
use todo_dominio::fecha::FechaHora;

use crate::tareas::nuevo_id;
use crate::Espacio;

impl Espacio {
    pub fn entrada_diario(&self, id: &str) -> Option<&EntradaDiario> {
        self.estado.diario.iter().find(|e| e.id == id)
    }

    /// `journalEntryForDate`.
    pub fn entrada_del_dia(&self, dia: NaiveDate) -> Option<&EntradaDiario> {
        self.estado.diario.iter().find(|e| e.fecha.dia() == dia)
    }

    /// Entradas de la misma fecha en años anteriores, de la más reciente a la
    /// más antigua (`journalOnThisDay`).
    pub fn recuerdos_diario(&self, dia: NaiveDate) -> Vec<&EntradaDiario> {
        let mut lista: Vec<&EntradaDiario> = self
            .estado
            .diario
            .iter()
            .filter(|e| {
                let f = e.fecha.dia();
                f.year() < dia.year() && f.month() == dia.month() && f.day() == dia.day()
            })
            .collect();
        lista.sort_by_key(|e| std::cmp::Reverse(e.fecha.dia()));
        lista
    }

    /// Todas las entradas, de la más reciente a la más antigua.
    pub fn diario_ordenado(&self) -> Vec<&EntradaDiario> {
        let mut lista: Vec<&EntradaDiario> = self.estado.diario.iter().collect();
        lista.sort_by_key(|e| std::cmp::Reverse(e.fecha.componentes()));
        lista
    }

    /// Crea la entrada del día o actualiza la que hay (`saveJournalEntry`).
    /// Devuelve su id.
    pub fn guardar_entrada_diario(&mut self, dia: NaiveDate, texto: &str, animo: usize) -> String {
        let ahora = FechaHora::local(self.ahora());
        let animo = animo.min(5) as i64;
        let id = if let Some(e) = self.estado.diario.iter_mut().find(|e| e.fecha.dia() == dia) {
            e.texto = texto.trim().into();
            e.animo = animo;
            e.actualizada = Some(ahora);
            e.id.clone()
        } else {
            let id = nuevo_id("journal");
            self.estado.diario.push(EntradaDiario {
                id: id.clone(),
                fecha: FechaHora::local(dia.and_hms_opt(0, 0, 0).unwrap_or_default()),
                texto: texto.trim().into(),
                animo,
                imagen: String::new(),
                miniatura: String::new(),
                sha_imagen: String::new(),
                creada: Some(ahora.clone()),
                actualizada: Some(ahora),
                extra: Default::default(),
            });
            id
        };
        self.marcar_cambio();
        id
    }

    /// Pone la foto ya copiada; devuelve las rutas anteriores que ya no se usan.
    pub fn poner_foto_diario(&mut self, id: &str, imagen: &str, miniatura: &str, sha: &str) -> Vec<String> {
        let ahora = FechaHora::local(self.ahora());
        let Some(e) = self.estado.diario.iter_mut().find(|e| e.id == id) else { return Vec::new() };
        let viejas = [std::mem::take(&mut e.imagen), std::mem::take(&mut e.miniatura)];
        (e.imagen, e.miniatura, e.sha_imagen) = (imagen.into(), miniatura.into(), sha.into());
        e.actualizada = Some(ahora);
        self.marcar_cambio();
        sin_usar(viejas, &[imagen, miniatura])
    }

    /// Quita la foto (`removeJournalImage`); devuelve sus rutas.
    pub fn quitar_foto_diario(&mut self, id: &str) -> Vec<String> {
        self.poner_foto_diario(id, "", "", "")
    }

    /// Borra la entrada (`deleteJournalEntry`); devuelve las rutas de su foto.
    pub fn borrar_entrada_diario(&mut self, id: &str) -> Vec<String> {
        let Some(posicion) = self.estado.diario.iter().position(|e| e.id == id) else { return Vec::new() };
        let e = self.estado.diario.remove(posicion);
        self.marcar_cambio();
        sin_usar([e.imagen, e.miniatura], &[])
    }
}

/// Rutas no vacías, sin repetir y que no sigan en uso.
fn sin_usar(rutas: [String; 2], en_uso: &[&str]) -> Vec<String> {
    let mut fuera: Vec<String> = Vec::new();
    for r in rutas {
        if !r.is_empty() && !en_uso.contains(&r.as_str()) && !fuera.contains(&r) {
            fuera.push(r);
        }
    }
    fuera
}

#[cfg(test)]
mod pruebas {
    use chrono::NaiveDate;
    use todo_dominio::Estado;

    use crate::Espacio;

    fn espacio(json: &str) -> Espacio {
        let estado: Estado = serde_json::from_str(json).expect("estado");
        let ahora = NaiveDate::from_ymd_opt(2026, 11, 30).and_then(|d| d.and_hms_opt(10, 0, 0)).expect("fecha");
        Espacio::con_reloj(estado, ahora)
    }

    fn dia(a: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, d).expect("día")
    }

    const DATOS: &str = r#"{"journalEntries": [
        {"id": "a", "date": "2024-11-30T00:00:00.000", "text": "Hace dos años", "mood": 3, "createdAt": "2024-11-30T21:00:00.000", "updatedAt": "2024-11-30T21:00:00.000"},
        {"id": "b", "date": "2025-11-30T00:00:00.000", "text": "El año pasado", "mood": 9, "imagePath": "images/b.png", "thumbnailPath": "thumbnails/b.png", "createdAt": "2025-11-30T21:00:00.000", "updatedAt": "2025-11-30T21:00:00.000", "otro": 1},
        {"id": "c", "date": "2026-11-29T00:00:00.000", "text": "Ayer", "createdAt": "2026-11-29T21:00:00.000", "updatedAt": "2026-11-29T21:00:00.000"}
    ]}"#;

    #[test]
    fn recuerdos_del_mismo_dia_de_mas_reciente_a_mas_antiguo() {
        let e = espacio(DATOS);
        let ids: Vec<&str> = e.recuerdos_diario(dia(2026, 11, 30)).iter().map(|x| x.id.as_str()).collect();
        assert_eq!(ids, ["b", "a"]);
        assert_eq!(e.entrada_diario("b").map(|x| x.animo()), Some(5));
    }

    #[test]
    fn guardar_crea_una_sola_entrada_por_dia() {
        let mut e = espacio(DATOS);
        let id = e.guardar_entrada_diario(dia(2026, 11, 30), "  Hoy  ", 4);
        assert_eq!(e.guardar_entrada_diario(dia(2026, 11, 30), "Otra vez", 2), id);
        let hoy = e.entrada_del_dia(dia(2026, 11, 30)).expect("entrada");
        assert_eq!((hoy.texto.as_str(), hoy.animo), ("Otra vez", 2));
        assert_eq!(hoy.fecha.texto(), "2026-11-30T00:00:00.000");
        assert_eq!(e.estado.diario.len(), 4);
        assert_eq!(e.diario_ordenado().first().map(|x| x.id.as_str()), Some(id.as_str()));
    }

    #[test]
    fn fotos_devuelven_las_rutas_que_sobran_y_se_conserva_lo_desconocido() {
        let mut e = espacio(DATOS);
        assert_eq!(e.poner_foto_diario("b", "images/n.png", "thumbnails/n.png", "x"), ["images/b.png", "thumbnails/b.png"]);
        assert_eq!(e.quitar_foto_diario("b"), ["images/n.png", "thumbnails/n.png"]);
        assert!(e.borrar_entrada_diario("b").is_empty());
        assert!(e.entrada_diario("b").is_none());
        let json = serde_json::to_value(&e.estado).expect("json");
        assert_eq!(json["journalEntries"][0]["createdAt"], "2024-11-30T21:00:00.000");
        let mut e = espacio(DATOS);
        e.quitar_foto_diario("c");
        let json = serde_json::to_value(&e.estado).expect("json");
        assert_eq!(json["journalEntries"][1]["otro"], 1);
    }
}
