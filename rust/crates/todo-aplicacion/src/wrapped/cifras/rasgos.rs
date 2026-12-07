//! Momento del día preferido, perfil del año y rótulos.

use super::*;

/// Momento del día preferido según un reparto por horas.
pub fn momento(horas: &[i64; 24]) -> (&'static str, &'static str, Icono) {
    let suma = |h: &[usize]| h.iter().map(|&i| horas[i]).sum::<i64>();
    let mut tramos = [
        (suma(&[5, 6, 7, 8, 9, 10, 11]), "Alondra madrugadora", "Lo tuyo son las mañanas", Icono::Amanecer),
        (suma(&[12, 13, 14, 15, 16, 17]), "Tarde de sobremesa", "Te rinden las tardes", Icono::Sol),
        (suma(&[18, 19, 20, 21, 22]), "Hora dorada", "Te pones cuando cae el sol", Icono::Atardecer),
        (suma(&[23, 0, 1, 2, 3, 4]), "Búho nocturno", "La noche es tuya", Icono::Luna),
    ];
    tramos.sort_by_key(|t| std::cmp::Reverse(t.0));
    (tramos[0].1, tramos[0].2, tramos[0].3)
}

/// Lo mismo con cuentas en `usize` (logros por hora).
pub fn momento_de(horas: &[usize; 24]) -> (&'static str, &'static str, Icono) {
    momento(&horas.map(|h| h as i64))
}

pub(super) fn perfil_nombre(r: &Resumen<'_>, genero: &str) -> &'static str {
    let hay = |patrones: &[&str]| patrones.iter().any(|p| genero.contains(p));
    let reglas: &[(&[&str], &str)] = match r {
        Resumen::Pantalla(_) => &[
            (&["terror", "suspense", "thriller"], "Butaca del miedo"),
            (&["anim", "anime"], "Alma de anime"),
            (&["acci", "aventur"], "Adrenalina en vena"),
            (&["drama"], "Corazón de drama"),
            (&["comedia", "humor"], "Risa fácil"),
            (&[""], "Mirada de cine"),
        ],
        Resumen::Juegos(_) => &[
            (&["rogue"], "Una partida más"),
            (&["terror"], "Nervios de acero"),
            (&["rpg", "rol"], "Alma de aventura"),
            (&["estrateg", "defensa", "tactic"], "Mente estratega"),
            (&["idle", "incremental", "casual"], "Paciencia infinita"),
            (&[""], "Mando en mano"),
        ],
        Resumen::General(_) => &[(&[""], "Devorar historias")],
        Resumen::Libros(_) => &[
            (&["misterio", "polic", "detect", "negra", "crimen"], "Detective de sillón"),
            (&["litrpg", "fantas", "epica", "épica", "aventur"], "Alma aventurera"),
            (&["ciencia", "sci", "espacial"], "Mente galáctica"),
            (&["terror", "gótic", "gotic", "oscur"], "Amante del escalofrío"),
            (&["romance", "romántic", "romantic"], "Corazón romántico"),
            (&["clásic", "clasic", "ruso"], "Alma clásica"),
            (&["ensayo", "autoayuda", "divulg"], "Mente curiosa"),
            (&[""], "Lectura sin fondo"),
        ],
    };
    reglas.iter().find(|(p, _)| hay(p)).map_or("Lectura sin fondo", |(_, n)| n)
}

pub(super) fn rasgos_propios(r: &Resumen<'_>) -> Vec<String> {
    let mut lista = Vec::new();
    match r {
        Resumen::Libros(l) => {
            if l.hay_kindle() {
                let (nombre, detalle, _) = momento(&l.segundos_por_hora);
                lista.push(format!("{nombre}: {}", detalle.to_lowercase()));
            }
            if l.racha.dias >= 5 {
                lista.push(format!("Constancia de hierro: {} días seguidos", l.racha.dias));
            }
        }
        Resumen::Pantalla(p) => {
            if p.paises.len() >= 3 {
                lista.push(format!("Vuelta al mundo: {} países", p.paises.len()));
            }
            if !p.series.is_empty() && !p.peliculas.is_empty() {
                lista.push(format!("{} películas y {} temporadas", p.peliculas.len(), p.series.len()));
            }
        }
        Resumen::Juegos(j) => {
            if j.hay_logros() {
                let (nombre, detalle, _) = momento_de(&j.logros_por_hora);
                lista.push(format!("{nombre}: {}", detalle.to_lowercase()));
            }
            if let Some(raro) = j.logro_mas_raro.as_ref().and_then(|l| l.porcentaje_global).filter(|p| *p < 10.0) {
                lista.push(format!("Cazador de rarezas: un logro del {} %", decimal(raro, 1)));
            }
        }
        Resumen::General(g) => {
            let n = |t| g.cuantos(t);
            lista.push(format!("Libros, pantalla y mando: {} · {} · {}", n(TipoBiblioteca::Libro), n(TipoBiblioteca::PeliSerie), n(TipoBiblioteca::Juego)));
            if let Some(u) = g.universos.first() {
                lista.push(format!("{} en todos los formatos", u.nombre));
            }
        }
    }
    lista
}

/// Perfil del año: un nombre con gancho y hasta cuatro rasgos.
pub fn perfil(r: &Resumen<'_>) -> (&'static str, Vec<String>) {
    let c: &Comun<'_> = r.comun();
    let genero = c.generos.first().map(|g| g.0.to_lowercase()).unwrap_or_default();
    let mut rasgos = Vec::new();
    if let Some(s) = c.sagas.first().filter(|s| s.leidos.len() >= 2) {
        rasgos.push(format!("Te enganchan las sagas: {} de {}", s.leidos.len(), s.nombre));
    }
    if let Some(cr) = c.creadores.first().filter(|cr| cr.obras.len() >= 3) {
        rasgos.push(format!("Fidelidad absoluta a {}", cr.nombre));
    }
    rasgos.extend(rasgos_propios(r));
    if c.anio_mas_reciente.unwrap_or(0) - c.anio_mas_antiguo.unwrap_or(0) >= 60 {
        rasgos.push(format!("Sin miedo a lo clásico: de {} a {}", c.anio_mas_antiguo.unwrap_or(0), c.anio_mas_reciente.unwrap_or(0)));
    }
    if c.generos.len() >= 6 {
        rasgos.push(format!("Todoterreno: {} géneros distintos", c.generos.len()));
    }
    rasgos.truncate(4);
    (perfil_nombre(r, &genero), rasgos)
}

/// Rótulos del tipo (atajo para las diapositivas).
pub fn rotulos(r: &Resumen<'_>) -> &'static Rotulos {
    r.rotulos()
}
