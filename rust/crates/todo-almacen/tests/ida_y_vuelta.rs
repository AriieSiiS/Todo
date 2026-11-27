//! Prueba de ida y vuelta con datos reales: leer el snapshot en Rust y volver
//! a escribirlo no debe cambiar nada. Usa la copia de `Documents\Todo-rust`
//! (o la ruta de `TODO_SNAPSHOT_PRUEBA`); si no existe, la prueba se omite.

use std::path::PathBuf;

use todo_almacen::comparar::diferencias;
use todo_dominio::Estado;

fn snapshots() -> Vec<PathBuf> {
    let mut rutas = vec![todo_almacen::rutas::archivo_estado()];
    if let Some(extra) = std::env::var_os("TODO_SNAPSHOT_PRUEBA") {
        rutas.push(PathBuf::from(extra));
    }
    rutas.into_iter().filter(|r| r.exists()).collect()
}

#[test]
fn leer_y_reescribir_no_pierde_nada() {
    for ruta in snapshots() {
        let texto = std::fs::read_to_string(&ruta).unwrap();
        let original: serde_json::Value = serde_json::from_str(&texto).unwrap();
        let estado: Estado = serde_json::from_str(&texto).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
        let copia = serde_json::to_value(&estado).unwrap();
        let fallos = diferencias(&original, &copia);
        assert!(fallos.is_empty(), "{}: {} diferencias\n{}", ruta.display(), fallos.len(), fallos[..fallos.len().min(40)].join("\n"));
    }
}
