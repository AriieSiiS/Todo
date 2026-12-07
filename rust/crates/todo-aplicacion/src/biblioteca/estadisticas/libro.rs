//! Las estadísticas de un libro: cifras, notas y gráficas por días, meses y horas.

use super::*;

/// Todo lo que pinta la pestaña Estadísticas de un libro.
#[derive(Clone, Debug, Default)]
pub struct Estadisticas {
    pub unidad: &'static str,
    pub resumen: Resumen,
    pub paginas_diarias: BTreeMap<NaiveDate, i64>,
    pub horas: [i64; 24],
    pub anio: i32,
    pub fin: Option<NaiveDate>,
}

impl Estadisticas {
    pub fn de(e: &ElementoBiblioteca, hoy: NaiveDate) -> Self {
        let fuentes = fuentes(e);
        let resumen = Resumen::de(&fuentes, None);
        let mut paginas_diarias = BTreeMap::new();
        let mut horas = [0; 24];
        for p in fuentes.iter().flat_map(|f| &f.periodos).filter(|p| p.segundos > 0) {
            let momento = p.local();
            horas[momento.hour() as usize] += p.segundos;
            *paginas_diarias.entry(momento.date_naive()).or_default() += p.paginas;
        }
        let anio = resumen.diarios.keys().next_back().map_or(hoy.year(), Datelike::year);
        let fin = e.completado.as_ref().filter(|_| e.estado == EstadoBiblioteca::Completado).map(|d| d.dia());
        Self { unidad: unidad_comun(&fuentes), resumen, paginas_diarias, horas, anio, fin }
    }

    pub fn hitos(&self) -> HitosLectura {
        HitosLectura { inicio: self.resumen.diarios.keys().next().copied(), fin: self.fin }
    }

    pub fn por_meses(&self) -> (HitosLectura, Vec<MesLectura>) {
        let hitos = self.hitos();
        let visibles = match (hitos.inicio, hitos.fin) {
            (Some(inicio), Some(fin)) if primer_dia_del_mes(inicio) != primer_dia_del_mes(fin) => hitos,
            _ => HitosLectura::default(),
        };
        let varios_anios = visibles.fechas().any(|(_, dia)| dia.year() != self.anio);
        let mut meses = BTreeMap::new();
        if !varios_anios {
            meses.extend((1..=12).filter_map(|mes| NaiveDate::from_ymd_opt(self.anio, mes, 1).map(|dia| (dia, 0))));
        }
        for (&dia, &segundos) in &self.resumen.diarios {
            if varios_anios || dia.year() == self.anio {
                *meses.entry(primer_dia_del_mes(dia)).or_default() += segundos;
            }
        }
        for (_, dia) in visibles.fechas() {
            meses.entry(primer_dia_del_mes(dia)).or_default();
        }
        let columnas = meses.into_iter().map(|(fecha, segundos)| {
            let marca = visibles.fechas().find_map(|(marca, dia)| (primer_dia_del_mes(dia) == fecha).then_some(marca));
            MesLectura { fecha, segundos, marca }
        });
        (visibles, columnas.collect())
    }

    /// Las cuatro cifras de arriba: etiqueta y valor.
    pub fn cifras(&self) -> [(&'static str, String); 4] {
        let racha = self.resumen.mejor_racha();
        [
            ("Tiempo leído", duracion(self.resumen.segundos)),
            (titulo_paginas(self.unidad), self.resumen.paginas.to_string()),
            ("Días de lectura", self.resumen.dias().to_string()),
            ("Mejor racha", format!("{racha} {}", if racha == 1 { "día" } else { "días" })),
        ]
    }

    /// Las cuatro notas de abajo.
    pub fn notas(&self) -> [(&'static str, String); 4] {
        let r = &self.resumen;
        let raya = || "—".to_owned();
        let ritmo =
            if r.paginas == 0 { raya() } else { format!("{} s / {}", (r.segundos as f64 / r.paginas as f64).round(), etiqueta_unidad(self.unidad, false)) };
        let media = if r.dias() == 0 { raya() } else { duracion((r.segundos as f64 / r.dias() as f64).round() as i64) };
        let primera = r.diarios.keys().next().map_or_else(raya, |d| fecha(*d));
        let ultima = r.diarios.keys().next_back().map_or_else(raya, |d| fecha(*d));
        [("Ritmo medio", ritmo), ("Media por día de lectura", media), ("Primera lectura", primera), ("Última lectura", ultima)]
    }

    /// «Por días»: entre 14 y 60 días hasta la última lectura o la finalización.
    pub fn por_dias(&self, hoy: NaiveDate) -> Barras {
        let dias = &self.resumen.diarios;
        let hitos = self.hitos();
        let (primero, ultimo) = hitos.intervalo(dias, hoy);
        let tramo = ((ultimo - primero).num_days() + 1).clamp(14, 60);
        let fechas: Vec<NaiveDate> = (0..tramo).rev().map(|i| ultimo - Duration::days(i)).collect();
        let segundos = |d: &NaiveDate| dias.get(d).copied().unwrap_or(0);
        let aviso = |d: &NaiveDate| {
            let paginas = self.paginas_diarias.get(d).copied().unwrap_or(0);
            format!("{} · {} · {paginas} {}", fecha(*d), duracion(segundos(d)), etiqueta_unidad(self.unidad, true))
        };
        Barras {
            titulo: "Cada día de lectura",
            valores: fechas.iter().map(segundos).collect(),
            etiquetas: fechas.iter().map(|d| d.day().to_string()).collect(),
            avisos: fechas.iter().map(aviso).collect(),
            cada: if tramo > 31 {
                5
            } else if tramo > 20 {
                2
            } else {
                1
            },
            dias: Some(DiasMarcados { fechas, hitos }),
        }
    }

    /// «Por hora».
    pub fn por_hora(&self) -> Barras {
        Barras {
            titulo: "A qué hora lees",
            valores: self.horas.to_vec(),
            etiquetas: (0..24).map(|h| h.to_string()).collect(),
            avisos: (0..24).map(|h| format!("{h}:00 – {}:00 · {}", h + 1, duracion(self.horas[h]))).collect(),
            cada: 3,
            dias: None,
        }
    }
}
