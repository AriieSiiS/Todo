//! Recetas y menús semanales (`todo_workspace_recetas.dart` y las
//! consultas de `recipes_page.dart`). Las imágenes se copian aparte; los
//! comandos que las cambian devuelven las rutas que ya no se usan.

use todo_dominio::fecha::FechaHora;
use todo_dominio::recetas::{sin_repetir, DiaMenu, EntradaMenu, IngredienteReceta, MenuSemanal, Receta, TipoComida};
use todo_dominio::Extra;

use crate::busqueda::normalizar;
use crate::recetas_clasificador::clasificar;
use crate::tareas::nuevo_id;
use crate::Espacio;

pub const SIN_CATEGORIA: &str = "Sin categoría";

/// Lo que se edita de una receta (también lo que da un importador).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DatosReceta {
    pub titulo: String,
    pub descripcion: String,
    pub categoria: String,
    pub cocina: String,
    pub raciones: i64,
    pub minutos_preparacion: i64,
    pub minutos_coccion: i64,
    pub ingredientes: Vec<IngredienteReceta>,
    pub pasos: Vec<String>,
    pub etiquetas: Vec<String>,
    pub fuente: String,
    pub fuente_imagen: String,
}

/// Filtros del catálogo: búsqueda, categoría («Todas» = ninguna) y favoritas.
pub struct FiltroRecetas<'a> {
    pub consulta: &'a str,
    pub categoria: Option<&'a str>,
    pub favoritas: bool,
}

impl Espacio {
    pub fn receta(&self, id: &str) -> Option<&Receta> {
        self.estado.recetas.iter().find(|r| r.id == id)
    }

    pub fn menu_semanal(&self, id: &str) -> Option<&MenuSemanal> {
        self.estado.menus.iter().find(|m| m.id == id)
    }

    fn recetas_activas(&self) -> impl Iterator<Item = &Receta> {
        self.estado.recetas.iter().filter(|r| !r.archivada)
    }

    /// Categorías de las recetas activas, sin repetir y en orden.
    pub fn categorias_recetas(&self) -> Vec<String> {
        let mut lista: Vec<String> = self.recetas_activas().map(|r| r.categoria.trim().to_owned()).filter(|c| !c.is_empty()).collect();
        lista.sort();
        lista.dedup();
        lista
    }

    /// (activas, favoritas, de cada categoría) para las pastillas.
    pub fn cuantas_recetas(&self, categoria: Option<&str>) -> usize {
        self.recetas_activas().filter(|r| categoria.is_none_or(|c| r.categoria == c)).count()
    }

    pub fn cuantas_favoritas(&self) -> usize {
        self.recetas_activas().filter(|r| r.favorita).count()
    }

    /// Recetas que pasan los filtros: primero las favoritas, luego por título.
    pub fn catalogo_recetas(&self, f: &FiltroRecetas) -> Vec<&Receta> {
        let consulta = normalizar(f.consulta.trim());
        let mut lista: Vec<&Receta> = self
            .recetas_activas()
            .filter(|r| !f.favoritas || r.favorita)
            .filter(|r| f.categoria.is_none_or(|c| r.categoria == c))
            .filter(|r| consulta.is_empty() || normalizar(&texto_busqueda(r)).contains(&consulta))
            .collect();
        lista.sort_by(|a, b| b.favorita.cmp(&a.favorita).then_with(|| a.titulo.to_lowercase().cmp(&b.titulo.to_lowercase())));
        lista
    }

    /// Recetas para elegir una comida: las que encajan primero.
    pub fn recetas_para_comida(&self, consulta: &str, comida: TipoComida) -> Vec<&Receta> {
        let consulta = normalizar(consulta.trim());
        let encaja = |r: &Receta| encaja_en(r, comida);
        let mut lista: Vec<&Receta> = self
            .recetas_activas()
            .filter(|r| consulta.is_empty() || normalizar(&format!("{} {} {}", r.titulo, r.categoria, r.etiquetas.join(" "))).contains(&consulta))
            .collect();
        lista.sort_by(|a, b| encaja(b).cmp(&encaja(a)).then_with(|| a.titulo.cmp(&b.titulo)));
        lista
    }

    /// Menús sin archivar, por título de mayor a menor (como en Flutter).
    pub fn menus_activos(&self) -> Vec<&MenuSemanal> {
        let mut lista: Vec<&MenuSemanal> = self.estado.menus.iter().filter(|m| !m.archivado).collect();
        lista.sort_by(|a, b| b.titulo.cmp(&a.titulo));
        lista
    }

    /// `recipesForWeeklyMenu` con `allRecipeIds`: las de sus comidas.
    pub fn recetas_del_menu(&self, menu: &MenuSemanal) -> Vec<&Receta> {
        sin_repetir(menu.entradas().into_iter().map(|e| e.receta)).iter().filter_map(|id| self.receta(id)).collect()
    }

    /// Pestañas visibles de Recetas (`visibleTabs`).
    pub fn pestanas_recetas(&self) -> Vec<&'static str> {
        let ocultas = self.estado.visibilidad.get("hiddenTabs").and_then(|t| t.get("recipes")).and_then(serde_json::Value::as_array);
        let oculta = |id: &str| ocultas.is_some_and(|l| l.iter().any(|v| v.as_str() == Some(id)));
        let visibles: Vec<&'static str> = ["recipes", "menus"].into_iter().filter(|id| !oculta(id)).collect();
        if visibles.is_empty() {
            vec!["recipes"]
        } else {
            visibles
        }
    }

    pub fn crear_receta(&mut self, d: DatosReceta) -> String {
        let ahora = FechaHora::local(self.ahora());
        let id = nuevo_id("recipe");
        let receta = Receta {
            id: id.clone(),
            titulo: limpio(&d.titulo, "Receta sin nombre"),
            descripcion: d.descripcion.trim().into(),
            categoria: limpio(&d.categoria, SIN_CATEGORIA),
            cocina: d.cocina.trim().into(),
            raciones: d.raciones.clamp(1, 1000),
            minutos_preparacion: d.minutos_preparacion.clamp(0, 10080),
            minutos_coccion: d.minutos_coccion.clamp(0, 10080),
            ingredientes: ingredientes_limpios(d.ingredientes),
            pasos: lineas_limpias(&d.pasos),
            etiquetas: sin_repetir(lineas_limpias(&d.etiquetas)),
            fuente: d.fuente.trim().into(),
            fuente_imagen: d.fuente_imagen.trim().into(),
            imagen: String::new(),
            miniatura: String::new(),
            sha_imagen: String::new(),
            favorita: false,
            archivada: false,
            creada: Some(ahora.clone()),
            actualizada: Some(ahora),
            extra: Extra::new(),
        };
        self.estado.recetas.push(receta);
        self.marcar_cambio();
        id
    }

    fn con_receta(&mut self, id: &str, cambio: impl FnOnce(&mut Receta)) {
        let ahora = FechaHora::local(self.ahora());
        if let Some(r) = self.estado.recetas.iter_mut().find(|r| r.id == id) {
            cambio(r);
            r.actualizada = Some(ahora);
            self.marcar_cambio();
        }
    }

    /// `updateRecipe` desde el editor (la imagen y su origen no cambian).
    pub fn editar_receta(&mut self, id: &str, d: DatosReceta) {
        self.con_receta(id, |r| {
            r.titulo = d.titulo.trim().into();
            r.descripcion = d.descripcion.trim().into();
            r.categoria = limpio(&d.categoria, SIN_CATEGORIA);
            r.cocina = d.cocina.trim().into();
            r.raciones = d.raciones.clamp(1, 1000);
            r.minutos_preparacion = d.minutos_preparacion.clamp(0, 10080);
            r.minutos_coccion = d.minutos_coccion.clamp(0, 10080);
            r.ingredientes = ingredientes_limpios(d.ingredientes);
            r.pasos = lineas_limpias(&d.pasos);
            r.etiquetas = sin_repetir(lineas_limpias(&d.etiquetas));
            r.fuente = d.fuente.trim().into();
        });
    }

    pub fn alternar_receta_favorita(&mut self, id: &str) {
        self.con_receta(id, |r| r.favorita = !r.favorita);
    }

    pub fn archivar_receta(&mut self, id: &str) {
        self.con_receta(id, |r| r.archivada = true);
    }

    /// Borra la receta y devuelve sus imágenes para borrarlas.
    pub fn borrar_receta(&mut self, id: &str) -> Vec<String> {
        let Some(n) = self.estado.recetas.iter().position(|r| r.id == id) else { return Vec::new() };
        let r = self.estado.recetas.remove(n);
        self.marcar_cambio();
        [r.imagen, r.miniatura].into_iter().filter(|p| !p.is_empty()).collect()
    }

    /// Pone una imagen nueva y devuelve las anteriores que ya no se usan.
    /// `origen` es la dirección de la que se descargó, si se descargó.
    pub fn poner_imagen_receta(&mut self, id: &str, (imagen, miniatura, sha): (&str, &str, &str), origen: Option<&str>) -> Vec<String> {
        let mut viejas = Vec::new();
        self.con_receta(id, |r| {
            viejas = [&r.imagen, &r.miniatura].into_iter().filter(|p| !p.is_empty() && *p != imagen && *p != miniatura).cloned().collect();
            (r.imagen, r.miniatura, r.sha_imagen) = (imagen.into(), miniatura.into(), sha.into());
            if let Some(o) = origen {
                r.fuente_imagen = o.into();
            }
        });
        // Al descargar, Flutter no borra las anteriores.
        if origen.is_some() {
            viejas.clear();
        }
        viejas
    }

    /// `setWeeklyMenuMeal`: pone o quita el plato de un día y una comida.
    pub fn poner_comida(&mut self, menu: &str, dia: DiaMenu, comida: TipoComida, receta: Option<&str>) {
        let valida = receta.filter(|r| self.receta(r).is_some()).map(str::to_owned);
        let ahora = FechaHora::local(self.ahora());
        let Some(m) = self.estado.menus.iter_mut().find(|m| m.id == menu) else { return };
        let mut entradas: Vec<EntradaMenu> = m.entradas().into_iter().filter(|e| e.dia != dia || e.comida != comida).collect();
        if let Some(receta) = valida {
            entradas.push(EntradaMenu { id: nuevo_id("weekly-meal"), dia, comida, receta });
        }
        entradas.sort_by_key(|e| (e.dia, e.comida));
        m.poner_entradas(entradas);
        m.actualizado = Some(ahora);
        self.marcar_cambio();
    }
}

fn texto_busqueda(r: &Receta) -> String {
    let ingredientes = r.ingredientes.iter().map(|i| i.texto.as_str());
    let partes = [r.titulo.as_str(), &r.descripcion, &r.categoria, &r.cocina].into_iter().chain(r.etiquetas.iter().map(String::as_str)).chain(ingredientes);
    partes.collect::<Vec<_>>().join(" ")
}

/// `_recipeFitsMeal`: la categoría sugiere esa comida.
pub fn encaja_en(r: &Receta, comida: TipoComida) -> bool {
    let c = r.categoria.to_lowercase();
    match comida {
        TipoComida::Desayuno => c.contains("desayuno"),
        TipoComida::Comida => c.contains("comida"),
        TipoComida::Merienda => c.contains("snack") || c.contains("postre"),
        TipoComida::Cena => c.contains("cena"),
    }
}

fn limpio(texto: &str, si_vacio: &str) -> String {
    let t = texto.trim();
    if t.is_empty() {
        si_vacio.into()
    } else {
        t.into()
    }
}

fn lineas_limpias(lineas: &[String]) -> Vec<String> {
    lineas.iter().map(|l| l.trim().to_owned()).filter(|l| !l.is_empty()).collect()
}

/// `_normalizedRecipeIngredients`: sin espacios sobrantes y clasificados.
fn ingredientes_limpios(lista: Vec<IngredienteReceta>) -> Vec<IngredienteReceta> {
    lista
        .into_iter()
        .map(|mut i| {
            (i.texto, i.grupo) = (i.texto.trim().into(), i.grupo.trim().into());
            i
        })
        .filter(|i| !i.texto.is_empty())
        .map(clasificar)
        .collect()
}

/// `_recipeDuration`.
pub fn duracion(r: &Receta) -> String {
    let total = r.minutos();
    match (total, total / 60, total % 60) {
        (..=0, _, _) => "Tiempo pendiente".into(),
        (1..=59, _, _) => format!("{total} min"),
        (_, h, 0) => format!("{h} h"),
        (_, h, m) => format!("{h} h {m} min"),
    }
}

/// `_formatEuroCents`: sin decimales si son euros justos.
pub fn euros(centimos: i64) -> String {
    if centimos % 100 == 0 {
        format!("{} €", centimos / 100)
    } else {
        format!("{:.2} €", centimos as f64 / 100.0).replace('.', ",")
    }
}

pub fn nombre_dia(d: DiaMenu) -> &'static str {
    match d {
        DiaMenu::Lunes => "Lunes",
        DiaMenu::Martes => "Martes",
        DiaMenu::Miercoles => "Miércoles",
        DiaMenu::Jueves => "Jueves",
        DiaMenu::Viernes => "Viernes",
        DiaMenu::Sabado => "Sábado",
        DiaMenu::Domingo => "Domingo",
    }
}

pub fn nombre_comida(c: TipoComida) -> &'static str {
    match c {
        TipoComida::Desayuno => "Desayuno",
        TipoComida::Comida => "Comida",
        TipoComida::Merienda => "Merienda",
        TipoComida::Cena => "Cena",
    }
}

/// «1 ración» / «n raciones».
pub fn raciones(n: i64) -> String {
    format!("{n} {}", if n == 1 { "ración" } else { "raciones" })
}

/// «n comidas planificadas», en singular si es una.
pub fn comidas_planificadas(n: usize) -> String {
    if n == 1 {
        "1 comida planificada".to_owned()
    } else {
        format!("{n} comidas planificadas")
    }
}
