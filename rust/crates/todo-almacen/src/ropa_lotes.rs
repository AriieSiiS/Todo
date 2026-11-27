//! Lotes de ropa preparados por Codex (`stageManifestDirectory`,
//! `approveBatch` y `deleteImportBatch`).
//!
//! Un lote es una carpeta con `manifest.json` y los PNG transparentes. Se
//! copia a `imports/<lote>` dentro de la carpeta de Rust; los lotes que
//! preparó Flutter se leen de su carpeta, pero nunca se borran.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use todo_dominio::ropa::{EstadoImportacion, LoteImportacion, Prenda, PrendaImportada};

use crate::ropa_imagenes::{self, huella, id_seguro, Guardada};
use crate::rutas::{carpeta_ropa, carpeta_ropa_flutter};

/// Copia el lote de `origen` y revisa cada PNG. `createdAt` lo pone quien
/// lo añade a los datos.
pub fn preparar_lote(origen: &Path, existentes: &[Prenda]) -> Result<LoteImportacion, String> {
    let manifiesto = origen.join("manifest.json");
    let texto = fs::read_to_string(&manifiesto).map_err(|_| "La carpeta no contiene manifest.json.".to_owned())?;
    let crudo: Value = serde_json::from_str(&texto).map_err(|e| format!("El manifiesto no es un JSON válido: {e}"))?;
    if crudo.get("version").and_then(Value::as_f64).map(|v| v as i64) != Some(1) {
        return Err("La versión del manifiesto no es compatible.".into());
    }
    let id = id_lote(crudo.get("batchId").and_then(Value::as_str).unwrap_or_default());
    let nombre = crudo.get("name").and_then(Value::as_str).unwrap_or("Importación de ropa").to_owned();
    let entradas = crudo.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
    if entradas.is_empty() {
        return Err("El manifiesto no contiene prendas.".into());
    }
    let destino = carpeta_ropa().join("imports").join(&id);
    if destino.exists() {
        return Err("Ya existe un lote con ese identificador.".into());
    }
    fs::create_dir_all(&destino).map_err(|e| e.to_string())?;
    let resultado = copiar_prendas(origen, &destino, &entradas, existentes).and_then(|prendas| {
        fs::write(destino.join("manifest.json"), serde_json::to_string_pretty(&crudo).unwrap_or(texto)).map_err(|e| e.to_string())?;
        Ok(prendas)
    });
    match resultado {
        Ok(prendas) => Ok(LoteImportacion { id, nombre, estado: EstadoImportacion::Pendiente, prendas, ..Default::default() }),
        Err(e) => {
            let _ = fs::remove_dir_all(&destino);
            Err(e)
        }
    }
}

fn copiar_prendas(origen: &Path, destino: &Path, entradas: &[Value], existentes: &[Prenda]) -> Result<Vec<PrendaImportada>, String> {
    let mut prendas = Vec::new();
    for (indice, valor) in entradas.iter().enumerate() {
        let texto = |clave: &str| valor.get(clave).and_then(Value::as_str).map(str::to_owned);
        let archivo = texto("file").unwrap_or_default();
        let seguro = nombre_seguro(&archivo);
        if seguro != archivo.replace('\\', "/").rsplit('/').next().unwrap_or_default() {
            return Err("El manifiesto contiene una ruta insegura.".into());
        }
        let (errores, sha) = revisar_png(&origen.join(&seguro), &seguro, &destino.join(&seguro))?;
        let duplicada =
            existentes.iter().find(|p| !sha.is_empty() && p.extra.get("imageSha256").and_then(Value::as_str) == Some(sha.as_str())).map(|p| p.id.clone());
        let mut extra = todo_dominio::Extra::new();
        extra.insert("confidence".into(), texto("confidence").unwrap_or_else(|| "media".into()).into());
        extra.insert("sourceReferences".into(), cadenas(valor.get("sourceReferences")).into());
        prendas.push(PrendaImportada {
            id: texto("id").unwrap_or_else(|| format!("import-{indice}")),
            archivo: seguro,
            nombre: texto("name").unwrap_or_else(|| format!("Prenda {}", indice + 1)),
            categoria: texto("category").unwrap_or_else(|| "Sin categoría".into()),
            sha,
            colores: cadenas(valor.get("colors")),
            material: texto("material").unwrap_or_default(),
            temporadas: cadenas(valor.get("seasons")),
            ocasiones: cadenas(valor.get("occasions")),
            etiquetas: cadenas(valor.get("tags")),
            errores,
            duplicada,
            extra,
        });
    }
    Ok(prendas)
}

/// Errores de la prenda y su huella; si el PNG vale, lo copia al lote.
fn revisar_png(ruta: &Path, nombre: &str, copia: &Path) -> Result<(Vec<String>, String), String> {
    let Ok(bytes) = fs::read(ruta) else { return Ok((vec!["No se encuentra el archivo PNG.".into()], String::new())) };
    let imagen = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png).ok().filter(|_| nombre.to_lowercase().ends_with(".png"));
    let Some(imagen) = imagen else { return Ok((vec!["El archivo no es un PNG válido.".into()], String::new())) };
    if !imagen.to_rgba8().pixels().any(|p| p[3] < 255) {
        return Ok((vec!["El PNG no contiene transparencia.".into()], String::new()));
    }
    fs::copy(ruta, copia).map_err(|e| e.to_string())?;
    Ok((Vec::new(), huella(&bytes)))
}

/// Guarda las prendas del lote (menos las duplicadas). Si una falla, borra
/// las que ya había guardado.
pub fn aprobar_lote(lote: &LoteImportacion) -> Result<Vec<(PrendaImportada, Guardada)>, String> {
    if lote.prendas.iter().any(|p| !p.errores.is_empty()) {
        return Err("El lote contiene prendas con errores.".into());
    }
    let mut hechas: Vec<(PrendaImportada, Guardada)> = Vec::new();
    for prenda in lote.prendas.iter().filter(|p| p.duplicada.is_none()) {
        let guardada = leer_del_lote(&lote.id, &prenda.archivo)
            .and_then(|bytes| ropa_imagenes::importar_prenda(&prenda.id, &bytes, &prenda.categoria).map_err(|e| e.to_string()));
        match guardada {
            Ok(g) => hechas.push((prenda.clone(), g)),
            Err(e) => {
                deshacer(&hechas);
                return Err(e);
            }
        }
    }
    Ok(hechas)
}

/// `rollbackApprovedAssets`.
pub fn deshacer(hechas: &[(PrendaImportada, Guardada)]) {
    for (_, g) in hechas {
        ropa_imagenes::borrar(&g.imagen);
        ropa_imagenes::borrar(&g.miniatura);
    }
}

/// Borra la copia del lote, solo si está en la carpeta de Rust.
pub fn borrar_lote(id: &str) {
    let carpeta = carpeta_ropa().join("imports").join(id_seguro(id));
    let _ = fs::remove_dir_all(carpeta);
}

fn leer_del_lote(lote: &str, archivo: &str) -> Result<Vec<u8>, String> {
    let nombre = nombre_seguro(archivo);
    let rutas: [PathBuf; 2] = [carpeta_ropa(), carpeta_ropa_flutter()].map(|raiz| raiz.join("imports").join(id_seguro(lote)).join(&nombre));
    rutas.iter().find_map(|r| fs::read(r).ok()).ok_or_else(|| format!("No se encuentra {nombre} en el lote."))
}

fn id_lote(valor: &str) -> String {
    let seguro = id_seguro(valor);
    if seguro.is_empty() {
        let micros = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_micros());
        format!("ropa-{micros}")
    } else {
        seguro
    }
}

/// `_safeFileName`: el último tramo de la ruta con caracteres seguros.
fn nombre_seguro(valor: &str) -> String {
    let ultimo = valor.replace('\\', "/").rsplit('/').next().unwrap_or_default().to_owned();
    ultimo.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '-' }).collect()
}

fn cadenas(valor: Option<&Value>) -> Vec<String> {
    valor
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |v| v.iter().filter_map(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect())
}
