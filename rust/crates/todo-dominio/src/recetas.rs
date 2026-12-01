//! Recetas (`Recipe`) y menús semanales (`WeeklyMenu`). Las rutas de imagen
//! son relativas a la carpeta `recipes`.

use serde::{Deserialize, Deserializer, Serialize};

use crate::enumerado_texto;
use crate::fecha::FechaHora;
use crate::Extra;

enumerado_texto!(
    /// Ingrediente para comprar o condimento de despensa (`RecipeIngredientKind`).
    TipoIngrediente por_defecto Ingrediente {
    Ingrediente = "ingredient", Condimento = "condiment",
});

enumerado_texto!(
    /// Día de un menú (`WeeklyMenuDay`).
    DiaMenu por_defecto Lunes {
    Lunes = "monday", Martes = "tuesday", Miercoles = "wednesday", Jueves = "thursday",
    Viernes = "friday", Sabado = "saturday", Domingo = "sunday",
});

enumerado_texto!(
    /// Comida del día (`WeeklyMealType`).
    TipoComida por_defecto Comida {
    Desayuno = "breakfast", Comida = "lunch", Merienda = "snack", Cena = "dinner",
});

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IngredienteReceta {
    #[serde(rename = "text", default)]
    pub texto: String,
    #[serde(rename = "group", default)]
    pub grupo: String,
    #[serde(rename = "kind", default)]
    pub tipo: TipoIngrediente,
}

impl IngredienteReceta {
    pub fn nuevo(texto: &str) -> Self {
        Self { texto: texto.to_owned(), grupo: String::new(), tipo: TipoIngrediente::Ingrediente }
    }

    pub fn es_condimento(&self) -> bool {
        self.tipo == TipoIngrediente::Condimento
    }
}

/// Las recetas antiguas guardan los ingredientes como texto suelto.
#[derive(Deserialize)]
#[serde(untagged)]
enum IngredienteCrudo {
    Texto(String),
    Completo(IngredienteReceta),
}

fn ingredientes<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<IngredienteReceta>, D::Error> {
    let crudos = Option::<Vec<IngredienteCrudo>>::deserialize(d)?.unwrap_or_default();
    let lista = crudos.into_iter().map(|c| match c {
        IngredienteCrudo::Texto(t) => IngredienteReceta::nuevo(&t),
        IngredienteCrudo::Completo(i) => i,
    });
    Ok(lista.filter(|i| !i.texto.trim().is_empty()).collect())
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Receta {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "title", default = "sin_nombre")]
    pub titulo: String,
    #[serde(rename = "description", default)]
    pub descripcion: String,
    #[serde(rename = "category", default = "sin_categoria")]
    pub categoria: String,
    #[serde(rename = "cuisine", default)]
    pub cocina: String,
    #[serde(rename = "servings", default = "uno")]
    pub raciones: i64,
    #[serde(rename = "prepMinutes", default)]
    pub minutos_preparacion: i64,
    #[serde(rename = "cookMinutes", default)]
    pub minutos_coccion: i64,
    #[serde(rename = "ingredients", default, deserialize_with = "ingredientes")]
    pub ingredientes: Vec<IngredienteReceta>,
    #[serde(rename = "instructions", default)]
    pub pasos: Vec<String>,
    #[serde(rename = "tags", default)]
    pub etiquetas: Vec<String>,
    #[serde(rename = "sourceUrl", default)]
    pub fuente: String,
    #[serde(rename = "imageSourceUrl", default)]
    pub fuente_imagen: String,
    #[serde(rename = "imagePath", default)]
    pub imagen: String,
    #[serde(rename = "thumbnailPath", default)]
    pub miniatura: String,
    #[serde(rename = "imageSha256", default)]
    pub sha_imagen: String,
    #[serde(rename = "favorite", default)]
    pub favorita: bool,
    #[serde(rename = "archived", default)]
    pub archivada: bool,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub creada: Option<FechaHora>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub actualizada: Option<FechaHora>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Receta {
    /// `totalMinutes`.
    pub fn minutos(&self) -> i64 {
        self.minutos_preparacion + self.minutos_coccion
    }

    /// Ruta de la miniatura si la hay, si no la de la imagen.
    pub fn ruta_miniatura(&self) -> &str {
        if self.miniatura.is_empty() {
            &self.imagen
        } else {
            &self.miniatura
        }
    }
}

fn sin_nombre() -> String {
    "Receta sin nombre".into()
}

fn sin_categoria() -> String {
    "Sin categoría".into()
}

fn uno() -> i64 {
    1
}

fn menu_semanal() -> String {
    "Menú semanal".into()
}

/// Producto de la lista de un menú (`WeeklyMenuShoppingItem`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArticuloMenu {
    #[serde(rename = "name", default)]
    pub nombre: String,
    #[serde(rename = "group", default)]
    pub grupo: String,
    #[serde(rename = "priceCents", default)]
    pub centimos: i64,
}

/// Plato de un día y una comida (`WeeklyMenuEntry`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EntradaMenu {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "day", default)]
    pub dia: DiaMenu,
    #[serde(rename = "mealType", default)]
    pub comida: TipoComida,
    #[serde(rename = "recipeId", default)]
    pub receta: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MenuSemanal {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "title", default = "menu_semanal")]
    pub titulo: String,
    #[serde(rename = "description", default)]
    pub descripcion: String,
    #[serde(rename = "people", default = "uno")]
    pub personas: i64,
    #[serde(rename = "totalPriceCents", default)]
    pub centimos: i64,
    #[serde(rename = "recipeIds", default)]
    recetas: Vec<String>,
    #[serde(rename = "shoppingListRecipeIds", default)]
    recetas_lista: Vec<String>,
    #[serde(rename = "mealEntries", default)]
    entradas: Vec<EntradaMenu>,
    #[serde(rename = "shoppingItems", default)]
    articulos: Vec<ArticuloMenu>,
    #[serde(rename = "sourceUrl", default)]
    pub fuente: String,
    #[serde(rename = "imageSourceUrl", default)]
    pub fuente_imagen: String,
    #[serde(rename = "imagePath", default)]
    pub imagen: String,
    #[serde(rename = "thumbnailPath", default)]
    pub miniatura: String,
    #[serde(rename = "imageSha256", default)]
    pub sha_imagen: String,
    #[serde(rename = "archived", default)]
    pub archivado: bool,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub creado: Option<FechaHora>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub actualizado: Option<FechaHora>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl MenuSemanal {
    /// `mealEntries`: las de un menú antiguo sin comidas salen de sus
    /// recetas, una por día a la hora de comer.
    pub fn entradas(&self) -> Vec<EntradaMenu> {
        let validas: Vec<EntradaMenu> = self.entradas.iter().filter(|e| !e.receta.trim().is_empty()).cloned().collect();
        if !validas.is_empty() {
            return validas;
        }
        let dias = DiaMenu::TODOS;
        let antiguas = self.recetas.iter().enumerate().map(|(n, r)| EntradaMenu {
            id: format!("legacy-{}", n + 1),
            dia: dias[n % dias.len()],
            comida: TipoComida::Comida,
            receta: r.clone(),
        });
        antiguas.collect()
    }

    /// `recipeIds`: los guardados o, si no hay, los de las comidas.
    pub fn recetas(&self) -> Vec<String> {
        if self.recetas.is_empty() {
            sin_repetir(self.entradas().into_iter().map(|e| e.receta))
        } else {
            self.recetas.clone()
        }
    }

    /// `shoppingListRecipeIds`: recetas para las que se hizo la lista.
    pub fn recetas_lista(&self) -> Vec<String> {
        if self.recetas_lista.is_empty() {
            self.recetas()
        } else {
            self.recetas_lista.clone()
        }
    }

    /// `shoppingItems` con nombre.
    pub fn articulos(&self) -> Vec<ArticuloMenu> {
        self.articulos.iter().filter(|a| !a.nombre.trim().is_empty()).cloned().collect()
    }

    /// Cambia las comidas (y con ellas las recetas).
    pub fn poner_entradas(&mut self, entradas: Vec<EntradaMenu>) {
        self.recetas = sin_repetir(entradas.iter().map(|e| e.receta.clone()));
        self.entradas = entradas;
    }
}

/// Quita repetidos conservando el orden (`toSet().toList()`).
pub fn sin_repetir(lista: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut vistos = Vec::new();
    for x in lista {
        if !vistos.contains(&x) {
            vistos.push(x);
        }
    }
    vistos
}
