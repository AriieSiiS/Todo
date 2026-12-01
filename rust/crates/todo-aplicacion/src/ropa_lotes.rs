//! Lotes de ropa por importar (`stageWardrobeImportDirectory`,
//! `updateWardrobeImportItem`, `approveWardrobeImport` y
//! `discardWardrobeImport`). Los archivos los mueve `todo_almacen::ropa_lotes`.

use todo_dominio::fecha::FechaHora;
use todo_dominio::ropa::{EstadoImportacion, LoteImportacion, Prenda, PrendaImportada};

use crate::ropa_cambios::nuevo_id_prenda;
use crate::Espacio;

impl Espacio {
    pub fn lotes_pendientes(&self) -> impl Iterator<Item = &LoteImportacion> {
        self.estado.importaciones.iter().filter(|l| l.estado == EstadoImportacion::Pendiente)
    }

    pub fn lote(&self, id: &str) -> Option<&LoteImportacion> {
        self.estado.importaciones.iter().find(|l| l.id == id)
    }

    pub fn anadir_lote(&mut self, mut lote: LoteImportacion) {
        lote.extra.insert("createdAt".into(), FechaHora::local(self.ahora()).texto().into());
        self.estado.importaciones.push(lote);
        self.marcar_cambio();
    }

    /// «Revisar metadatos»: nombre, categoría y etiquetas.
    pub fn revisar_prenda_importada(&mut self, (lote, prenda): (&str, &str), nombre: &str, categoria: &str, etiquetas: Vec<String>) {
        let Some(l) = self.estado.importaciones.iter_mut().find(|l| l.id == lote) else { return };
        let Some(p) = l.prendas.iter_mut().find(|p| p.id == prenda) else { return };
        p.nombre = nombre.to_owned();
        p.categoria = categoria.to_owned();
        p.etiquetas = etiquetas;
        self.marcar_cambio();
    }

    /// Crea las prendas ya guardadas en disco (imagen, miniatura y huella)
    /// y marca el lote como aprobado.
    pub fn incorporar_lote(&mut self, lote: &str, hechas: &[(PrendaImportada, (String, String, String))]) -> usize {
        let ahora = FechaHora::local(self.ahora()).texto().to_owned();
        for (p, (imagen, miniatura, sha)) in hechas {
            let mut extra = todo_dominio::Extra::new();
            extra.insert("imageSha256".into(), sha.clone().into());
            extra.insert("createdAt".into(), ahora.clone().into());
            extra.insert("updatedAt".into(), ahora.clone().into());
            self.estado.prendas.push(Prenda {
                id: nuevo_id_prenda(),
                nombre: p.nombre.clone(),
                categoria: p.categoria.clone(),
                imagen: imagen.clone(),
                miniatura: miniatura.clone(),
                colores: p.colores.clone(),
                material: p.material.clone(),
                temporadas: p.temporadas.clone(),
                ocasiones: p.ocasiones.clone(),
                etiquetas: p.etiquetas.clone(),
                extra,
                ..Default::default()
            });
        }
        self.poner_estado_lote(lote, EstadoImportacion::Aprobada);
        hechas.len()
    }

    pub fn descartar_lote(&mut self, lote: &str) {
        self.poner_estado_lote(lote, EstadoImportacion::Descartada);
    }

    fn poner_estado_lote(&mut self, lote: &str, estado: EstadoImportacion) {
        if let Some(l) = self.estado.importaciones.iter_mut().find(|l| l.id == lote) {
            l.estado = estado;
            self.marcar_cambio();
        }
    }
}
