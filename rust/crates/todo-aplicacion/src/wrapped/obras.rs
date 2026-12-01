//! Lo que comparten los Wrapped de Biblioteca (`ResumenObras`): obras
//! terminadas, notas, creadores, géneros, sagas, épocas, propósitos y lo
//! que queda pendiente.

use std::collections::HashSet;

use chrono::{Datelike, NaiveDate};
use todo_dominio::biblioteca::{ElementoBiblioteca, PropositoBiblioteca};
use todo_dominio::enumerados::{EstadoBiblioteca, EstadoProposito};

use super::modelo::{normalizar, AjustesTipo};
use crate::biblioteca::colecciones::Catalogo;

pub type Obra<'a> = &'a ElementoBiblioteca;

/// Lo que necesita cualquier resumen.
#[derive(Clone, Copy)]
pub struct Entrada<'a> {
    pub biblioteca: &'a [ElementoBiblioteca],
    pub propositos: &'a [PropositoBiblioteca],
    pub catalogo: &'a Catalogo,
    pub anio: i32,
}

/// Lo propio de cada tipo: cómo pesa una obra y quién la hizo.
pub trait Criterio<'a> {
    /// Peso extra para desempatar (horas, logros…).
    fn peso(&self, _obra: Obra<'a>) -> i64 {
        0
    }

    fn creador(&self, obra: Obra<'a>) -> Option<&'a str>;

    /// Obra destacada si ninguna tiene nota.
    fn destacado_sin_nota(&self, terminados: &[Obra<'a>]) -> Option<Obra<'a>> {
        terminados.last().copied()
    }
}

/// Autor, cineasta o estudio con sus obras terminadas en el año.
#[derive(Clone, Debug)]
pub struct Creador<'a> {
    pub nombre: String,
    pub obras: Vec<Obra<'a>>,
    /// No se había terminado nada suyo antes.
    pub nuevo: bool,
}

/// Siguiente entrega de una saga, de la Biblioteca o del catálogo.
#[derive(Clone, Debug)]
pub struct Siguiente<'a> {
    pub titulo: String,
    pub numero: i64,
    pub portada: Option<String>,
    pub libro: Option<Obra<'a>>,
    /// Como «28 de enero de 2027».
    pub fecha_prevista: Option<String>,
    pub anio_salida: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct Saga<'a> {
    pub nombre: String,
    /// Entregas terminadas en el año, en orden de saga.
    pub leidos: Vec<Obra<'a>>,
    pub en_curso: Option<Obra<'a>>,
    pub siguiente: Option<Siguiente<'a>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Proposito {
    pub titulo: String,
    pub portada: Option<String>,
    pub cumplido: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Comun<'a> {
    pub anio: i32,
    pub ajustes: AjustesTipo,
    /// Terminadas en el año, de la primera a la última.
    pub terminados: Vec<Obra<'a>>,
    pub terminados_anterior: usize,
    pub nota_media: Option<f64>,
    pub destacado: Option<Obra<'a>>,
    pub portada: Option<Obra<'a>>,
    pub peor_valorado: Option<Obra<'a>>,
    pub notas_por_estrella: [usize; 5],
    pub creadores: Vec<Creador<'a>>,
    pub generos: Vec<(String, usize)>,
    pub sagas: Vec<Saga<'a>>,
    pub anio_mas_antiguo: Option<i64>,
    pub anio_mas_reciente: Option<i64>,
    pub obra_mas_antigua: Option<Obra<'a>>,
    pub obra_mas_reciente: Option<Obra<'a>>,
    pub terminados_por_mes: [usize; 12],
    pub dia_mas_anadidos: Option<NaiveDate>,
    pub anadidos_dia_record: usize,
    pub anadidos_en_el_anio: usize,
    /// Día con más obras terminadas (un maratón).
    pub dia_mas_terminados: Option<NaiveDate>,
    pub terminados_dia_record: Vec<Obra<'a>>,
    pub propositos: usize,
    pub propositos_cumplidos: usize,
    pub lista_propositos: Vec<Proposito>,
    pub en_curso: Vec<Obra<'a>>,
    pub pendientes: usize,
}

pub fn terminado_en(e: &ElementoBiblioteca, anio: i32) -> bool {
    e.estado == EstadoBiblioteca::Completado && e.anio() == Some(anio)
}

/// Día local en que se terminó.
pub fn dia_terminado(e: &ElementoBiblioteca) -> Option<NaiveDate> {
    e.completado.as_ref().map(|c| c.en_local().date())
}

/// Obras de un tipo sin las excluidas en los ajustes.
pub fn obras_de<'a>(biblioteca: &'a [ElementoBiblioteca], del_tipo: impl Fn(&ElementoBiblioteca) -> bool, ajustes: &AjustesTipo) -> Vec<Obra<'a>> {
    let excluidos: HashSet<String> = ajustes.excluir.iter().map(|t| normalizar(t)).collect();
    biblioteca.iter().filter(|e| del_tipo(e) && !ajustes.excluir.contains(&e.id) && !excluidos.contains(&normalizar(&e.titulo))).collect()
}

/// Una obra por id o por título normalizado (exacto o contenido).
pub fn buscar<'a>(obras: &[Obra<'a>], clave: Option<&str>) -> Option<Obra<'a>> {
    let clave = clave.map(str::trim).filter(|c| !c.is_empty())?;
    if let Some(o) = obras.iter().find(|o| o.id == clave) {
        return Some(o);
    }
    let buscado = normalizar(clave);
    obras.iter().find(|o| normalizar(&o.titulo) == buscado).or_else(|| obras.iter().find(|o| normalizar(&o.titulo).contains(&buscado))).copied()
}

/// Un creador o varios separados por comas, «/», « y » o « & ».
pub fn nombres(texto: Option<&str>) -> Vec<String> {
    let texto = texto.unwrap_or_default().replace(" y ", ",").replace(" & ", ",").replace('/', ",");
    texto
        .split(',')
        .map(str::trim)
        .filter(|p| p.chars().count() > 1 && !p.to_lowercase().contains("(mac)") && !p.eq_ignore_ascii_case("unknown"))
        .map(str::to_owned)
        .collect()
}

/// Cuenta en una lista que conserva el orden de llegada.
fn sumar<K: PartialEq>(lista: &mut Vec<(K, usize)>, clave: K) {
    match lista.iter_mut().find(|(k, _)| *k == clave) {
        Some((_, n)) => *n += 1,
        None => lista.push((clave, 1)),
    }
}

impl<'a> Comun<'a> {
    /// Los terminados del año; va antes de los cálculos propios.
    pub fn nuevo(anio: i32, ajustes: AjustesTipo, obras: &[Obra<'a>]) -> Self {
        let mut terminados: Vec<Obra<'a>> = obras.iter().copied().filter(|e| terminado_en(e, anio)).collect();
        terminados.sort_by_key(|e| e.completado.as_ref().map(|c| c.instante()));
        let terminados_anterior = obras.iter().filter(|e| terminado_en(e, anio - 1)).count();
        Comun { anio, ajustes, terminados, terminados_anterior, ..Comun::default() }
    }

    /// Obras con nota de las terminadas en el año.
    pub fn valorados(&self) -> Vec<Obra<'a>> {
        self.terminados.iter().copied().filter(|e| e.valoracion.is_some()).collect()
    }

    pub fn completar(&mut self, entrada: Entrada<'a>, obras: &[Obra<'a>], meta_del_tipo: impl Fn(&PropositoBiblioteca) -> bool, criterio: &dyn Criterio<'a>) {
        self.calcular_notas(obras, criterio);
        self.calcular_creadores(obras, criterio);
        self.calcular_generos(criterio);
        self.calcular_sagas(obras, entrada.catalogo);
        self.calcular_epocas(obras);
        self.calcular_propositos(entrada.propositos.iter().filter(|m| meta_del_tipo(m)), entrada.biblioteca);
        self.en_curso = obras.iter().copied().filter(|e| e.estado == EstadoBiblioteca::EnCurso).collect();
        self.pendientes = obras.iter().filter(|e| e.estado == EstadoBiblioteca::Pendiente).count();
    }

    fn ordenar_por_nota(&self, lista: &mut [Obra<'a>], criterio: &dyn Criterio<'a>) {
        lista.sort_by(|a, b| {
            let nota = b.valoracion.unwrap_or(-1.0).total_cmp(&a.valoracion.unwrap_or(-1.0));
            nota.then_with(|| criterio.peso(b).cmp(&criterio.peso(a)))
        });
    }

    fn calcular_notas(&mut self, obras: &[Obra<'a>], criterio: &dyn Criterio<'a>) {
        let mut con_nota = self.valorados();
        if !con_nota.is_empty() {
            self.nota_media = Some(con_nota.iter().filter_map(|e| e.valoracion).sum::<f64>() / con_nota.len() as f64);
            for nota in con_nota.iter().filter_map(|e| e.valoracion) {
                self.notas_por_estrella[(nota.round() as usize).clamp(1, 5) - 1] += 1;
            }
        }
        self.ordenar_por_nota(&mut con_nota, criterio);
        self.destacado =
            buscar(obras, self.ajustes.destacado.as_deref()).or_else(|| con_nota.first().copied()).or_else(|| criterio.destacado_sin_nota(&self.terminados));
        self.portada = buscar(obras, self.ajustes.portada.as_deref()).or(self.destacado).or_else(|| self.terminados.last().copied());
        if con_nota.len() >= 3 {
            let peor = con_nota[con_nota.len() - 1];
            let media = self.nota_media.unwrap_or(0.0);
            if peor.valoracion.unwrap_or(0.0) < media - 0.4 && self.destacado.is_none_or(|d| d.id != peor.id) {
                self.peor_valorado = Some(peor);
            }
        }
    }

    fn calcular_creadores(&mut self, obras: &[Obra<'a>], criterio: &dyn Criterio<'a>) {
        let anio = self.anio;
        let antes = obras.iter().filter(|e| e.estado == EstadoBiblioteca::Completado && e.anio().is_some_and(|a| a < anio));
        let previos: HashSet<String> = antes.flat_map(|e| nombres(criterio.creador(e))).map(|n| normalizar(&n)).collect();
        let mut por_creador: Vec<(String, String, Vec<Obra<'a>>)> = Vec::new();
        for &e in &self.terminados {
            for nombre in nombres(criterio.creador(e)) {
                let clave = normalizar(&nombre);
                match por_creador.iter_mut().find(|(c, ..)| *c == clave) {
                    Some((.., lista)) => lista.push(e),
                    None => por_creador.push((clave, nombre, vec![e])),
                }
            }
        }
        let peso = |c: &Creador<'a>| c.obras.iter().map(|&o| criterio.peso(o)).sum::<i64>();
        self.creadores = por_creador.into_iter().map(|(clave, nombre, obras)| Creador { nombre, obras, nuevo: !previos.contains(&clave) }).collect();
        self.creadores.sort_by(|a, b| b.obras.len().cmp(&a.obras.len()).then_with(|| peso(b).cmp(&peso(a))).then_with(|| a.nombre.cmp(&b.nombre)));
    }

    /// En los empates gana el género que suele ir primero en las fichas y,
    /// después, el de las obras con más peso.
    fn calcular_generos(&mut self, criterio: &dyn Criterio<'a>) {
        let mut cuenta: Vec<(String, String, usize, i64)> = Vec::new();
        for &e in &self.terminados {
            let texto = e.ficha.genre.as_deref().unwrap_or_default().replace(" y ", ",");
            let mut vistos = HashSet::new();
            let mut posicion = 0_i64;
            for parte in texto.split([',', '/', ';', '·']).map(str::trim) {
                if parte.chars().count() < 3 {
                    continue;
                }
                let clave = normalizar(parte);
                if !vistos.insert(clave.clone()) {
                    continue;
                }
                let extra = (3 - posicion).max(0) * 1_000_000 + criterio.peso(e) / 60;
                match cuenta.iter_mut().find(|(c, ..)| *c == clave) {
                    Some((_, _, n, p)) => {
                        *n += 1;
                        *p += extra;
                    }
                    None => cuenta.push((clave, mayuscula_inicial(parte), 1, extra)),
                }
                posicion += 1;
            }
        }
        cuenta.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| b.3.cmp(&a.3)).then_with(|| a.0.cmp(&b.0)));
        self.generos = cuenta.into_iter().map(|(_, etiqueta, n, _)| (etiqueta, n)).collect();
    }

    fn calcular_sagas(&mut self, obras: &[Obra<'a>], catalogo: &'a Catalogo) {
        let mut por_saga: Vec<(String, String, Vec<Obra<'a>>)> = Vec::new();
        for &e in &self.terminados {
            let saga = e.saga.as_deref().unwrap_or_default().trim();
            if saga.is_empty() {
                continue;
            }
            let clave = normalizar(saga);
            match por_saga.iter_mut().find(|(c, ..)| *c == clave) {
                Some((.., lista)) => lista.push(e),
                None => por_saga.push((clave, saga.to_owned(), vec![e])),
            }
        }
        for (clave, nombre, mut leidos) in por_saga {
            leidos.sort_by_key(|e| e.numero_saga.unwrap_or(999));
            let de_la_saga: Vec<Obra<'a>> = obras.iter().copied().filter(|e| normalizar(e.saga.as_deref().unwrap_or_default()) == clave).collect();
            let en_curso = de_la_saga.iter().copied().filter(|e| e.estado == EstadoBiblioteca::EnCurso).max_by_key(|e| e.numero_saga.unwrap_or(0));
            let ultimo = de_la_saga.iter().filter(|e| e.estado != EstadoBiblioteca::Pendiente).map(|e| e.numero_saga.unwrap_or(0)).max().unwrap_or(0);
            let siguiente = (ultimo > 0).then(|| siguiente(&clave, ultimo + 1, &de_la_saga, catalogo)).flatten();
            self.sagas.push(Saga { nombre, leidos, en_curso, siguiente });
        }
        self.sagas.sort_by(|a, b| b.leidos.len().cmp(&a.leidos.len()).then_with(|| a.nombre.cmp(&b.nombre)));
    }

    fn calcular_epocas(&mut self, obras: &[Obra<'a>]) {
        let mut por_dia: Vec<(NaiveDate, Vec<Obra<'a>>)> = Vec::new();
        for &e in &self.terminados {
            if let Some(anio) = e.ficha.anio_salida.filter(|a| *a > 0) {
                if self.anio_mas_antiguo.is_none_or(|a| anio < a) {
                    self.anio_mas_antiguo = Some(anio);
                    self.obra_mas_antigua = Some(e);
                }
                if self.anio_mas_reciente.is_none_or(|a| anio >= a) {
                    self.anio_mas_reciente = Some(anio);
                    self.obra_mas_reciente = Some(e);
                }
            }
            let Some(dia) = dia_terminado(e) else { continue };
            self.terminados_por_mes[dia.month0() as usize] += 1;
            match por_dia.iter_mut().find(|(d, _)| *d == dia) {
                Some((_, lista)) => lista.push(e),
                None => por_dia.push((dia, vec![e])),
            }
        }
        for (dia, lista) in por_dia {
            if lista.len() > self.terminados_dia_record.len() {
                self.dia_mas_terminados = Some(dia);
                self.terminados_dia_record = lista;
            }
        }
        let mut anadidos = Vec::new();
        for e in obras {
            let Some(dia) = e.creado.as_ref().map(|c| c.en_local().date()).filter(|d| d.year() == self.anio) else { continue };
            self.anadidos_en_el_anio += 1;
            sumar(&mut anadidos, dia);
        }
        for (dia, n) in anadidos {
            if n > self.anadidos_dia_record {
                self.anadidos_dia_record = n;
                self.dia_mas_anadidos = Some(dia);
            }
        }
    }

    fn calcular_propositos<'m>(&mut self, metas: impl Iterator<Item = &'m PropositoBiblioteca>, biblioteca: &[ElementoBiblioteca]) {
        for meta in metas.filter(|m| m.anio == Some(i64::from(self.anio))) {
            let enlazado = biblioteca.iter().find(|e| meta.elemento.as_deref() == Some(e.id.as_str()));
            let cumplido = meta.estado == EstadoProposito::Completado || enlazado.is_some_and(|e| terminado_en(e, self.anio));
            self.propositos += 1;
            self.propositos_cumplidos += usize::from(cumplido);
            let portada = enlazado.and_then(|e| e.portada.clone()).or_else(|| meta.portada.clone());
            self.lista_propositos.push(Proposito { titulo: meta.titulo.clone(), portada, cumplido });
        }
        self.lista_propositos.sort_by_key(|p| !p.cumplido);
    }
}

fn mayuscula_inicial(texto: &str) -> String {
    let mut letras = texto.chars();
    letras.next().map_or_else(String::new, |p| p.to_uppercase().chain(letras).collect())
}

/// La entrega `numero` de la saga: la del catálogo (con su fecha prevista)
/// o, si no está, la de la Biblioteca.
fn siguiente<'a>(saga: &str, numero: i64, de_la_saga: &[Obra<'a>], catalogo: &'a Catalogo) -> Option<Siguiente<'a>> {
    let mut en_biblioteca = de_la_saga.iter().copied().rfind(|e| e.numero_saga == Some(numero));
    for coleccion in &catalogo.colecciones {
        for i in coleccion.obras() {
            let obra = &catalogo.obras[i];
            if obra.numero_saga != Some(numero) || normalizar(obra.saga.as_deref().unwrap_or_default()) != saga {
                continue;
            }
            let id = obra.claves_catalogo.first().and_then(|c| c.rsplit('/').next()).unwrap_or_default();
            let fecha = coleccion.fechas.get(id).map(|f| f.trim().to_owned()).filter(|f| !f.is_empty());
            en_biblioteca = en_biblioteca.or_else(|| de_la_saga.iter().copied().find(|e| e.claves_catalogo.iter().any(|c| obra.claves_catalogo.contains(c))));
            return Some(Siguiente {
                titulo: en_biblioteca.map_or_else(|| obra.titulo.clone(), |e| e.titulo.clone()),
                numero,
                portada: en_biblioteca.and_then(|e| e.portada.clone()).or_else(|| obra.portada.clone()),
                libro: en_biblioteca,
                fecha_prevista: fecha,
                anio_salida: obra.ficha.anio_salida,
            });
        }
    }
    let libro = en_biblioteca?;
    Some(Siguiente {
        titulo: libro.titulo.clone(),
        numero,
        portada: libro.portada.clone(),
        libro: Some(libro),
        fecha_prevista: None,
        anio_salida: libro.ficha.anio_salida,
    })
}
