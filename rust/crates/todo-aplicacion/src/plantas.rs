//! Comandos de Plantas (`todo_workspace_plantas.dart`). Las imágenes se
//! copian aparte; aquí solo cambian las rutas, y los comandos que las
//! quitan devuelven las que ya no se usan para borrarlas. Las rutinas
//! mantienen sus tareas en `plantas_tareas`.

use chrono::{Duration, NaiveDate, NaiveDateTime};
use todo_dominio::enumerados::{EstadoTarea, SeguridadGatos, TipoCuidado, TipoRecurrencia};
use todo_dominio::fecha::FechaHora;
use todo_dominio::plantas::{Cuidados, FotoPlanta, FuentePlanta, Planta, RutinaPlanta};
use todo_dominio::tarea::ReglaRecurrencia;
use todo_dominio::Extra;

use crate::busqueda::normalizar;
use crate::tareas::nuevo_id;
use crate::Espacio;

/// Lo que se edita en la ficha de una planta.
#[derive(Clone, Default)]
pub struct DatosPlanta {
    pub nombre: String,
    pub nombre_comun: String,
    pub nombre_cientifico: String,
    pub cultivar: String,
    pub ubicacion: String,
    pub adquirida: Option<NaiveDate>,
    pub descripcion: String,
    pub cuidados: Cuidados,
    pub seguridad: SeguridadGatos,
    pub notas_seguridad: String,
    pub fuentes: Vec<FuentePlanta>,
    pub rutinas: Vec<RutinaPlanta>,
    pub etiquetas: Vec<String>,
    pub notas: String,
}

/// Filtros de la página: búsqueda, ubicación («Todas» = ninguna) y seguridad.
pub struct FiltroPlantas<'a> {
    pub consulta: &'a str,
    pub ubicacion: Option<&'a str>,
    pub seguridad: Option<SeguridadGatos>,
}

impl Espacio {
    pub fn planta(&self, id: &str) -> Option<&Planta> {
        self.estado.plantas.iter().find(|p| p.id == id)
    }

    /// Ubicaciones de las plantas activas, sin repetir y en orden.
    pub fn ubicaciones_plantas(&self) -> Vec<String> {
        let mut lista: Vec<String> = self.estado.plantas.iter().filter(|p| !p.archivada).map(|p| p.ubicacion.trim().to_owned()).filter(|u| !u.is_empty()).collect();
        lista.sort();
        lista.dedup();
        lista
    }

    pub fn hay_plantas_activas(&self) -> bool {
        self.estado.plantas.iter().any(|p| !p.archivada)
    }

    /// Plantas activas que pasan los filtros, por nombre.
    pub fn plantas_filtradas(&self, filtro: &FiltroPlantas) -> Vec<&Planta> {
        let consulta = normalizar(filtro.consulta.trim());
        let mut lista: Vec<&Planta> = self
            .estado
            .plantas
            .iter()
            .filter(|p| !p.archivada)
            .filter(|p| filtro.ubicacion.is_none_or(|u| p.ubicacion == u))
            .filter(|p| filtro.seguridad.is_none_or(|s| p.seguridad == s))
            .filter(|p| consulta.is_empty() || normalizar(&texto_buscable(p)).contains(&consulta))
            .collect();
        lista.sort_by_key(|p| p.nombre.to_lowercase());
        lista
    }

    /// `_nextPlantTask`: primer día (en dos años) con un cuidado pendiente.
    pub fn proximo_cuidado(&self, planta: &str) -> Option<NaiveDate> {
        let tareas: Vec<_> = self.estado.tareas.iter().filter(|t| t.planta_origen.as_deref() == Some(planta) && t.estado == EstadoTarea::Activa).cloned().collect();
        if tareas.is_empty() {
            return None;
        }
        let agenda = self.agenda();
        let hoy = agenda.dia_logico();
        (0..=730).map(|n| hoy + Duration::days(n)).find(|dia| !agenda.tareas_del_dia(&tareas, *dia).is_empty())
    }

    /// `createPlant`.
    pub fn crear_planta(&mut self, datos: DatosPlanta) -> String {
        let ahora = FechaHora::local(self.ahora());
        let id = nuevo_id("plant");
        let mut planta = Planta {
            id: id.clone(),
            nombre: String::new(),
            nombre_comun: String::new(),
            nombre_cientifico: String::new(),
            cultivar: String::new(),
            ubicacion: String::new(),
            adquirida: None,
            descripcion: String::new(),
            cuidados: Cuidados::default(),
            seguridad: SeguridadGatos::default(),
            notas_seguridad: String::new(),
            fuentes: Vec::new(),
            rutinas: Vec::new(),
            etiquetas: Vec::new(),
            notas: String::new(),
            imagen: String::new(),
            miniatura: String::new(),
            sha_imagen: String::new(),
            fotos: Vec::new(),
            archivada: false,
            creada: Some(ahora.clone()),
            actualizada: Some(ahora),
            extra: Extra::new(),
        };
        aplicar(&mut planta, datos);
        self.estado.plantas.push(planta);
        self.sincronizar_cuidados(&id);
        self.marcar_cambio();
        id
    }

    /// `updatePlant`: la imagen y las fotos no cambian aquí.
    pub fn editar_planta(&mut self, id: &str, datos: DatosPlanta) {
        self.cambiar_planta(id, |p| aplicar(p, datos));
        self.sincronizar_cuidados(id);
    }

    pub fn archivar_planta(&mut self, id: &str, archivada: bool) {
        self.cambiar_planta(id, |p| p.archivada = archivada);
        self.sincronizar_cuidados(id);
    }

    fn cambiar_planta(&mut self, id: &str, cambio: impl FnOnce(&mut Planta)) {
        let ahora = FechaHora::local(self.ahora());
        let Some(p) = self.estado.plantas.iter_mut().find(|p| p.id == id) else { return };
        cambio(p);
        p.actualizada = Some(ahora);
        self.marcar_cambio();
    }

    /// Pone la imagen ya copiada; devuelve las anteriores que ya no se usan.
    pub fn poner_imagen_planta(&mut self, id: &str, imagen: &str, miniatura: &str, sha: &str) -> Vec<String> {
        let mut viejas = Vec::new();
        self.cambiar_planta(id, |p| {
            viejas = vec![std::mem::replace(&mut p.imagen, imagen.into()), std::mem::replace(&mut p.miniatura, miniatura.into())];
            p.sha_imagen = sha.into();
        });
        viejas.retain(|r| !r.is_empty() && r != imagen && r != miniatura);
        viejas.dedup();
        viejas
    }

    /// `addPlantPhoto` con la foto ya copiada; el historial va de la más
    /// reciente a la más antigua.
    pub fn anadir_foto_planta(&mut self, id: &str, foto: FotoPlanta) {
        self.cambiar_planta(id, |p| {
            p.fotos.push(foto);
            p.fotos.sort_by_key(|f| std::cmp::Reverse(f.tomada.instante()));
        });
    }

    /// `removePlantPhoto`; devuelve sus rutas.
    pub fn quitar_foto_planta(&mut self, id: &str, foto: &str) -> Vec<String> {
        let mut rutas = Vec::new();
        self.cambiar_planta(id, |p| {
            if let Some(posicion) = p.fotos.iter().position(|f| f.id == foto) {
                let f = p.fotos.remove(posicion);
                rutas = vec![f.imagen, f.miniatura];
            }
        });
        rutas.retain(|r| !r.is_empty());
        rutas
    }

    /// `deletePlant`: también sus tareas. Devuelve todas sus rutas.
    pub fn borrar_planta(&mut self, id: &str) -> Vec<String> {
        let Some(posicion) = self.estado.plantas.iter().position(|p| p.id == id) else { return Vec::new() };
        let p = self.estado.plantas.remove(posicion);
        self.estado.tareas.retain(|t| t.planta_origen.as_deref() != Some(id));
        self.marcar_cambio();
        let mut rutas = vec![p.imagen, p.miniatura];
        rutas.extend(p.fotos.into_iter().flat_map(|f| [f.imagen, f.miniatura]));
        rutas.retain(|r| !r.is_empty());
        rutas
    }
}

/// Id de una foto nueva: las imágenes se guardan como `<planta>-<foto>`.
pub fn id_foto() -> String {
    nuevo_id("plant-photo")
}

/// Foto nueva del historial.
pub fn foto_nueva(id: String, tomada: NaiveDate, notas: &str, (imagen, miniatura, sha): (String, String, String)) -> FotoPlanta {
    FotoPlanta {
        id,
        tomada: FechaHora::local(tomada.and_time(chrono::NaiveTime::MIN)),
        imagen,
        miniatura,
        sha_imagen: sha,
        notas: notas.trim().into(),
    }
}

fn texto_buscable(p: &Planta) -> String {
    let mut partes = vec![p.nombre.as_str(), &p.nombre_comun, &p.nombre_cientifico, &p.cultivar, &p.ubicacion];
    partes.extend(p.etiquetas.iter().map(String::as_str));
    partes.join(" ")
}

/// Copia los datos del editor, recortados como en Dart.
fn aplicar(p: &mut Planta, d: DatosPlanta) {
    let nombre = d.nombre.trim();
    p.nombre = if nombre.is_empty() { "Planta sin nombre".into() } else { nombre.into() };
    p.nombre_comun = d.nombre_comun.trim().into();
    p.nombre_cientifico = d.nombre_cientifico.trim().into();
    p.cultivar = d.cultivar.trim().into();
    p.ubicacion = d.ubicacion.trim().into();
    p.adquirida = d.adquirida.map(|dia| FechaHora::local(dia.and_time(chrono::NaiveTime::MIN)));
    p.descripcion = d.descripcion.trim().into();
    p.cuidados = recortar(d.cuidados);
    p.seguridad = d.seguridad;
    p.notas_seguridad = d.notas_seguridad.trim().into();
    p.fuentes = d.fuentes;
    p.rutinas = d.rutinas;
    let mut etiquetas: Vec<String> = Vec::new();
    for e in d.etiquetas.iter().map(|e| e.trim()).filter(|e| !e.is_empty()) {
        if !etiquetas.iter().any(|x| x == e) {
            etiquetas.push(e.into());
        }
    }
    p.etiquetas = etiquetas;
    p.notas = d.notas.trim().into();
}

fn recortar(c: Cuidados) -> Cuidados {
    let t = |s: String| s.trim().to_owned();
    Cuidados {
        luz: t(c.luz),
        riego: t(c.riego),
        humedad: t(c.humedad),
        temperatura: t(c.temperatura),
        sustrato: t(c.sustrato),
        abonado: t(c.abonado),
        poda: t(c.poda),
        propagacion: t(c.propagacion),
        trasplante: t(c.trasplante),
        problemas: t(c.problemas),
    }
}

/// «Título | https://…» por línea (las líneas sin dirección se ignoran).
pub fn leer_fuentes(texto: &str) -> Vec<FuentePlanta> {
    texto
        .lines()
        .filter_map(|linea| {
            let (titulo, url) = linea.split_once('|')?;
            let url = url.trim();
            (!url.is_empty()).then(|| FuentePlanta { titulo: titulo.trim().into(), url: url.into() })
        })
        .collect()
}

/// Lo contrario de `leer_fuentes`, para el editor.
pub fn escribir_fuentes(fuentes: &[FuentePlanta]) -> String {
    fuentes.iter().map(|f| format!("{} | {}", f.titulo, f.url)).collect::<Vec<_>>().join("\n")
}

/// «07/03/2026» (`_shortPlantDate`).
pub fn fecha_corta(momento: NaiveDateTime) -> String {
    momento.format("%d/%m/%Y").to_string()
}

/// Lo que se edita de una rutina (`_PlantRoutineDraft`).
pub struct BorradorRutina<'a> {
    /// `None` para una rutina nueva.
    pub id: Option<String>,
    pub tipo: TipoCuidado,
    pub titulo: &'a str,
    pub instrucciones: &'a str,
    pub primera: NaiveDate,
    pub frecuencia: TipoRecurrencia,
    pub intervalo: &'a str,
    pub meses: &'a str,
    pub activa: bool,
}

/// `toRoutine`: intervalo de al menos 1 y meses del 1 al 12 sin repetir.
pub fn rutina_de(b: &BorradorRutina) -> RutinaPlanta {
    let mut meses: Vec<i64> = b.meses.split(',').filter_map(|m| m.trim().parse().ok()).filter(|m| (1..=12).contains(m)).collect();
    meses.sort_unstable();
    meses.dedup();
    let recurrencia = ReglaRecurrencia {
        tipo: b.frecuencia,
        intervalo: b.intervalo.trim().parse::<i64>().unwrap_or(1).max(1),
        meses_activos: meses,
        ..ReglaRecurrencia::default()
    };
    RutinaPlanta {
        id: b.id.clone().unwrap_or_else(|| nuevo_id("plant-care")),
        tipo: b.tipo,
        titulo: b.titulo.trim().into(),
        instrucciones: b.instrucciones.trim().into(),
        primera: FechaHora::local(b.primera.and_time(chrono::NaiveTime::MIN)),
        recurrencia,
        activa: b.activa,
        extra: Extra::new(),
    }
}
