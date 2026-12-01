//! Compras como lista de deseos (`todo_workspace_compras.dart` y
//! `shopping_page.dart`): filtros, carpetas por subcategoría y los comandos.
//! El seguimiento de precios y sus avisos no se migran. Las imágenes se
//! copian aparte; aquí solo cambian las rutas.

use todo_dominio::compras::{ArticuloCompra, EstadoCompra, OfertaCompra};
use todo_dominio::fecha::FechaHora;

use crate::busqueda::normalizar;
use crate::tareas::nuevo_id;
use crate::Espacio;

/// Categorías que el editor ofrece siempre (`_shoppingCategories`).
pub const CATEGORIAS_FIJAS: [&str; 5] = ["Electrónica", "Gaming", "Cocina", "Hogar y decoración", "Otros"];
pub const TODAS: &str = "Todas";

/// `_shoppingMoney`: «12,50 €».
pub fn dinero(valor: f64) -> String {
    format!("{valor:.2} €").replace('.', ",")
}

/// Importe para el editor: «12,50», o vacío.
pub fn texto_precio(valor: Option<f64>) -> String {
    valor.map(|v| format!("{v:.2}").replace('.', ",")).unwrap_or_default()
}

/// `_householdWebUri`: solo enlaces http o https.
pub fn enlace_valido(texto: &str) -> bool {
    let Some((esquema, resto)) = texto.trim().split_once(':') else { return false };
    matches!(esquema.to_ascii_lowercase().as_str(), "http" | "https") && !resto.is_empty()
}

/// Píldoras de estado de la página.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Vista {
    #[default]
    Pendientes,
    Todos,
    Comprados,
}

impl Vista {
    pub const TODAS: [Vista; 3] = [Vista::Pendientes, Vista::Todos, Vista::Comprados];

    pub fn texto(self) -> &'static str {
        match self {
            Self::Pendientes => "Pendientes",
            Self::Todos => "Todos",
            Self::Comprados => "Comprados",
        }
    }

    fn deja(self, a: &ArticuloCompra) -> bool {
        match self {
            Self::Pendientes => !a.comprado(),
            Self::Todos => true,
            Self::Comprados => a.comprado(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FiltroCompras {
    pub consulta: String,
    pub categoria: String,
    pub subcategoria: String,
    pub vista: Vista,
    pub prioritarias: bool,
}

/// Una casilla de la rejilla: un artículo suelto o una carpeta.
#[derive(Clone, Debug, PartialEq)]
pub enum Casilla {
    Articulo(String),
    Carpeta { categoria: String, subcategoria: String, ids: Vec<String> },
}

/// Lo que se escribe en el editor.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DatosCompra {
    pub nombre: String,
    pub categoria: String,
    pub subcategoria: String,
    pub enlace: String,
    pub ofertas: Vec<OfertaCompra>,
    pub tienda: String,
    pub notas: String,
    pub investigacion: String,
    pub estado: EstadoCompra,
    pub prioritaria: bool,
    pub precio_referencia: Option<f64>,
    pub precio_objetivo: Option<f64>,
}

fn limpio(texto: &str, si_vacio: &str) -> String {
    let t = texto.trim();
    if t.is_empty() {
        si_vacio.to_owned()
    } else {
        t.to_owned()
    }
}

fn texto_de_busqueda(a: &ArticuloCompra) -> String {
    let mut partes = vec![a.nombre.as_str(), &a.categoria, &a.subcategoria, &a.tienda, &a.notas, &a.enlace];
    partes.extend(a.ofertas.iter().flat_map(|o| [o.nombre.as_str(), &o.enlace]));
    normalizar(&partes.join(" "))
}

impl Espacio {
    pub fn compra(&self, id: &str) -> Option<&ArticuloCompra> {
        self.estado.compras.iter().find(|a| a.id == id)
    }

    pub fn compras_activas(&self) -> impl Iterator<Item = &ArticuloCompra> {
        self.estado.compras.iter().filter(|a| !a.archivado)
    }

    /// Categorías con algo, por orden alfabético.
    pub fn categorias_compras(&self) -> Vec<String> {
        let mut lista: Vec<String> = self.compras_activas().map(|a| a.categoria.clone()).collect();
        lista.sort();
        lista.dedup();
        lista
    }

    /// Subcategorías de la categoría elegida (o de todas).
    pub fn subcategorias_compras(&self, categoria: &str) -> Vec<String> {
        let mut lista: Vec<String> = self
            .compras_activas()
            .filter(|a| categoria == TODAS || a.categoria == categoria)
            .map(|a| a.subcategoria.clone())
            .filter(|s| !s.is_empty())
            .collect();
        lista.sort();
        lista.dedup();
        lista
    }

    pub fn compras_pendientes(&self) -> usize {
        self.compras_activas().filter(|a| !a.comprado()).count()
    }

    /// Los que pasan los filtros: primero las prioritarias y luego las más nuevas.
    pub fn compras_filtradas(&self, f: &FiltroCompras) -> Vec<&ArticuloCompra> {
        let consulta = normalizar(f.consulta.trim());
        let mut lista: Vec<&ArticuloCompra> = self
            .compras_activas()
            .filter(|a| f.vista.deja(a) && (!f.prioritarias || a.prioritaria))
            .filter(|a| f.categoria == TODAS || a.categoria == f.categoria)
            .filter(|a| f.subcategoria == TODAS || a.subcategoria == f.subcategoria)
            .filter(|a| texto_de_busqueda(a).contains(&consulta))
            .collect();
        lista.sort_by(|a, b| b.prioritaria.cmp(&a.prioritaria).then_with(|| b.creado.instante().cmp(&a.creado.instante())));
        lista
    }

    /// Junta en carpetas los agrupados cuya carpeta tiene al menos dos
    /// artículos activos; la carpeta sale donde estaba el primero.
    pub fn casillas_compras(&self, lista: &[&ArticuloCompra]) -> Vec<Casilla> {
        let tamano = |clave: &(String, String)| self.compras_activas().filter(|a| a.agrupado && &a.carpeta() == clave).count();
        let mut casillas = Vec::new();
        let mut vistas: Vec<(String, String)> = Vec::new();
        for a in lista {
            let clave = a.carpeta();
            if !a.agrupado || tamano(&clave) < 2 {
                casillas.push(Casilla::Articulo(a.id.clone()));
            } else if !vistas.contains(&clave) {
                let ids = lista.iter().filter(|b| b.agrupado && b.carpeta() == clave).map(|b| b.id.clone()).collect();
                casillas.push(Casilla::Carpeta { categoria: clave.0.clone(), subcategoria: clave.1.clone(), ids });
                vistas.push(clave);
            }
        }
        casillas
    }

    /// «Agrupar de nuevo» solo si hay dos o más y alguno está suelto.
    pub fn compra_reagrupable(&self, a: &ArticuloCompra) -> bool {
        let iguales: Vec<_> = self.compras_activas().filter(|b| b.carpeta() == a.carpeta()).collect();
        iguales.len() >= 2 && iguales.iter().any(|b| !b.agrupado)
    }

    /// Las fijas y luego las que ya se usan, sin repetir.
    pub fn categorias_sugeridas_compras(&self) -> Vec<String> {
        let mut lista: Vec<String> = CATEGORIAS_FIJAS.iter().map(|c| (*c).to_owned()).collect();
        for a in &self.estado.compras {
            if !lista.contains(&a.categoria) {
                lista.push(a.categoria.clone());
            }
        }
        lista
    }

    /// `createShoppingItem` seguido del `updateShoppingItem` del editor.
    /// Se agrupa si su carpeta está vacía o ya tiene algún agrupado.
    pub fn crear_compra(&mut self, d: &DatosCompra) -> String {
        let id = nuevo_id("shopping-item");
        let ahora = FechaHora::local(self.ahora());
        let (categoria, subcategoria) = (limpio(&d.categoria, "Sin categoría"), d.subcategoria.trim().to_owned());
        let iguales: Vec<bool> =
            self.estado.compras.iter().filter(|a| a.categoria == categoria && a.subcategoria == subcategoria).map(|a| a.agrupado).collect();
        self.estado.compras.push(ArticuloCompra {
            id: id.clone(),
            nombre: limpio(&d.nombre, "Compra sin nombre"),
            categoria,
            subcategoria: String::new(),
            enlace: String::new(),
            tienda: String::new(),
            notas: String::new(),
            investigacion: String::new(),
            imagen: String::new(),
            miniatura: String::new(),
            sha_imagen: String::new(),
            precio_referencia: None,
            precio_objetivo: None,
            prioritaria: false,
            estado: EstadoCompra::Guardado,
            archivado: false,
            agrupado: iguales.is_empty() || iguales.contains(&true),
            ofertas: Vec::new(),
            creado: ahora.clone(),
            actualizado: ahora,
            extra: Default::default(),
        });
        self.editar_compra(&id, d);
        id
    }

    fn con_compra(&mut self, id: &str, cambio: impl FnOnce(&mut ArticuloCompra)) {
        let ahora = FechaHora::local(self.ahora());
        let Some(a) = self.estado.compras.iter_mut().find(|a| a.id == id) else { return };
        cambio(a);
        a.actualizado = ahora;
        self.marcar_cambio();
    }

    /// `updateShoppingItem` con todo lo del editor. Con opciones, el enlace
    /// de origen es el de la primera.
    pub fn editar_compra(&mut self, id: &str, d: &DatosCompra) {
        self.con_compra(id, |a| {
            a.nombre = d.nombre.trim().into();
            a.categoria = d.categoria.trim().into();
            a.subcategoria = d.subcategoria.trim().into();
            a.enlace = d.ofertas.first().map_or(d.enlace.trim(), |o| o.enlace.trim()).into();
            a.ofertas = d.ofertas.iter().map(|o| OfertaCompra { nombre: o.nombre.trim().into(), enlace: o.enlace.trim().into() }).collect();
            a.tienda = d.tienda.trim().into();
            a.notas = d.notas.trim().into();
            a.investigacion = d.investigacion.trim().into();
            a.estado = d.estado;
            a.prioritaria = d.prioritaria;
            a.precio_referencia = d.precio_referencia;
            a.precio_objetivo = d.precio_objetivo;
        });
    }

    pub fn alternar_prioridad_compra(&mut self, id: &str) {
        self.con_compra(id, |a| a.prioritaria = !a.prioritaria);
    }

    /// «Comprado» o «Volver a pendientes» (vuelve a «Guardado»).
    pub fn alternar_comprado(&mut self, id: &str) {
        self.con_compra(id, |a| a.estado = if a.comprado() { EstadoCompra::Guardado } else { EstadoCompra::Comprado });
    }

    /// `setShoppingGroupGrouped`: agrupa o desagrupa una carpeta entera.
    pub fn agrupar_compras(&mut self, categoria: &str, subcategoria: &str, agrupar: bool) {
        let ahora = FechaHora::local(self.ahora());
        let mut cambiado = false;
        for a in self.estado.compras.iter_mut().filter(|a| a.categoria == categoria && a.subcategoria.trim() == subcategoria.trim() && a.agrupado != agrupar) {
            a.agrupado = agrupar;
            a.actualizado = ahora.clone();
            cambiado = true;
        }
        if cambiado {
            self.marcar_cambio();
        }
    }

    /// Pone la imagen nueva y devuelve las rutas que ya no se usan.
    pub fn poner_imagen_compra(&mut self, id: &str, (imagen, miniatura, sha): (&str, &str, &str)) -> Vec<String> {
        let mut viejas = Vec::new();
        self.con_compra(id, |a| {
            viejas = [std::mem::take(&mut a.imagen), std::mem::take(&mut a.miniatura)]
                .into_iter()
                .filter(|r| !r.is_empty() && r != imagen && r != miniatura)
                .collect();
            a.imagen = imagen.into();
            a.miniatura = miniatura.into();
            a.sha_imagen = sha.into();
        });
        viejas.dedup();
        viejas
    }

    /// `deleteShoppingItem`: devuelve sus imágenes para borrarlas.
    pub fn borrar_compra(&mut self, id: &str) -> Vec<String> {
        let Some(n) = self.estado.compras.iter().position(|a| a.id == id) else { return Vec::new() };
        let a = self.estado.compras.remove(n);
        self.marcar_cambio();
        let mut rutas: Vec<String> = [a.imagen, a.miniatura].into_iter().filter(|r| !r.is_empty()).collect();
        rutas.dedup();
        rutas
    }
}
