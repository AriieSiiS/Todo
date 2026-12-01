//! Comandos de Miniaturas (`todo_workspace_miniaturas.dart`). Las imágenes
//! se copian aparte; aquí solo cambian las rutas. Los comandos que quitan
//! imágenes devuelven las rutas que ya no se usan para borrarlas.

use todo_dominio::fecha::FechaHora;
use todo_dominio::miniaturas::{CajaMiniaturas, EstadoMiniatura, Figura, Foto, PasoPintura, Pintura};

use crate::tareas::nuevo_id;
use crate::Espacio;

/// Datos editables de una caja (`updateMiniatureKitDetails`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DatosCaja {
    pub nombre: String,
    pub juego: String,
    pub faccion: String,
    pub nota: String,
    pub enlace: String,
}

pub fn nuevo_id_foto() -> String {
    nuevo_id("miniature-photo")
}

impl Espacio {
    pub fn caja(&self, id: &str) -> Option<&CajaMiniaturas> {
        self.estado.miniaturas.iter().find(|c| c.id == id)
    }

    /// Crea una caja con `figuras` miniaturas sin montar (de 1 a 200).
    pub fn crear_caja(&mut self, d: &DatosCaja, figuras: usize) -> String {
        let id = nuevo_id("miniature");
        let ahora = FechaHora::local(self.ahora());
        let figuras = (1..=figuras.clamp(1, 200)).map(|n| Figura { id: format!("{id}-{n}"), nombre: format!("Miniatura {n}"), ..Default::default() }).collect();
        self.estado.miniaturas.push(CajaMiniaturas {
            id: id.clone(),
            nombre: d.nombre.trim().into(),
            juego: d.juego.trim().into(),
            faccion: d.faccion.trim().into(),
            nota: d.nota.trim().into(),
            enlace: d.enlace.trim().into(),
            imagen: String::new(),
            miniatura: String::new(),
            portada: String::new(),
            cabecera: String::new(),
            galeria: Vec::new(),
            giros: Vec::new(),
            montaje: Vec::new(),
            figuras,
            pinturas: Vec::new(),
            guia: Vec::new(),
            fotos: Vec::new(),
            creada: ahora.clone(),
            actualizada: ahora,
            extra: Default::default(),
        });
        self.marcar_cambio();
        id
    }

    /// `_replaceMiniatureKit`: aplica el cambio y pone `updatedAt`.
    fn con_caja(&mut self, id: &str, cambio: impl FnOnce(&mut CajaMiniaturas)) {
        let ahora = FechaHora::local(self.ahora());
        let Some(caja) = self.estado.miniaturas.iter_mut().find(|c| c.id == id) else { return };
        cambio(caja);
        caja.actualizada = ahora;
        self.marcar_cambio();
    }

    pub fn editar_caja(&mut self, id: &str, d: &DatosCaja) {
        self.con_caja(id, |c| {
            c.nombre = d.nombre.trim().into();
            c.juego = d.juego.trim().into();
            c.faccion = d.faccion.trim().into();
            c.nota = d.nota.trim().into();
            c.enlace = d.enlace.trim().into();
        });
    }

    pub fn poner_estado_figura(&mut self, caja: &str, figura: &str, estado: EstadoMiniatura) {
        self.con_caja(caja, |c| c.figuras.iter_mut().filter(|f| f.id == figura).for_each(|f| f.estado = estado));
    }

    pub fn poner_estado_todas(&mut self, caja: &str, estado: EstadoMiniatura) {
        self.con_caja(caja, |c| c.figuras.iter_mut().for_each(|f| f.estado = estado));
    }

    pub fn renombrar_figura(&mut self, caja: &str, figura: &str, nombre: &str) {
        let limpio = nombre.trim();
        if limpio.is_empty() {
            return;
        }
        self.con_caja(caja, |c| c.figuras.iter_mut().filter(|f| f.id == figura).for_each(|f| f.nombre = limpio.into()));
    }

    pub fn anadir_figura(&mut self, caja: &str) {
        let micros = chrono::Utc::now().timestamp_micros();
        self.con_caja(caja, |c| {
            let numero = c.figuras.len() + 1;
            c.figuras.push(Figura { id: format!("{}-{micros}", c.id), nombre: format!("Miniatura {numero}"), ..Default::default() });
        });
    }

    pub fn quitar_figura(&mut self, caja: &str, figura: &str) {
        self.con_caja(caja, |c| c.figuras.retain(|f| f.id != figura));
    }

    pub fn alternar_pintura(&mut self, caja: &str, indice: usize) {
        self.con_caja(caja, |c| {
            if let Some(p) = c.pinturas.get_mut(indice) {
                p.tengo = !p.tengo;
            }
        });
    }

    pub fn anadir_pintura(&mut self, caja: &str, nombre: &str, tipo: &str) {
        let limpio = nombre.trim();
        if limpio.is_empty() {
            return;
        }
        self.con_caja(caja, |c| c.pinturas.push(Pintura { nombre: limpio.into(), tipo: tipo.trim().into(), ..Default::default() }));
    }

    pub fn quitar_pintura(&mut self, caja: &str, indice: usize) {
        self.con_caja(caja, |c| {
            if indice < c.pinturas.len() {
                c.pinturas.remove(indice);
            }
        });
    }

    /// Sustituye el paso `indice` o lo añade al final si es `None`.
    pub fn guardar_paso(&mut self, caja: &str, paso: PasoPintura, indice: Option<usize>) {
        self.con_caja(caja, |c| match indice.filter(|i| *i < c.guia.len()) {
            Some(i) => c.guia[i] = paso,
            None => c.guia.push(paso),
        });
    }

    pub fn alternar_paso(&mut self, caja: &str, indice: usize) {
        self.con_caja(caja, |c| {
            if let Some(p) = c.guia.get_mut(indice) {
                p.hecho = !p.hecho;
            }
        });
    }

    pub fn alternar_montaje(&mut self, caja: &str, indice: usize) {
        self.con_caja(caja, |c| {
            if let Some(p) = c.montaje.get_mut(indice) {
                p.hecho = !p.hecho;
            }
        });
    }

    pub fn quitar_paso(&mut self, caja: &str, indice: usize) {
        self.con_caja(caja, |c| {
            if indice < c.guia.len() {
                c.guia.remove(indice);
            }
        });
    }

    pub fn mover_paso(&mut self, caja: &str, indice: usize, desplazamiento: isize) {
        self.con_caja(caja, |c| {
            let destino = indice as isize + desplazamiento;
            if indice >= c.guia.len() || destino < 0 || destino as usize >= c.guia.len() {
                return;
            }
            let paso = c.guia.remove(indice);
            c.guia.insert(destino as usize, paso);
        });
    }

    /// Imagen de la caja ya copiada; devuelve las rutas viejas que sobran.
    pub fn poner_imagen_caja(&mut self, caja: &str, imagen: &str, miniatura: &str) -> Vec<String> {
        let Some(previa) = self.caja(caja).cloned() else { return Vec::new() };
        self.con_caja(caja, |c| {
            c.imagen = imagen.into();
            c.miniatura = miniatura.into();
        });
        sobrantes([previa.imagen, previa.miniatura], &[imagen, miniatura])
    }

    /// Añade una foto sin pie (se escribe después con `cambiar_pie`).
    pub fn anadir_foto(&mut self, caja: &str, id: &str, imagen: &str, miniatura: &str) {
        let creada = FechaHora::local(self.ahora());
        self.con_caja(caja, |c| c.fotos.push(Foto { id: id.into(), imagen: imagen.into(), miniatura: miniatura.into(), pie: String::new(), creada }));
    }

    pub fn cambiar_pie(&mut self, caja: &str, foto: &str, pie: &str) {
        self.con_caja(caja, |c| c.fotos.iter_mut().filter(|f| f.id == foto).for_each(|f| f.pie = pie.trim().into()));
    }

    pub fn quitar_foto(&mut self, caja: &str, foto: &str) -> Vec<String> {
        let Some(quitada) = self.caja(caja).and_then(|c| c.fotos.iter().find(|f| f.id == foto)).cloned() else { return Vec::new() };
        self.con_caja(caja, |c| c.fotos.retain(|f| f.id != foto));
        sobrantes([quitada.imagen, quitada.miniatura], &[])
    }

    /// Borra la caja y devuelve todas sus imágenes.
    pub fn borrar_caja(&mut self, id: &str) -> Vec<String> {
        let Some(caja) = self.caja(id).cloned() else { return Vec::new() };
        self.estado.miniaturas.retain(|c| c.id != id);
        self.marcar_cambio();
        let mut rutas = vec![caja.imagen, caja.miniatura, caja.portada, caja.cabecera];
        rutas.extend(caja.galeria);
        for giro in &caja.giros {
            for fila in 0..giro.filas.max(0) as usize {
                for columna in 0..giro.columnas.max(0) as usize {
                    rutas.push(giro.foto(fila, columna, "jpg"));
                }
            }
        }
        rutas.extend(caja.montaje.into_iter().map(|p| p.imagen));
        rutas.extend(caja.fotos.into_iter().flat_map(|f| [f.imagen, f.miniatura]));
        sobrantes(rutas, &[])
    }
}

/// Rutas no vacías, sin repetir y que no estén en `usadas`.
fn sobrantes(rutas: impl IntoIterator<Item = String>, usadas: &[&str]) -> Vec<String> {
    let mut lista: Vec<String> = Vec::new();
    for r in rutas {
        if !r.is_empty() && !usadas.contains(&r.as_str()) && !lista.contains(&r) {
            lista.push(r);
        }
    }
    lista
}
