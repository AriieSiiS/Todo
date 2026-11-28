//! Editor de texto por bloques de las notas (lo que hacía `appflowy_editor`):
//! párrafos, títulos, listas, tareas, citas, imágenes y divisores, con
//! negrita, cursiva y demás dentro de cada bloque.
//!
//! - `markdown`: paso entre Markdown y bloques, sin GPUI.
//! - `editor`: los bloques vivos y lo que pasa al escribir.
//! - `vista`: cómo se dibuja cada bloque.
//! - `barra`: el menú de la «/».
//! - `imagen`: bloques de imagen (ruta o base64).

mod barra;
mod editor;
mod imagen;
pub mod markdown;
mod vista;

pub use editor::{EditorBloques, EventoEditor, Modo};
