//! Mete en `todo_lan_agent.exe` el icono de Todo y su versión.

use std::error::Error;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=recursos/todo.rc");
    println!("cargo:rerun-if-changed=recursos/todo.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    let carpeta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("recursos");
    let version = env!("CARGO_PKG_VERSION");
    let icono = carpeta.join("todo.ico").display().to_string().replace('\\', "/");
    let plantilla = std::fs::read_to_string(carpeta.join("todo.rc"))?;
    let rc = plantilla.replace("@NUMERO@", &format!("{},0", version.replace('.', ","))).replace("@TEXTO@", version).replace("@ICONO@", &icono);
    let destino = PathBuf::from(std::env::var("OUT_DIR")?).join("todo.rc");
    std::fs::write(&destino, rc)?;
    embed_resource::compile(&destino, embed_resource::NONE).manifest_optional()?;
    Ok(())
}
