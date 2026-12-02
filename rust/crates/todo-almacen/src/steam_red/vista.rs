//! «Actualizar logros de esta vista» (`_refreshVisibleGames`): renueva los
//! logros de los juegos que se ven y cuenta los desbloqueados nuevos.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use super::{app_enlazada, enlazar, juegos, logros, vinculo};
use crate::rutas;

/// Un juego de la vista.
pub struct Ficha {
    pub id: String,
    pub titulo: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Recuento {
    pub actualizados: usize,
    pub nuevos: usize,
    pub sin_referencia: usize,
    pub sin_enlace: usize,
    pub con_errores: usize,
}

impl Recuento {
    /// «Actualizados: 3 · Logros nuevos: 1 · Sin enlace: 2».
    pub fn texto(&self) -> String {
        let mut partes = vec![format!("Actualizados: {}", self.actualizados), format!("Logros nuevos: {}", self.nuevos)];
        let extras = [("Sin referencia previa", self.sin_referencia), ("Sin enlace", self.sin_enlace), ("Con errores", self.con_errores)];
        partes.extend(extras.iter().filter(|(_, n)| *n > 0).map(|(t, n)| format!("{t}: {n}")));
        partes.join(" · ")
    }
}

/// Ids de los logros desbloqueados de una respuesta o de `logros.json`.
fn desbloqueados(datos: &Value) -> Option<HashSet<String>> {
    let lista = datos.get("achievements")?.as_array()?;
    let hechos = lista.iter().filter(|l| l.get("unlocked") == Some(&Value::Bool(true)));
    Some(hechos.filter_map(|l| l.get("id")?.as_str().map(str::to_owned)).collect())
}

fn guardados(app: u64) -> Option<Value> {
    let ruta = rutas::carpeta_flutter("steam_icons").join(app.to_string()).join("logros.json");
    serde_json::from_str(&std::fs::read_to_string(ruta).ok()?).ok()
}

/// Renueva un juego (una sola vez por app) y suma los logros nuevos.
fn renovar(app: u64, recuento: &mut Recuento) -> Result<(), String> {
    let antes = guardados(app).as_ref().and_then(desbloqueados);
    let despues = logros(app, true)?;
    match (antes, desbloqueados(&despues)) {
        (Some(antes), Some(despues)) => recuento.nuevos += despues.difference(&antes).count(),
        _ => recuento.sin_referencia += 1,
    }
    Ok(())
}

/// El juego de la ficha, enlazándolo si hace falta. `None` si no tiene.
fn app_de(ficha: &Ficha, catalogo: &[Value]) -> Result<Option<u64>, String> {
    let Some(app) = app_enlazada(&ficha.id, &ficha.titulo, catalogo)? else { return Ok(None) };
    let actual = vinculo(&ficha.id)?;
    if actual.get("appid").and_then(Value::as_u64) != Some(app) {
        enlazar(&ficha.id, app, &ficha.titulo, actual.get("link_version").and_then(Value::as_str))?;
    }
    Ok(Some(app))
}

pub fn actualizar(fichas: &[Ficha]) -> Result<Recuento, String> {
    let catalogo = juegos(true)?;
    let mut recuento = Recuento::default();
    let mut hechos: HashMap<u64, bool> = HashMap::new();
    for ficha in fichas {
        let app = match app_de(ficha, &catalogo) {
            Ok(Some(app)) => app,
            Ok(None) => {
                recuento.sin_enlace += 1;
                continue;
            }
            Err(_) => {
                recuento.con_errores += 1;
                continue;
            }
        };
        let bien = *hechos.entry(app).or_insert_with(|| renovar(app, &mut recuento).is_ok());
        if bien {
            recuento.actualizados += 1;
        } else {
            recuento.con_errores += 1;
        }
    }
    Ok(recuento)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn texto_del_recuento() {
        let r = Recuento { actualizados: 3, nuevos: 1, sin_enlace: 2, ..Recuento::default() };
        assert_eq!(r.texto(), "Actualizados: 3 · Logros nuevos: 1 · Sin enlace: 2");
        let datos = serde_json::json!({"achievements": [{"id": "a", "unlocked": true}, {"id": "b", "unlocked": false}]});
        assert_eq!(desbloqueados(&datos), Some(HashSet::from(["a".to_owned()])));
    }
}
