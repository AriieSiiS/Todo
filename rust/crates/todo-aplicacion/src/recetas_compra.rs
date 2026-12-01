//! Tareas que salen de Recetas: la compra de una receta, la de un menú
//! (entero o una selección), una lista a mano y la de cocinar una receta.

use chrono::NaiveTime;
use todo_dominio::enumerados::OrigenTarea;
use todo_dominio::fecha::FechaHora;
use todo_dominio::organizacion::Categoria;
use todo_dominio::recetas::{sin_repetir, ArticuloMenu, EntradaMenu, MenuSemanal};
use todo_dominio::tarea::Tarea;
use todo_dominio::Extra;

use crate::recetas::{euros, raciones};
use crate::recetas_clasificador::para_comprar;
use crate::tareas::nuevo_id;
use crate::Espacio;

/// `Icons.shopping_cart_rounded` y `Icons.restaurant_rounded`.
const COMPRAS: (&str, u32, u32) = ("Compras", 0xFFDB_A62D, 0xF0171);
const COCINA: (&str, u32, u32) = ("Cocina", 0xFFC7_744E, 0xF0108);

impl Espacio {
    /// `_ensureTaskCategory`: la categoría con ese nombre (la crea si falta).
    fn categoria_recetas(&mut self, (nombre, color, icono): (&str, u32, u32)) -> String {
        if let Some(c) = self.estado.categorias.iter().find(|c| c.nombre.to_lowercase() == nombre.to_lowercase()) {
            return c.id.clone();
        }
        let id = nuevo_id("category");
        self.estado.categorias.push(Categoria {
            id: id.clone(),
            nombre: nombre.into(),
            descripcion: "Creada automáticamente desde Recetas.".into(),
            color,
            icono,
            activa: true,
            extra: Extra::new(),
        });
        id
    }

    /// Crea una tarea (o una subtarea de `padre`) en la categoría y el día.
    fn tarea_receta(&mut self, titulo: &str, descripcion: &str, categoria: &str, padre: Option<&str>) -> String {
        let dia = self.dia_logico().and_time(NaiveTime::MIN);
        let mut t = Tarea::nueva(nuevo_id("task"), titulo, self.siguiente_orden(padre));
        let descripcion = descripcion.trim();
        t.descripcion = (!descripcion.is_empty()).then(|| descripcion.to_owned());
        t.categorias = vec![categoria.to_owned()];
        t.programada = Some(FechaHora::local(dia));
        t.tarea_padre = padre.map(str::to_owned);
        let id = t.id.clone();
        self.estado.tareas.push(t);
        if let Some(i) = padre.and_then(|p| self.indice(p)) {
            self.estado.tareas[i].subtareas.push(id.clone());
        }
        id
    }

    fn lista_de_compra(&mut self, titulo: &str, descripcion: &str, productos: &[(String, String)]) -> String {
        let categoria = self.categoria_recetas(COMPRAS);
        let id = self.tarea_receta(titulo, descripcion, &categoria, None);
        if let Some(i) = self.indice(&id) {
            self.estado.tareas[i].origen = OrigenTarea::ListaCompra;
        }
        for (nombre, detalle) in productos {
            self.tarea_receta(nombre, detalle, &categoria, Some(&id));
        }
        self.marcar_cambio();
        id
    }

    /// `createRecipeShoppingTask`: «Comprar ingredientes para …».
    pub fn comprar_receta(&mut self, id: &str) -> Result<String, String> {
        let r = self.receta(id).ok_or("No se encuentra la receta.")?.clone();
        if r.ingredientes.is_empty() {
            return Err("La receta no tiene ingredientes.".into());
        }
        let nombres = sin_repetir_sin_mayusculas(r.ingredientes.iter().flat_map(para_comprar));
        let productos: Vec<(String, String)> = nombres.into_iter().map(|n| (n, String::new())).collect();
        let descripcion = format!("Lista generada desde Recetas · {}.", raciones(r.raciones));
        Ok(self.lista_de_compra(&format!("Comprar ingredientes para {}", r.titulo), &descripcion, &productos))
    }

    /// `createManualShoppingList`: una lista con un producto por línea.
    pub fn lista_a_mano(&mut self, titulo: &str, productos: &str) -> Result<String, String> {
        let nombres: Vec<(String, String)> = productos.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| (l.to_owned(), String::new())).collect();
        if titulo.trim().is_empty() || nombres.is_empty() {
            return Err("Escribe un nombre y al menos un producto.".into());
        }
        Ok(self.lista_de_compra(titulo, "", &nombres))
    }

    /// `createRecipeCookingTask`: «Preparar …» con un paso por subtarea.
    pub fn cocinar_receta(&mut self, id: &str) -> Result<String, String> {
        let r = self.receta(id).ok_or("No se encuentra la receta.")?.clone();
        let categoria = self.categoria_recetas(COCINA);
        let tiempo = if r.minutos() > 0 { format!("Tiempo estimado: {} min.", r.minutos()) } else { "Tiempo estimado pendiente.".into() };
        let tarea = self.tarea_receta(&format!("Preparar {}", r.titulo), &format!("{tiempo} · {}.", raciones(r.raciones)), &categoria, None);
        for (n, paso) in r.pasos.iter().enumerate() {
            self.tarea_receta(&format!("{}. {paso}", n + 1), "", &categoria, Some(&tarea));
        }
        self.marcar_cambio();
        Ok(tarea)
    }

    /// Comidas del menú cuya receta existe.
    pub fn entradas_disponibles(&self, menu: &MenuSemanal) -> Vec<EntradaMenu> {
        menu.entradas().into_iter().filter(|e| self.receta(&e.receta).is_some()).collect()
    }

    /// `weeklyMenuShoppingItemsForSelection`: la lista del menú si se eligen
    /// justo sus recetas; si no, la calculada con los ingredientes.
    pub fn articulos_de_seleccion(&self, menu: &MenuSemanal, elegidas: &[String]) -> (Vec<ArticuloMenu>, bool) {
        let entradas: Vec<EntradaMenu> = self.entradas_disponibles(menu).into_iter().filter(|e| elegidas.contains(&e.id)).collect();
        if usa_lista_del_menu(menu, &entradas) {
            (menu.articulos(), true)
        } else {
            (self.articulos_calculados(&entradas), false)
        }
    }

    /// `_shoppingItemsForWeeklyMenuEntries`: cada ingrediente una vez, con
    /// la receta como grupo.
    fn articulos_calculados(&self, entradas: &[EntradaMenu]) -> Vec<ArticuloMenu> {
        let mut vistos = Vec::new();
        let mut lista = Vec::new();
        for id in sin_repetir(entradas.iter().map(|e| e.receta.clone())) {
            let Some(r) = self.receta(&id) else { continue };
            for nombre in r.ingredientes.iter().flat_map(para_comprar) {
                let clave = nombre.trim().to_lowercase();
                if !clave.is_empty() && !vistos.contains(&clave) {
                    vistos.push(clave);
                    lista.push(ArticuloMenu { nombre: nombre.trim().into(), grupo: r.titulo.clone(), centimos: 0 });
                }
            }
        }
        lista
    }

    /// `createWeeklyMenuShoppingTask`: la compra del menú o de una selección
    /// (vacía = todo el menú).
    pub fn comprar_menu(&mut self, menu: &str, elegidas: &[String]) -> Result<String, String> {
        let m = self.menu_semanal(menu).ok_or("No se encuentra el menú semanal.")?.clone();
        let disponibles = self.entradas_disponibles(&m);
        let entradas: Vec<EntradaMenu> =
            if elegidas.is_empty() { disponibles.clone() } else { disponibles.iter().filter(|e| elegidas.contains(&e.id)).cloned().collect() };
        if entradas.is_empty() {
            return Err("Selecciona al menos una comida del menú.".into());
        }
        let completo = entradas.len() == disponibles.len();
        let de_la_lista = usa_lista_del_menu(&m, &entradas);
        let articulos = if de_la_lista { m.articulos() } else { self.articulos_calculados(&entradas) };
        if articulos.is_empty() {
            return Err("Las recetas elegidas no tienen ingredientes.".into());
        }
        let precio = if de_la_lista && m.centimos > 0 { format!(" · Presupuesto aproximado: {}.", euros(m.centimos)) } else { String::new() };
        let personas = format!("{} {}", m.personas, if m.personas == 1 { "persona" } else { "personas" });
        let descripcion = format!("Lista de compra del menú para {personas} · {}{precio}", alcance(&entradas, completo));
        let titulo = if completo { format!("Comprar {}", m.titulo) } else { format!("Comprar selección de {}", m.titulo) };
        let mut vistos = Vec::new();
        let mut productos = Vec::new();
        for a in &articulos {
            let clave = a.nombre.trim().to_lowercase();
            if clave.is_empty() || vistos.contains(&clave) {
                continue;
            }
            vistos.push(clave);
            let detalle = [a.grupo.trim().to_owned(), if a.centimos > 0 { format!("Precio orientativo: {}", euros(a.centimos)) } else { String::new() }];
            productos.push((a.nombre.trim().to_owned(), detalle.into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ")));
        }
        Ok(self.lista_de_compra(&titulo, &descripcion, &productos))
    }
}

/// «semana completa» o «n comidas · d días».
fn alcance(entradas: &[EntradaMenu], completo: bool) -> String {
    if completo {
        return "semana completa".into();
    }
    let mut dias: Vec<_> = entradas.iter().map(|e| e.dia).collect();
    dias.sort();
    dias.dedup();
    let (n, d) = (entradas.len(), dias.len());
    format!("{n} {} · {d} {}", if n == 1 { "comida" } else { "comidas" }, if d == 1 { "día" } else { "días" })
}

/// `_weeklyMenuSelectionUsesCuratedList`: se eligen justo las recetas para
/// las que se preparó la lista del menú, sin repetir ninguna.
pub fn usa_lista_del_menu(menu: &MenuSemanal, entradas: &[EntradaMenu]) -> bool {
    let lista = sin_repetir(menu.recetas_lista());
    if menu.articulos().is_empty() || lista.is_empty() {
        return false;
    }
    let elegidas = sin_repetir(entradas.iter().map(|e| e.receta.clone()));
    elegidas.len() == entradas.len() && elegidas.len() == lista.len() && lista.iter().all(|r| elegidas.contains(r))
}

fn sin_repetir_sin_mayusculas(nombres: impl Iterator<Item = String>) -> Vec<String> {
    let mut vistos = Vec::new();
    let mut lista = Vec::new();
    for n in nombres {
        let clave = n.trim().to_lowercase();
        if !clave.is_empty() && !vistos.contains(&clave) {
            vistos.push(clave);
            lista.push(n);
        }
    }
    lista
}
