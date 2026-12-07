//! Editor de obras (`_LibraryItemDialog`) y de propósitos
//! (`_LibraryGoalDialog`).
//!
//! - `mod`: estado, campos de texto, guardado y la portada.
//! - `marco`: cabecera, tipo de contenido, portada y pie.
//! - `lineas`: las filas del editor de obras y sus desplegables.
//! - `proposito`: los campos del editor de propósitos.

mod lineas;
mod marco;
mod proposito;

use chrono::{Datelike, NaiveDate, NaiveTime};
use gpui_kit::{div, prelude::*, App, AppContext, Context, Entity, EventEmitter, FocusHandle, ScrollHandle, Window};
use todo_aplicacion::biblioteca::editor::DatosObra;
use todo_aplicacion::biblioteca::textos;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
use todo_dominio::fecha::FechaHora;
use todo_ui_kit::aviso::Aviso as AvisoKit;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::{dialogo, Tema};

use crate::componentes::imagen_nueva;
use crate::datos::Datos;
use crate::editores::Cerrar;

const ANCHO: f32 = 1040.0;
const PRIORIDAD: usize = 12;

/// Qué se edita.
#[derive(Clone, Debug, PartialEq)]
pub enum Modo {
    /// Una obra; `None` al añadir.
    Obra(Option<String>),
    /// Un propósito nuevo.
    Proposito,
    /// Una obra de una colección que no está en Biblioteca: los cambios se
    /// guardan aparte, con su clave (`onCatalogSave`).
    Catalogo { clave: String, obra: Box<ElementoBiblioteca> },
}

/// Obra guardada; si se acaba de completar, se pide la nota.
pub struct Guardado {
    pub id: String,
    pub completada: bool,
}

/// Campos de texto, en el orden de `CLAVES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Clave {
    Titulo,
    Plataforma,
    Desarrollador,
    Autor,
    AnioSalida,
    Creador,
    Formato,
    Genero,
    Duracion,
    Pais,
    Paginas,
    Pagina,
    Nota,
    Valoracion,
    Enlace,
    Universo,
    Saga,
    NumeroSaga,
    Temporadas,
    ProgresoActual,
    ProgresoTotal,
    ProgresoTemporada,
}

const CLAVES: [Clave; 22] = [
    Clave::Titulo,
    Clave::Plataforma,
    Clave::Desarrollador,
    Clave::Autor,
    Clave::AnioSalida,
    Clave::Creador,
    Clave::Formato,
    Clave::Genero,
    Clave::Duracion,
    Clave::Pais,
    Clave::Paginas,
    Clave::Pagina,
    Clave::Nota,
    Clave::Valoracion,
    Clave::Enlace,
    Clave::Universo,
    Clave::Saga,
    Clave::NumeroSaga,
    Clave::Temporadas,
    Clave::ProgresoActual,
    Clave::ProgresoTotal,
    Clave::ProgresoTemporada,
];

/// Desplegables del editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lista {
    Estado,
    Medio,
    TipoLibro,
    FormatoLibro,
    Publicacion,
    Anio,
}

const LISTAS: usize = 6;

pub struct EditorObra {
    datos: Entity<Datos>,
    modo: Modo,
    /// Lo que no es texto (tipo, estado, fecha, interruptores…).
    d: DatosObra,
    /// Título y tipo de la cabecera al editar.
    titulo: String,
    tipo_obra: &'static str,
    campos: Vec<Entity<Campo>>,
    /// Última nota admitida (`_LimiteNotaSobre5`).
    nota: String,
    anio: i32,
    menu: Option<Lista>,
    medidas: [Medida; LISTAS],
    selector: Option<Entity<SelectorFecha>>,
    aviso: Option<(String, u32)>,
    foco_portada: FocusHandle,
    desplazamiento: ScrollHandle,
}

impl EventEmitter<Cerrar> for EditorObra {}
impl EventEmitter<Guardado> for EditorObra {}

/// Estilo de los campos: 14, peso 600; la pista, 400 y algo transparente.
fn estilo(modo: &Modo, tema: &Tema) -> Estilo {
    let base = Estilo::campo(tema);
    match modo {
        Modo::Proposito => Estilo { color: tema.texto_fuerte, pista: con_alfa(tema.texto_suave, 0.72), ..base },
        Modo::Obra(_) | Modo::Catalogo { .. } => {
            Estilo { tam: 14.0, peso: 600, peso_pista: Some(400), color: tema.texto_fuerte, pista: con_alfa(tema.texto_suave, 0.72), ..base }
        }
    }
}

fn valor(d: &DatosObra, clave: Clave) -> &str {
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

fn valor_mut(d: &mut DatosObra, clave: Clave) -> &mut String {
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

impl EditorObra {
    /// `tipo` y `estado`, al añadir; `anio`, el del propósito.
    pub fn new(datos: Entity<Datos>, modo: Modo, inicio: (TipoBiblioteca, EstadoBiblioteca, i32), window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (tipo, estado, anio) = inicio;
        let obra = match &modo {
            Modo::Obra(Some(id)) => datos.read(cx).espacio.obra(id).cloned(),
            Modo::Catalogo { obra, .. } => Some((**obra).clone()),
            _ => None,
        };
        let mut d = obra.as_ref().map_or_else(|| DatosObra::nuevo(tipo, estado), DatosObra::de);
        d.normalizar_libro();
        let tema = Tema::actual(cx);
        let estilo = estilo(&modo, &tema);
        let lineas = modo != Modo::Proposito;
        let campos = CLAVES.iter().map(|c| Self::crear_campo(*c, valor(&d, *c), (estilo, lineas), window, cx)).collect::<Vec<_>>();
        campos[0].update(cx, |c, cx| c.enfocar(window, cx));
        let editor = Self {
            datos,
            modo,
            nota: d.valoracion.clone(),
            tipo_obra: obra.as_ref().map_or("", textos::tipo_de),
            titulo: obra.map(|o| o.titulo).unwrap_or_default(),
            d,
            campos,
            anio,
            menu: None,
            medidas: Default::default(),
            selector: None,
            aviso: None,
            foco_portada: cx.focus_handle(),
            desplazamiento: ScrollHandle::new(),
        };
        editor.poner_pistas(cx);
        editor
    }

    /// `(estilo, notas_en_varias_lineas)`.
    fn crear_campo(clave: Clave, texto: &str, (estilo, lineas): (Estilo, bool), window: &mut Window, cx: &mut Context<Self>) -> Entity<Campo> {
        let campo = cx.new(|cx| {
            let c = Campo::new(texto, estilo, window, cx);
            if clave == Clave::Nota && lineas {
                c.lineas(3, Some(5))
            } else {
                c
            }
        });
        cx.subscribe(&campo, move |e, campo, ev: &EventoCampo, cx| {
            match ev {
                EventoCampo::Cambio if clave == Clave::Valoracion => e.filtrar_nota(&campo, cx),
                EventoCampo::Enviar if clave != Clave::Nota => e.guardar(cx),
                _ => {}
            }
            cx.notify();
        })
        .detach();
        campo
    }

    fn poner_pistas(&self, cx: &mut Context<Self>) {
        let (tipo, proposito) = (self.d.tipo, self.modo == Modo::Proposito);
        for (clave, campo) in CLAVES.iter().zip(&self.campos) {
            campo.update(cx, |c, _| c.poner_pista(lineas::pista(*clave, tipo, proposito)));
        }
    }

    /// Enfoca la valoración (`focusRating`).
    pub fn enfocar_valoracion(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.campo(Clave::Valoracion).update(cx, |c, cx| c.enfocar(window, cx));
    }

    fn filtrar_nota(&mut self, campo: &Entity<Campo>, cx: &mut Context<Self>) {
        let texto = campo.read(cx).texto().to_owned();
        if todo_aplicacion::biblioteca::editor::nota_admitida(&texto) {
            self.nota = texto;
        } else {
            let anterior = self.nota.clone();
            campo.update(cx, |c, cx| c.poner_texto(anterior, cx));
        }
    }

    pub(crate) fn campo(&self, clave: Clave) -> &Entity<Campo> {
        &self.campos[CLAVES.iter().position(|c| *c == clave).unwrap_or(0)]
    }

    pub(crate) fn texto(&self, clave: Clave, cx: &App) -> String {
        self.campo(clave).read(cx).texto().to_owned()
    }

    fn editando(&self) -> bool {
        matches!(self.modo, Modo::Obra(Some(_)) | Modo::Catalogo { .. })
    }

    /// Obra del catálogo: sin estado ni página de la edición.
    fn catalogo(&self) -> bool {
        matches!(self.modo, Modo::Catalogo { .. })
    }

    fn cerrar(&mut self, cx: &mut Context<Self>) {
        cx.emit(Cerrar);
    }

    /// Cambia el tipo al añadir; un libro elige tipo y formato válidos.
    fn poner_tipo(&mut self, tipo: TipoBiblioteca, cx: &mut Context<Self>) {
        self.d.tipo = tipo;
        self.d.creador = self.texto(Clave::Creador, cx);
        self.d.formato = self.texto(Clave::Formato, cx);
        self.d.normalizar_libro();
        self.poner_texto(Clave::Creador, self.d.creador.clone(), cx);
        self.poner_texto(Clave::Formato, self.d.formato.clone(), cx);
        self.poner_pistas(cx);
        cx.notify();
    }

    pub(crate) fn poner_texto(&self, clave: Clave, texto: String, cx: &mut Context<Self>) {
        self.campo(clave).update(cx, |c, cx| {
            if c.texto() != texto {
                c.poner_texto(texto, cx);
            }
        });
    }

    pub(crate) fn abrir_lista(&mut self, lista: Lista, cx: &mut Context<Self>) {
        self.menu = Some(lista);
        cx.notify();
    }

    pub(crate) fn medida(&self, lista: Lista) -> &Medida {
        &self.medidas[lista as usize]
    }

    /// `SnackBar` de 4 segundos dentro del editor.
    fn avisar(&mut self, texto: impl Into<String>, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |(_, n)| n + 1);
        self.aviso = Some((texto.into(), numero));
        cx.notify();
        cx.spawn(async move |editor, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = editor.update(cx, |e, cx| {
                if e.aviso.as_ref().is_some_and(|(_, n)| *n == numero) {
                    e.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// `showDatePicker` entre 1990 y 2100.
    fn abrir_fecha(&mut self, cx: &mut Context<Self>) {
        let hoy = self.datos.read(cx).espacio.ahora().date();
        let primera = NaiveDate::from_ymd_opt(1990, 1, 1).unwrap_or(hoy);
        let ultima = NaiveDate::from_ymd_opt(2100, 12, 31).unwrap_or(hoy);
        let inicial = self.fecha().clamp(primera, ultima);
        let selector = cx.new(|cx| SelectorFecha::new(inicial, primera, ultima, hoy, cx));
        cx.subscribe(&selector, |e, _, evento: &EventoFecha, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                e.d.completado = Some(FechaHora::local(dia.and_time(NaiveTime::MIN)));
            }
            e.selector = None;
            cx.notify();
        })
        .detach();
        self.selector = Some(selector);
        cx.notify();
    }

    /// Fecha de finalización que se ve (hoy si no hay).
    fn fecha(&self) -> NaiveDate {
        self.d.completado.as_ref().map_or_else(|| chrono::Local::now().date_naive(), FechaHora::dia)
    }

    fn elegir_portada(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |editor, cx| {
            let Some(elegida) = imagen_nueva::elegir(cx).await else { return };
            let _ = editor.update(cx, |e, cx| match elegida {
                Ok(nueva) => e.guardar_portada(&nueva.bytes, false, cx),
                Err(_) => e.avisar("No se pudo guardar la imagen seleccionada.", cx),
            });
        })
        .detach();
    }

    fn pegar_portada(&mut self, cx: &mut Context<Self>) {
        match imagen_nueva::del_portapapeles(cx) {
            Ok(nueva) => self.guardar_portada(&nueva.bytes, true, cx),
            Err(texto) => self.avisar(texto, cx),
        }
    }

    /// `_copyLibraryCover`: la copia en `library_covers` y la pone.
    fn guardar_portada(&mut self, bytes: &[u8], pegada: bool, cx: &mut Context<Self>) {
        match todo_almacen::imagenes::guardar_portada(bytes) {
            Ok(ruta) => {
                self.d.portada = ruta.to_string_lossy().into_owned();
                if pegada {
                    self.avisar("Imagen pegada.", cx);
                }
                cx.notify();
            }
            Err(error) if pegada => self.avisar(format!("No se pudo pegar la portada: {error}"), cx),
            Err(error) => self.avisar(format!("No se pudo cambiar la portada: {error}"), cx),
        }
    }
}

impl EditorObra {
    /// Los campos de texto pasados a los datos.
    fn leer(&self, cx: &App) -> DatosObra {
        let mut d = self.d.clone();
        for clave in CLAVES {
            *valor_mut(&mut d, clave) = self.texto(clave, cx);
        }
        if d.estado == EstadoBiblioteca::Completado && d.completado.is_none() && d.temporada.is_none() {
            d.completado = Some(FechaHora::local(self.fecha().and_time(NaiveTime::MIN)));
        }
        d
    }

    /// `_save`: sin título no hace nada.
    fn guardar(&mut self, cx: &mut Context<Self>) {
        let d = self.leer(cx);
        if d.titulo.trim().is_empty() {
            return;
        }
        let modo = self.modo.clone();
        let anio = self.anio;
        let mut resultado = Ok(None);
        self.datos.update(cx, |datos, cx| {
            datos.cambiar(cx, |e| {
                resultado = match &modo {
                    Modo::Obra(Some(id)) => e.editar_obra(id, &d).map(|nueva| Some((id.clone(), nueva))),
                    Modo::Obra(None) => Ok(Some((e.crear_obra(&d), true))),
                    Modo::Catalogo { clave, obra } => {
                        let mut editada = (**obra).clone();
                        d.aplicar(&mut editada);
                        e.guardar_edicion_coleccion(clave, &editada);
                        Ok(None)
                    }
                    Modo::Proposito => {
                        e.crear_proposito(&d, anio);
                        Ok(None)
                    }
                };
            });
        });
        match resultado {
            Err(texto) => self.avisar(texto, cx),
            Ok(guardado) => {
                if let Some((id, completada)) = guardado {
                    cx.emit(Guardado { id, completada });
                }
                cx.emit(Cerrar);
            }
        }
    }

    /// Años del propósito: el elegido, este y el siguiente.
    fn anios(&self) -> Vec<i32> {
        let actual = chrono::Local::now().year();
        let mut anios = vec![self.anio, actual, actual + 1];
        anios.sort_unstable();
        anios.dedup();
        anios
    }
}

impl Render for EditorObra {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let alto = f32::from(window.viewport_size().height) - 60.0;
        let contenido = marco::panel(self, &tema, window, cx);
        let yo = cx.weak_entity();
        let cerrar: dialogo::Accion = std::rc::Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |e, cx| e.cerrar(cx));
        });
        div()
            .child(dialogo::libre("editor-biblioteca", (ANCHO, alto, 18.0), contenido, (cerrar, PRIORIDAD)).dibujar(window, cx))
            .children(lineas::menu(self, cx))
            .children(self.selector.clone())
            .children(self.aviso.as_ref().map(|(t, _)| AvisoKit::new(t.clone())))
    }
}
