//! Cifras y frases de cada tipo (`_chipsDestacado`, `_datosResumen`,
//! `_curiosidades`, `_perfil` y `_momento`).

use todo_dominio::enumerados::TipoBiblioteca;

use super::general::ResumenGeneral;
use super::juegos::ResumenJuegos;
use super::libros::ResumenLibros;
use super::obras::{Comun, Obra};
use super::pantalla::ResumenPantalla;
use super::textos::{comunes, decimal, duracion_larga, es_serie, fecha_larga, miles, Icono, Rotulos};
use super::Resumen;

/// Una curiosidad: valor grande, explicación e icono.
pub type Curiosidad = (String, String, Icono);

fn plural<'t>(n: usize, uno: &'t str, varios: &'t str) -> &'t str {
    if n == 1 {
        uno
    } else {
        varios
    }
}

fn titulos(obras: &[Obra<'_>], cuantos: usize) -> String {
    obras.iter().take(cuantos).map(|o| format!("«{}»", o.titulo)).collect::<Vec<_>>().join(", ")
}

impl Resumen<'_> {
    /// Etiquetas de la obra destacada.
    pub fn chips(&self, o: Obra<'_>) -> Vec<String> {
        match self {
            Resumen::Libros(l) => chips_libro(l, o),
            Resumen::Pantalla(p) => chips_pantalla(p, o),
            Resumen::Juegos(j) => chips_juego(j, o),
            Resumen::General(g) => {
                let (tipo, propios) = match o.tipo {
                    TipoBiblioteca::Libro => ("Libro", chips_libro(&g.libros, o)),
                    TipoBiblioteca::PeliSerie => (if es_serie(o) { "Serie" } else { "Película" }, chips_pantalla(&g.pantalla, o)),
                    TipoBiblioteca::Juego => ("Videojuego", chips_juego(&g.juegos, o)),
                };
                std::iter::once(tipo.to_owned()).chain(propios.into_iter().filter(|c| c != "Serie" && c != "Película").take(2)).collect()
            }
        }
    }

    /// Cifras de la última diapositiva.
    pub fn datos_resumen(&self) -> Vec<(String, String)> {
        let c = self.comun();
        let comunes = comunes(c, self.rotulos());
        match self {
            Resumen::Libros(l) => datos_libros(l, comunes),
            Resumen::Pantalla(p) => datos_pantalla(p, comunes),
            Resumen::Juegos(j) => datos_juegos(j, comunes),
            Resumen::General(g) => datos_general(g, comunes),
        }
    }

    pub fn curiosidades(&self) -> Vec<Curiosidad> {
        let c = self.comun();
        let r = self.rotulos();
        let anadidos = c
            .dia_mas_anadidos
            .filter(|_| c.anadidos_dia_record >= 3)
            .map(|d| (format!("{} {}", c.anadidos_dia_record, r.varios), format!("añadiste de golpe el {}.", fecha_larga(d, false)), Icono::Anadir));
        let maraton = c.dia_mas_terminados.filter(|_| c.terminados_dia_record.len() >= 2).map(|d| {
            (
                format!("{} en un día", c.terminados_dia_record.len()),
                format!("el {} terminaste {}.", fecha_larga(d, false), titulos(&c.terminados_dia_record, 3)),
                Icono::Fuego,
            )
        });
        let mut lista = match self {
            Resumen::Libros(l) => curiosidades_libros(l),
            Resumen::Pantalla(p) => maraton.into_iter().chain(curiosidades_pantalla(p)).collect(),
            Resumen::Juegos(j) => curiosidades_juegos(j, maraton),
            Resumen::General(g) => maraton.into_iter().chain(anadidos.clone()).chain(curiosidades_general(g)).collect(),
        };
        if !matches!(self, Resumen::General(_)) {
            lista.extend(anadidos);
        }
        if let Resumen::Libros(l) = self {
            lista.extend(curiosidades_libros_final(l));
        }
        lista
    }
}

fn chips_libro(l: &ResumenLibros<'_>, o: Obra<'_>) -> Vec<String> {
    let segundos = l.segundos_de(o);
    let citas = l.citas.iter().filter(|c| c.libro.id == o.id).count();
    let paginas = l.paginas_por_libro.iter().find(|(e, _)| e.id == o.id).map(|(_, n)| *n);
    let mut lista = Vec::new();
    if segundos > 0 {
        lista.push(duracion_larga(segundos));
    }
    if let Some(n) = paginas {
        lista.push(format!("{} págs.", miles(n)));
    }
    if citas > 0 {
        lista.push(format!("{citas} {}", plural(citas, "cita", "citas")));
    }
    lista
}

fn chips_pantalla(p: &ResumenPantalla<'_>, o: Obra<'_>) -> Vec<String> {
    let mut lista = vec![if es_serie(o) { "Serie" } else { "Película" }.to_owned()];
    if let Some(m) = p.minutos.get(o.id.as_str()) {
        lista.push(format!("{}{}", if m.estimado { "≈ " } else { "" }, duracion_larga(m.minutos * 60)));
    }
    if let Some(c) = o.ficha.creador.as_deref().filter(|c| !c.is_empty()) {
        lista.push(c.to_owned());
    }
    lista
}

fn chips_juego(j: &ResumenJuegos<'_>, o: Obra<'_>) -> Vec<String> {
    let logros = j.logros_de(o);
    let mut lista = Vec::new();
    if logros > 0 {
        lista.push(format!("{logros} logros este año"));
    }
    if let Some(m) = j.minutos_de(o).filter(|m| *m > 0.0) {
        lista.push(format!("{} h en Steam", (m / 60.0).round() as i64));
    }
    if let Some(d) = o.ficha.developer.as_deref().filter(|d| !d.is_empty()) {
        lista.push(d.split(',').next().unwrap_or(d).to_owned());
    }
    lista
}

fn par(valor: impl ToString, texto: &str) -> (String, String) {
    (valor.to_string(), texto.to_owned())
}

fn datos_libros(l: &ResumenLibros<'_>, comunes: Vec<(String, String)>) -> Vec<(String, String)> {
    let c = &l.comun;
    let mut d = Vec::new();
    lecturas(&mut d, l);
    if l.capitulos > 0 {
        d.push(par(l.capitulos, "capítulos registrados"));
    }
    if l.paginas > 0 {
        d.push(par(miles(l.paginas), "páginas"));
    }
    if l.hay_kindle() {
        d.push(par(format!("{} h", (l.segundos as f64 / 3600.0).round() as i64), "en el Kindle"));
    }
    if l.racha.dias > 1 {
        d.push(par(l.racha.dias, "días de racha"));
    }
    if let Some(nota) = c.nota_media {
        d.push(par(format!("{} ★", decimal(nota, 1)), "nota media"));
    }
    if !l.citas.is_empty() {
        d.push(par(l.citas.len(), plural(l.citas.len(), "cita", "citas")));
    }
    let saltar = usize::from(c.nota_media.is_some());
    d.extend(comunes.into_iter().skip(saltar));
    d
}

fn datos_pantalla(p: &ResumenPantalla<'_>, comunes: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut d = Vec::new();
    if !p.peliculas.is_empty() {
        d.push(par(p.peliculas.len(), "películas"));
    }
    if !p.series.is_empty() {
        d.push(par(p.series.len(), plural(p.series.len(), "temporada", "temporadas")));
    }
    if p.minutos_totales() > 0 {
        let horas = (p.minutos_totales() as f64 / 60.0).round() as i64;
        d.push(par(format!("{}{horas} h", if p.hay_estimaciones { "≈" } else { "" }), "frente a la pantalla"));
    }
    if p.episodios > 0 {
        d.push(par(p.episodios, "episodios registrados"));
    }
    if !p.paises.is_empty() {
        d.push(par(p.paises.len(), plural(p.paises.len(), "país", "países")));
    }
    d.extend(comunes);
    d
}

fn datos_juegos(j: &ResumenJuegos<'_>, comunes: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut d = Vec::new();
    if !j.comun.terminados.is_empty() {
        d.push(par(j.comun.terminados.len(), "completados"));
    }
    if j.hay_logros() {
        d.push(par(miles(j.logros.len() as i64), "logros"));
    }
    if !j.completados.is_empty() {
        d.push(par(j.completados.len(), "al 100 %"));
    }
    if j.racha.dias > 1 {
        d.push(par(j.racha.dias, "días de racha"));
    }
    if !j.por_horas.is_empty() {
        d.push(par(format!("{} h", (j.minutos_jugados() / 60.0).round() as i64), "en Steam"));
    }
    d.extend(comunes);
    d
}

fn datos_general(g: &ResumenGeneral<'_>, comunes: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut d = vec![par(g.comun.terminados.len(), "obras")];
    lecturas(&mut d, &g.libros);
    for (tipo, texto) in [(TipoBiblioteca::PeliSerie, "series y pelis"), (TipoBiblioteca::Juego, "juegos")] {
        if g.cuantos(tipo) > 0 {
            d.push(par(g.cuantos(tipo), texto));
        }
    }
    if g.minutos_historias() > 0 {
        d.push(par(format!("{} h", (g.minutos_historias() as f64 / 60.0).round() as i64), "de historias"));
    }
    if g.juegos.hay_logros() {
        d.push(par(miles(g.juegos.logros.len() as i64), "logros"));
    }
    d.extend(comunes);
    d
}

fn lecturas(datos: &mut Vec<(String, String)>, l: &ResumenLibros<'_>) {
    for (n, singular, plural_) in [(l.libros_terminados(), "libro", "libros"), (l.tomos, "tomo de manga", "tomos de manga"), (l.mangas, "manga", "mangas")] {
        if n > 0 {
            datos.push(par(n, plural(n, singular, plural_)));
        }
    }
}

fn curiosidades_libros(l: &ResumenLibros<'_>) -> Vec<Curiosidad> {
    let mut lista = Vec::new();
    for manga in &l.mangas_al_dia {
        let detalle = if manga.terminado { "Terminaste el manga" } else { "Leíste todos los tomos registrados" };
        let capitulos = manga.capitulos.map_or_else(String::new, |n| format!(" · {n} capítulos"));
        lista.push((format!("«{}» al día", manga.titulo), format!("{detalle}. {} tomos{capitulos}.", manga.tomos), Icono::Libros));
    }
    if l.fisicos > 0 && l.digitales > 0 {
        let gana = if l.fisicos >= l.digitales { "El papel sigue ganando" } else { "La pantalla se impone" };
        lista.push((format!("{} · {}", l.fisicos, l.digitales), format!("en papel y en pantalla. {gana}."), Icono::Capas));
    }
    if let Some(libro) = l.libro_mas_rapido.filter(|_| l.dias_libro_mas_rapido <= 21) {
        let n = l.dias_libro_mas_rapido;
        lista.push((format!("{n} {}", if n == 1 { "día" } else { "días" }), format!("tardaste en devorar «{}».", libro.titulo), Icono::Rayo));
    }
    lista
}

/// Las de libros que van detrás de «añadidos».
fn curiosidades_libros_final(l: &ResumenLibros<'_>) -> Vec<Curiosidad> {
    let mut lista = Vec::new();
    let n = l.citas.len();
    if n > 0 {
        lista.push((n.to_string(), plural(n, "cita subrayada en el Kindle.", "citas subrayadas en el Kindle.").to_owned(), Icono::Cita));
    }
    let n = l.comun.en_curso.len();
    if n > 0 && l.comun.terminados.len() < 3 {
        lista.push((n.to_string(), plural(n, "lectura a medias ahora mismo.", "lecturas a medias ahora mismo.").to_owned(), Icono::Marcador));
    }
    lista
}

fn curiosidades_pantalla(p: &ResumenPantalla<'_>) -> Vec<Curiosidad> {
    let mut lista = Vec::new();
    for serie in &p.series_vistas {
        let episodios = serie.episodios.map_or_else(String::new, |n| format!(" · {n} {}", if n == 1 { "episodio" } else { "episodios" }));
        let temporadas = if serie.temporadas == 1 { "temporada" } else { "temporadas" };
        lista.push((
            format!("«{}» al día", serie.titulo),
            format!("Viste todas las temporadas disponibles. {} {temporadas}{episodios}.", serie.temporadas),
            Icono::Cine,
        ));
    }
    let n = p.estrenos.len();
    if n > 0 {
        lista.push((
            format!("{n} {}", plural(n, "estreno", "estrenos")),
            format!("de {}: viste lo más nuevo casi recién salido.", p.comun.anio),
            Icono::Estreno,
        ));
    }
    if let Some(primera) = p.en_cine.first() {
        let texto = if p.en_cine.len() == 1 { format!("«{}», en pantalla grande.", primera.titulo) } else { "con butaca y palomitas.".to_owned() };
        lista.push((format!("{} en el cine", p.en_cine.len()), texto, Icono::Cine));
    }
    if let Some(primera) = p.repetidas.first() {
        let n = p.repetidas.len();
        lista.push((format!("{n} {}", plural(n, "repetida", "repetidas")), format!("porque «{}» merecía otra vuelta.", primera.titulo), Icono::Repetir));
    }
    lista
}

fn curiosidades_juegos(j: &ResumenJuegos<'_>, maraton: Option<Curiosidad>) -> Vec<Curiosidad> {
    let mut lista = Vec::new();
    if let (Some(dia), Some(juego)) = (j.dia_record.filter(|_| j.logros_dia_record >= 3), j.juego_dia_record) {
        lista.push((
            format!("{} logros", j.logros_dia_record),
            format!("en un solo día, el {}, con «{}».", fecha_larga(dia, false), juego.titulo),
            Icono::Trofeo,
        ));
    }
    lista.extend(maraton);
    if let Some(primero) = j.completados.first() {
        let texto =
            if j.completados.len() == 1 { format!("«{}», con todos sus logros.", primero.juego.titulo) } else { "juegos con todos sus logros.".to_owned() };
        lista.push((format!("{} al 100 %", j.completados.len()), texto, Icono::Medalla));
    }
    lista
}

fn curiosidades_general(g: &ResumenGeneral<'_>) -> Vec<Curiosidad> {
    let mut lista = vec![(format!("{} días", g.dias_con_final), "del año en los que terminaste algo.".to_owned(), Icono::Calendario)];
    if let Some(u) = g.universos.first() {
        lista.push((u.nombre.clone(), format!("te acompañó en {} formatos distintos.", u.tipos().len()), Icono::Mundo));
    }
    lista
}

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

fn perfil_nombre(r: &Resumen<'_>, genero: &str) -> &'static str {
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

fn rasgos_propios(r: &Resumen<'_>) -> Vec<String> {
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
