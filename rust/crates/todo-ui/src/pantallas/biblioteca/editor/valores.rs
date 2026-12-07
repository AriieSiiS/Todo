//! Lectura y escritura de cada campo en los datos de la obra.

use super::*;

/// Estilo de los campos: 14, peso 600; la pista, 400 y algo transparente.
pub(super) fn estilo(modo: &Modo, tema: &Tema) -> Estilo {
    let base = Estilo::campo(tema);
    match modo {
        Modo::Proposito => Estilo { color: tema.texto_fuerte, pista: con_alfa(tema.texto_suave, 0.72), ..base },
        Modo::Obra(_) | Modo::Catalogo { .. } => {
            Estilo { tam: 14.0, peso: 600, peso_pista: Some(400), color: tema.texto_fuerte, pista: con_alfa(tema.texto_suave, 0.72), ..base }
        }
    }
}

pub(super) fn valor(d: &DatosObra, clave: Clave) -> &str {
    match clave {
        Clave::Titulo => &d.titulo,
        Clave::Plataforma => &d.plataforma,
        Clave::Desarrollador => &d.desarrollador,
        Clave::Autor => &d.autor,
        Clave::AnioSalida => &d.anio_salida,
        Clave::Creador => &d.creador,
        Clave::Formato => &d.formato,
        Clave::Genero => &d.genero,
        Clave::Duracion => &d.duracion,
        Clave::Pais => &d.pais,
        Clave::Paginas => &d.paginas,
        Clave::Pagina => &d.pagina,
        Clave::Nota => &d.nota,
        Clave::Valoracion => &d.valoracion,
        Clave::Enlace => &d.enlace,
        Clave::Universo => &d.universo,
        Clave::Saga => &d.saga,
        Clave::NumeroSaga => &d.numero_saga,
        Clave::Temporadas => &d.temporadas,
        Clave::ProgresoActual => &d.progreso_actual,
        Clave::ProgresoTotal => &d.progreso_total,
        Clave::ProgresoTemporada => &d.progreso_temporada,
    }
}

pub(super) fn valor_mut(d: &mut DatosObra, clave: Clave) -> &mut String {
    match clave {
        Clave::Titulo => &mut d.titulo,
        Clave::Plataforma => &mut d.plataforma,
        Clave::Desarrollador => &mut d.desarrollador,
        Clave::Autor => &mut d.autor,
        Clave::AnioSalida => &mut d.anio_salida,
        Clave::Creador => &mut d.creador,
        Clave::Formato => &mut d.formato,
        Clave::Genero => &mut d.genero,
        Clave::Duracion => &mut d.duracion,
        Clave::Pais => &mut d.pais,
        Clave::Paginas => &mut d.paginas,
        Clave::Pagina => &mut d.pagina,
        Clave::Nota => &mut d.nota,
        Clave::Valoracion => &mut d.valoracion,
        Clave::Enlace => &mut d.enlace,
        Clave::Universo => &mut d.universo,
        Clave::Saga => &mut d.saga,
        Clave::NumeroSaga => &mut d.numero_saga,
        Clave::Temporadas => &mut d.temporadas,
        Clave::ProgresoActual => &mut d.progreso_actual,
        Clave::ProgresoTotal => &mut d.progreso_total,
        Clave::ProgresoTemporada => &mut d.progreso_temporada,
    }
}
