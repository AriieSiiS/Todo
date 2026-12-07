//! Las pruebas de `kindle_lore_test.dart`.

use std::collections::HashMap;
use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::{json, Value};

use super::catalogo;

fn escribir(ruta: &Path, texto: &str) {
    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta).unwrap_or_else(|e| panic!("{e}"));
    }
    std::fs::write(ruta, texto).unwrap_or_else(|e| panic!("{e}"));
}

fn preparar(ficha: &str) -> tempfile::TempDir {
    let vault = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    escribir(&vault.path().join("Libro.md"), "---\ncapitulo_actual: 1\n---\n# La expedición\n");
    escribir(&vault.path().join("Fichas/Íñigo Álvarez.md"), ficha);
    let config = json!({"vault": vault.path(), "libros": [{"id": "expedicion", "nota": "Libro.md", "fichas": ["Fichas"]}]});
    escribir(&vault.path().join("config.json"), &config.to_string());
    vault
}

fn bytes(archivos: &Value, clave: &str) -> Vec<u8> {
    STANDARD.decode(archivos[clave].as_str().unwrap_or_default()).unwrap_or_default()
}

/// Las entradas del diccionario: palabra → definición.
fn leer(archivos: &Value) -> HashMap<String, String> {
    let (indice, definiciones) = (bytes(archivos, "idx"), bytes(archivos, "dict"));
    let info = String::from_utf8(bytes(archivos, "ifo")).unwrap_or_default();
    let mut salida = HashMap::new();
    let mut cursor = 0;
    while let Some(fin) = indice[cursor..].iter().position(|b| *b == 0).map(|p| p + cursor) {
        let numero = |desde: usize| u32::from_be_bytes(indice[desde..desde + 4].try_into().unwrap_or_default()) as usize;
        let (inicio, largo) = (numero(fin + 1), numero(fin + 5));
        salida.insert(String::from_utf8_lossy(&indice[cursor..fin]).into_owned(), String::from_utf8_lossy(&definiciones[inicio..inicio + largo]).into_owned());
        cursor = fin + 9;
    }
    assert!(info.contains("bookname=Lore · La expedición\n"));
    assert!(info.contains(&format!("wordcount={}\n", salida.len())));
    salida
}

fn fichas(vault: &Path) -> (HashMap<String, String>, String) {
    let catalogo = catalogo(&vault.join("config.json"), None).unwrap_or_else(|e| panic!("{e}"));
    (leer(&catalogo["books"][0]["files"]), catalogo["revision"].as_str().unwrap_or_default().to_owned())
}

const INIGO: &str = "---\ntipo: personaje\naliases:\n  - El Vigía\ncargo: \"[[Guardián|Capitán]]\"\nlegión: \"[[La Legión]]\"\nrelaciones: [\"[[Ari|Ariadna]]\", \"[[Brais]]\"]\n---\n[[Índice|← Índice]]\n\n![[retrato.png|180]]\n\nEs **aliado** de [[Ari|Ariadna]] en el capítulo 7.\n";

#[test]
fn publica_las_fichas_y_los_alias() {
    let vault = preparar(INIGO);
    let (fichas, revision) = fichas(vault.path());
    let ficha = fichas["Íñigo Álvarez"].clone();
    assert_eq!(fichas["El Vigía"], format!("<p>Íñigo Álvarez</p>{ficha}"));
    assert_eq!(fichas["Álvarez"], format!("<p>Íñigo Álvarez</p>{ficha}"));
    for parte in
        ["Es <strong>aliado</strong> de Ariadna en el capítulo 7.", "Cargo: Capitán", "Legión: La Legión", "Alias: El Vigía", "Relaciones: Ariadna, Brais"]
    {
        assert!(ficha.contains(parte), "falta {parte} en {ficha}");
    }
    assert!(!ficha.contains("retrato"));
    let config = vault.path().join("config.json");
    assert!(catalogo(&config, Some(&revision)).unwrap_or_default().get("books").is_none());
    escribir(&vault.path().join("Fichas/Íñigo Álvarez.md"), "---\ntipo: personaje\n---\nTexto editado.");
    assert_ne!(catalogo(&config, Some(&revision)).unwrap_or_default()["revision"].as_str(), Some(revision.as_str()));
}

#[test]
fn enlaza_el_destino_y_conserva_los_nombres_sin_ficha() {
    let vault = preparar(
        "---\ntipo: personaje\nrelaciones: [\"[[Fichas/Personajes/Élia Mayor#Historia|Élia & compañía]]\", \"[[Brais]]\"]\n---\nGuardián <del norte>.\n",
    );
    escribir(&vault.path().join("Fichas/Personajes/Élia Mayor.md"), "---\ntipo: personaje\n---\nFicha de Élia.");
    let (fichas, _) = fichas(vault.path());
    let ficha = &fichas["Íñigo Álvarez"];
    assert!(ficha.contains("href=\"bword://%C3%89lia%20Mayor\""), "{ficha}");
    assert!(ficha.contains("Élia &amp; compañía</a>, Brais"), "{ficha}");
    assert!(ficha.contains("Guardián &lt;del norte&gt;."), "{ficha}");
    assert!(!ficha.contains("bword://Brais"));
    assert!(!ficha.contains("Íñigo Álvarez"));
    assert!(fichas["Élia Mayor"].contains("Ficha de Élia."));
}

#[test]
fn conserva_la_nota_completa_sin_imagenes() {
    let parrafo = vec!["oración extensa"; 45].join(" ");
    let nota = format!(
        "---\ntipo: personaje\nmilenio: \"31.º milenio\"\narmadura: Servoarmadura\nnúmero: 63\nrelaciones: [\"[[Íñigo Álvarez]]\"]\n---\n\n[[Indice|← Warhammer]]\n\n![[retratos/íñigo.jpg|180]]\n\n# Íñigo Álvarez\n\nPrimer párrafo. {parrafo}. Fin de la introducción.\n\n## Campaña\n\nSegundo párrafo con **énfasis** y un [[Íñigo Álvarez|enlace interno]].\n\n- Un hecho\n- Otro hecho\n\n> Una cita\n\n| Fase | Detalle |\n|---|---|\n| Una | [[Íñigo Álvarez\\|Íñigo]] |\n\n![Retrato adicional][retrato]\n\n[retrato]: retrato-secundario.png\n\n<img src=\"retrato-tercero.jpg\">\n\nÚltimo párrafo %% inserción privada %% visible.\n"
    );
    let vault = preparar(&nota);
    let (fichas, _) = fichas(vault.path());
    let ficha = &fichas["Íñigo Álvarez"];
    let partes = [
        "Fin de la introducción.",
        "<h2>Campaña</h2>",
        "<strong>énfasis</strong>",
        ">enlace interno</a>",
        "<li>Otro hecho</li>",
        "<blockquote>",
        "<table>",
        ">Íñigo</a>",
        "Último párrafo",
        "Milenio: 31.º milenio",
        "Armadura: Servoarmadura",
        "Número: 63",
    ];
    for parte in partes {
        assert!(ficha.contains(parte), "falta {parte} en {ficha}");
    }
    assert!(!ficha.contains("inserción privada"));
    assert!(!ficha.contains("retrato"), "{ficha}");
    let posicion = |texto: &str| ficha.find(texto).unwrap_or(usize::MAX);
    assert!(posicion("Primer párrafo") < posicion("Campaña"));
    assert!(posicion("← Warhammer") > posicion("Último"));
}
