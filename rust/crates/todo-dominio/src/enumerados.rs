//! Enumerados guardados como texto. Un valor desconocido se lee como el valor
//! por defecto, igual que `enumByName` en Dart.

/// Declara un enumerado con su texto en el JSON y su valor por defecto.
#[macro_export]
macro_rules! enumerado_texto {
    ($(#[$m:meta])* $nombre:ident por_defecto $defecto:ident { $($variante:ident = $texto:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $nombre { $($variante),+ }

        impl $nombre {
            pub const TODOS: &'static [$nombre] = &[$($nombre::$variante),+];

            pub fn texto(self) -> &'static str {
                match self { $($nombre::$variante => $texto),+ }
            }

            pub fn desde_texto(texto: &str) -> Self {
                match texto { $($texto => $nombre::$variante,)+ _ => $nombre::$defecto }
            }
        }

        impl Default for $nombre {
            fn default() -> Self { $nombre::$defecto }
        }

        impl serde::Serialize for $nombre {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_str(self.texto())
            }
        }

        impl<'de> serde::Deserialize<'de> for $nombre {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let valor = Option::<String>::deserialize(d)?;
                Ok(valor.map(|t| $nombre::desde_texto(&t)).unwrap_or_default())
            }
        }
    };
}

enumerado_texto!(
    /// Sección de la app (mismo nombre que `AppSection` en Dart).
    Seccion por_defecto Hoy {
        Hoy = "today", Proyectos = "projects", Categorias = "categories",
        Gastos = "expenses", Calendario = "calendar", Biblioteca = "library",
        Miniaturas = "miniatures", Ropa = "wardrobe", Hogar = "household",
        Plantas = "plants", Recetas = "recipes", Diario = "journal",
        Viajes = "trips", Enfoque = "focus", Notas = "inbox",
        Completadas = "completed", Ajustes = "settings",
    }
);

enumerado_texto!(EstadoTarea por_defecto Activa {
    Activa = "active", Completada = "completed", Archivada = "archived",
});

enumerado_texto!(PrioridadTarea por_defecto Media {
    Baja = "low", Media = "medium", Alta = "high", Urgente = "urgent",
});

enumerado_texto!(EstadoProyecto por_defecto Activo {
    Activo = "active", Pausado = "paused", Completado = "completed", Cancelado = "cancelled",
});

enumerado_texto!(EstadoNota por_defecto Bandeja {
    Bandeja = "inbox", Convertida = "converted", Archivada = "archived",
});

enumerado_texto!(OrigenTarea por_defecto Manual {
    Manual = "manual", Recurrente = "recurring", Proyecto = "project",
    Calendario = "calendar", Nota = "note", Planta = "plant", ListaCompra = "shoppingList",
});

enumerado_texto!(
    /// Seguridad de una planta para gatos (`PlantCatSafety`).
    SeguridadGatos por_defecto SinVerificar {
    NoToxica = "nonToxic", Precaucion = "caution", Toxica = "toxic", SinVerificar = "unknown",
});

enumerado_texto!(
    /// Tipo de una rutina de cuidado (`PlantCareType`).
    TipoCuidado por_defecto Personalizada {
    Riego = "watering", Abonado = "fertilizing", Revision = "inspection", Trasplante = "repotting",
    Poda = "pruning", Limpieza = "cleaning", Pulverizacion = "misting", Personalizada = "custom",
});

enumerado_texto!(TipoRecurrencia por_defecto Ninguna {
    Ninguna = "none", Diaria = "daily", CadaXDias = "everyXDays",
    Semanal = "weekly", Mensual = "monthly", Anual = "yearly",
});

enumerado_texto!(OrdenHoy por_defecto Manual {
    Manual = "manual", Categoria = "category", Hora = "time",
    Proyecto = "project", Prioridad = "priority",
});

enumerado_texto!(TipoBiblioteca por_defecto Juego {
    Juego = "game", Libro = "book", PeliSerie = "movieSeries",
});

enumerado_texto!(EstadoBiblioteca por_defecto Completado {
    Pendiente = "pending", EnCurso = "inProgress", Completado = "completed",
});

enumerado_texto!(TipoMedio por_defecto Pelicula {
    Pelicula = "movie", Serie = "series",
});

enumerado_texto!(EstadoPublicacion por_defecto EnEmision {
    EnEmision = "ongoing", Terminada = "finished",
});

enumerado_texto!(EstadoProposito por_defecto Pendiente {
    Pendiente = "pending", Completado = "completed",
});

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn valor_desconocido_es_el_de_por_defecto() {
        assert_eq!(PrioridadTarea::desde_texto("rara"), PrioridadTarea::Media);
        assert_eq!(Seccion::desde_texto("inbox"), Seccion::Notas);
    }

    #[test]
    fn ida_y_vuelta_en_json() {
        let texto = serde_json::to_string(&EstadoTarea::Completada).unwrap_or_default();
        assert_eq!(texto, "\"completed\"");
        let leido: EstadoTarea = serde_json::from_str("null").unwrap_or_default();
        assert_eq!(leido, EstadoTarea::Activa);
    }
}
