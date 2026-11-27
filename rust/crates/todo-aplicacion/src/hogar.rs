//! Comandos de Hogar (`todo_workspace_hogar.dart`) y lo que pinta la página
//! (`household_page.dart`): filtros, categorías y el texto del QR. Las
//! imágenes y los PDF se copian aparte; aquí solo cambian las rutas.

use chrono::NaiveDate;
use todo_dominio::fecha::FechaHora;
use todo_dominio::hogar::ObjetoHogar;

use crate::busqueda::normalizar;
use crate::tareas::nuevo_id;
use crate::Espacio;

/// Categorías que siempre se ofrecen aunque no tengan artículos.
pub const CATEGORIAS_RESERVADAS: [&str; 1] = ["Audio"];
pub const TODOS: &str = "Todos";

/// Lo que se edita en «Añadir compra» y «Editar artículo».
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DatosObjeto {
    pub nombre: String,
    pub categoria: String,
    pub marca: String,
    pub modelo: String,
    pub serie: String,
    pub ubicacion: String,
    pub tienda: String,
    pub precio: Option<f64>,
    pub compra: Option<NaiveDate>,
    pub garantia: Option<NaiveDate>,
    pub manual_web: String,
    pub etiquetas: Vec<String>,
    pub notas: String,
}

/// Documento PDF de un artículo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Documento {
    Manual,
    Factura,
}

impl Documento {
    /// Carpeta dentro de `household`.
    pub fn carpeta(self) -> &'static str {
        match self {
            Self::Manual => "manuals",
            Self::Factura => "invoices",
        }
    }
}

fn limpio(texto: &str, si_vacio: &str) -> String {
    let t = texto.trim();
    if t.is_empty() {
        si_vacio.to_owned()
    } else {
        t.to_owned()
    }
}

/// Sin espacios de sobra, sin vacías y sin repetir (en el orden escrito).
fn etiquetas_limpias(etiquetas: &[String]) -> Vec<String> {
    let mut salida: Vec<String> = Vec::new();
    for e in etiquetas.iter().map(|e| e.trim()).filter(|e| !e.is_empty()) {
        if !salida.iter().any(|s| s == e) {
            salida.push(e.to_owned());
        }
    }
    salida
}

/// `parsedTags`: separadas por comas.
pub fn leer_etiquetas(texto: &str) -> Vec<String> {
    texto.split(',').map(|e| e.trim().to_owned()).filter(|e| !e.is_empty()).collect()
}

/// Importe con coma o punto; `None` si no es un número.
pub fn leer_precio(texto: &str) -> Option<f64> {
    texto.trim().replace(',', ".").parse::<f64>().ok().filter(|p| p.is_finite())
}

fn medianoche(dia: Option<NaiveDate>) -> Option<FechaHora> {
    dia.map(|d| FechaHora::local(d.and_time(Default::default())))
}

/// `dd/mm/aaaa`.
pub fn texto_fecha(fecha: &FechaHora) -> String {
    fecha.dia().format("%d/%m/%Y").to_string()
}

/// `_householdQrSummary`: sin precio, ubicación ni número de serie.
pub fn texto_qr(o: &ObjetoHogar) -> String {
    let mut lineas = vec![format!("Ficha de Hogar: {}", o.nombre), format!("Categoría: {}", o.categoria)];
    if !o.marca.trim().is_empty() {
        lineas.push(format!("Marca: {}", o.marca));
    }
    if !o.modelo.trim().is_empty() {
        lineas.push(format!("Modelo: {}", o.modelo));
    }
    if let Some(manual) = o.manual_en_la_web() {
        lineas.push(format!("Manual: {manual}"));
    }
    lineas.join("\n")
}

impl Espacio {
    pub fn objeto_hogar(&self, id: &str) -> Option<&ObjetoHogar> {
        self.estado.hogar.iter().find(|o| o.id == id)
    }

    pub fn objetos_hogar_activos(&self) -> impl Iterator<Item = &ObjetoHogar> {
        self.estado.hogar.iter().filter(|o| !o.archivado)
    }

    /// Píldoras del inventario: «Todos» y las categorías ordenadas.
    pub fn categorias_hogar(&self) -> Vec<String> {
        let mut categorias: Vec<String> = self.objetos_hogar_activos().map(|o| o.categoria.trim().to_owned()).filter(|c| !c.is_empty()).collect();
        categorias.extend(CATEGORIAS_RESERVADAS.iter().map(|c| (*c).to_owned()));
        categorias.sort();
        categorias.dedup();
        categorias.insert(0, TODOS.to_owned());
        categorias
    }

    /// Cuántos artículos activos hay en la categoría (o todos).
    pub fn cuantos_en_hogar(&self, categoria: &str) -> usize {
        self.objetos_hogar_activos().filter(|o| categoria == TODOS || o.categoria == categoria).count()
    }

    /// Inventario filtrado, por categoría y luego por nombre.
    pub fn inventario_hogar(&self, categoria: &str, consulta: &str) -> Vec<&ObjetoHogar> {
        let consulta = normalizar(consulta.trim());
        let mut objetos: Vec<&ObjetoHogar> = self
            .objetos_hogar_activos()
            .filter(|o| categoria == TODOS || o.categoria == categoria)
            .filter(|o| {
                if consulta.is_empty() {
                    return true;
                }
                let campos = [&o.nombre, &o.categoria, &o.marca, &o.modelo, &o.serie, &o.ubicacion, &o.tienda];
                let mut texto: Vec<&str> = campos.iter().map(|c| c.as_str()).collect();
                texto.extend(o.etiquetas.iter().map(String::as_str));
                normalizar(&texto.join(" ")).contains(&consulta)
            })
            .collect();
        objetos.sort_by(|a, b| a.categoria.to_lowercase().cmp(&b.categoria.to_lowercase()).then_with(|| a.nombre.to_lowercase().cmp(&b.nombre.to_lowercase())));
        objetos
    }

    /// Pestaña de códigos QR: los activos por nombre.
    pub fn objetos_hogar_por_nombre(&self) -> Vec<&ObjetoHogar> {
        let mut objetos: Vec<&ObjetoHogar> = self.objetos_hogar_activos().collect();
        objetos.sort_by_key(|o| o.nombre.to_lowercase());
        objetos
    }

    /// `_availableCategories` del editor: las usadas, las reservadas y la
    /// del artículo que se edita.
    pub fn categorias_editor_hogar(&self, actual: Option<&str>) -> Vec<String> {
        let mut categorias = self.categorias_hogar();
        categorias.remove(0);
        if let Some(c) = actual {
            categorias.push(c.to_owned());
        }
        categorias.sort();
        categorias.dedup();
        categorias
    }

    /// Pestañas visibles de Hogar (`visibleTabs`).
    pub fn pestanas_hogar(&self) -> Vec<&'static str> {
        let ocultas = self.estado.visibilidad.get("hiddenTabs").and_then(|t| t.get("household")).and_then(serde_json::Value::as_array);
        let oculta = |id: &str| ocultas.is_some_and(|l| l.iter().any(|v| v.as_str() == Some(id)));
        let visibles: Vec<&'static str> = ["inventory", "shopping", "twin", "qr"].into_iter().filter(|id| !oculta(id)).collect();
        if visibles.is_empty() {
            vec!["inventory"]
        } else {
            visibles
        }
    }

    pub fn crear_objeto_hogar(&mut self, d: &DatosObjeto) -> String {
        let id = nuevo_id("household-item");
        let ahora = FechaHora::local(self.ahora());
        self.estado.hogar.push(ObjetoHogar {
            id: id.clone(),
            nombre: limpio(&d.nombre, "Artículo sin nombre"),
            categoria: limpio(&d.categoria, "Sin categoría"),
            marca: d.marca.trim().into(),
            modelo: d.modelo.trim().into(),
            serie: d.serie.trim().into(),
            ubicacion: d.ubicacion.trim().into(),
            notas: d.notas.trim().into(),
            imagen: String::new(),
            miniatura: String::new(),
            sha_imagen: String::new(),
            manual: String::new(),
            manual_web: d.manual_web.trim().into(),
            factura: String::new(),
            tienda: d.tienda.trim().into(),
            compra: medianoche(d.compra),
            garantia: medianoche(d.garantia),
            precio: d.precio,
            etiquetas: etiquetas_limpias(&d.etiquetas),
            archivado: false,
            creado: ahora.clone(),
            actualizado: ahora,
            extra: Default::default(),
        });
        self.marcar_cambio();
        id
    }

    fn con_objeto_hogar(&mut self, id: &str, cambio: impl FnOnce(&mut ObjetoHogar)) {
        let ahora = FechaHora::local(self.ahora());
        let Some(objeto) = self.estado.hogar.iter_mut().find(|o| o.id == id) else { return };
        cambio(objeto);
        objeto.actualizado = ahora;
        self.marcar_cambio();
    }

    /// `updateHouseholdItem` con todos los campos del editor. Las fechas se
    /// conservan con su hora si no se cambiaron.
    pub fn editar_objeto_hogar(&mut self, id: &str, d: &DatosObjeto) {
        self.con_objeto_hogar(id, |o| {
            o.nombre = d.nombre.trim().into();
            o.categoria = d.categoria.trim().into();
            o.marca = d.marca.trim().into();
            o.modelo = d.modelo.trim().into();
            o.serie = d.serie.trim().into();
            o.ubicacion = d.ubicacion.trim().into();
            o.tienda = d.tienda.trim().into();
            o.precio = d.precio;
            if o.compra.as_ref().map(FechaHora::dia) != d.compra {
                o.compra = medianoche(d.compra);
            }
            if o.garantia.as_ref().map(FechaHora::dia) != d.garantia {
                o.garantia = medianoche(d.garantia);
            }
            o.manual_web = d.manual_web.trim().into();
            o.etiquetas = etiquetas_limpias(&d.etiquetas);
            o.notas = d.notas.trim().into();
        });
    }

    /// Pone la imagen nueva y devuelve las rutas que ya no se usan.
    pub fn poner_imagen_hogar(&mut self, id: &str, imagen: &str, miniatura: &str, sha: &str) -> Vec<String> {
        let mut viejas = Vec::new();
        self.con_objeto_hogar(id, |o| {
            viejas = [std::mem::take(&mut o.imagen), std::mem::take(&mut o.miniatura)]
                .into_iter()
                .filter(|r| !r.is_empty() && r != imagen && r != miniatura)
                .collect();
            o.imagen = imagen.into();
            o.miniatura = miniatura.into();
            o.sha_imagen = sha.into();
        });
        viejas
    }

    /// Pone el manual o la factura y devuelve el anterior si ya no se usa.
    pub fn poner_documento_hogar(&mut self, id: &str, documento: Documento, ruta: &str) -> Option<String> {
        let mut vieja = None;
        self.con_objeto_hogar(id, |o| {
            let campo = match documento {
                Documento::Manual => &mut o.manual,
                Documento::Factura => &mut o.factura,
            };
            let anterior = std::mem::replace(campo, ruta.to_owned());
            vieja = (!anterior.is_empty() && anterior != ruta).then_some(anterior);
        });
        vieja
    }

    pub fn archivar_objeto_hogar(&mut self, id: &str) {
        self.con_objeto_hogar(id, |o| o.archivado = true);
    }
}

#[cfg(test)]
mod pruebas {
    use chrono::NaiveDateTime;
    use todo_dominio::estado::Estado;

    use super::*;

    fn espacio() -> Espacio {
        let json = r#"{"householdItems":[
            {"id":"a","name":"Tostadora","category":"Cocina","brand":"Bosch","tags":["pan"],"createdAt":"2026-01-01T00:00:00.000","updatedAt":"2026-01-01T00:00:00.000"},
            {"id":"b","name":"Altavoz","category":"Audio","location":"Salón","createdAt":"2026-01-01T00:00:00.000","updatedAt":"2026-01-01T00:00:00.000"},
            {"id":"c","name":"Viejo","category":"Redes","archived":true,"createdAt":"2026-01-01T00:00:00.000","updatedAt":"2026-01-01T00:00:00.000"}]}"#;
        let estado: Estado = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
        let ahora = NaiveDateTime::parse_from_str("2026-11-27 12:00", "%Y-%m-%d %H:%M").unwrap_or_default();
        Espacio::con_reloj(estado, ahora)
    }

    #[test]
    fn categorias_con_reservadas_y_sin_archivados() {
        let e = espacio();
        assert_eq!(e.categorias_hogar(), ["Todos", "Audio", "Cocina"]);
        assert_eq!(e.cuantos_en_hogar("Todos"), 2);
    }

    #[test]
    fn busca_sin_tildes_y_ordena_por_categoria() {
        let e = espacio();
        let nombres: Vec<&str> = e.inventario_hogar(TODOS, "").iter().map(|o| o.nombre.as_str()).collect();
        assert_eq!(nombres, ["Altavoz", "Tostadora"]);
        assert_eq!(e.inventario_hogar(TODOS, "salon").len(), 1);
        assert_eq!(e.inventario_hogar(TODOS, "PAN").len(), 1);
        assert!(e.inventario_hogar("Cocina", "altavoz").is_empty());
    }

    #[test]
    fn crea_edita_y_archiva() {
        let mut e = espacio();
        let datos = DatosObjeto {
            nombre: "  ".into(),
            etiquetas: leer_etiquetas("wifi, , wifi,eco"),
            compra: NaiveDate::from_ymd_opt(2026, 3, 4),
            ..Default::default()
        };
        let id = e.crear_objeto_hogar(&datos);
        let o = e.objeto_hogar(&id).cloned().unwrap_or_else(|| panic!("sin objeto"));
        assert_eq!((o.nombre.as_str(), o.categoria.as_str()), ("Artículo sin nombre", "Sin categoría"));
        assert_eq!(o.etiquetas, ["wifi", "eco"]);
        assert_eq!(o.compra.map(|f| f.texto().to_owned()).as_deref(), Some("2026-03-04T00:00:00.000"));
        e.editar_objeto_hogar(&id, &DatosObjeto { nombre: "Router".into(), categoria: "Redes".into(), precio: leer_precio("12,5"), ..datos });
        assert_eq!(e.objeto_hogar(&id).map(|o| (o.nombre.clone(), o.precio)), Some(("Router".into(), Some(12.5))));
        assert_eq!(e.poner_documento_hogar(&id, Documento::Manual, "manuals/x.pdf"), None);
        assert_eq!(e.poner_documento_hogar(&id, Documento::Manual, "manuals/y.pdf").as_deref(), Some("manuals/x.pdf"));
        assert_eq!(e.poner_imagen_hogar(&id, "images/1.png", "thumbnails/1.png", "s"), Vec::<String>::new());
        assert_eq!(e.poner_imagen_hogar(&id, "images/2.png", "thumbnails/2.png", "s"), ["images/1.png", "thumbnails/1.png"]);
        e.archivar_objeto_hogar(&id);
        assert!(e.objetos_hogar_activos().all(|o| o.id != id));
    }

    #[test]
    fn qr_sin_datos_privados() {
        let e = espacio();
        let o = e.objeto_hogar("a").cloned().unwrap_or_else(|| panic!("sin objeto"));
        assert_eq!(texto_qr(&o), "Ficha de Hogar: Tostadora\nCategoría: Cocina\nMarca: Bosch");
        assert_eq!(leer_precio("abc"), None);
    }
}
