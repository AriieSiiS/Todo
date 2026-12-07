//! Editor de obras (`_LibraryItemDialog`) y de propósitos
//! (`_LibraryGoalDialog`).
//!
//! - `mod`: estado y campos de texto.
//! - `valores`: cada campo leído de los datos de la obra y escrito en ellos.
//! - `fecha_y_portada`: la fecha de finalización y la portada.
//! - `guardar`: leer, validar y guardar.
//! - `marco`: cabecera, tipo de contenido, portada y pie.
//! - `lineas`: las filas del editor de obras y sus desplegables.
//! - `proposito`: los campos del editor de propósitos.

mod lineas;
mod marco;
mod proposito;

use chrono::{Datelike, NaiveDate, NaiveTime};
use gpui_kit::{prelude::*, App, AppContext, Context, Entity, EventEmitter, FocusHandle, ScrollHandle, Window};
use todo_aplicacion::biblioteca::editor::DatosObra;
use todo_aplicacion::biblioteca::textos;
use todo_dominio::biblioteca::ElementoBiblioteca;
use todo_dominio::enumerados::{EstadoBiblioteca, TipoBiblioteca};
use todo_dominio::fecha::FechaHora;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::menu::Medida;
use todo_ui_kit::selector_fecha::{EventoFecha, SelectorFecha};
use todo_ui_kit::tema::con_alfa;
use todo_ui_kit::Tema;

use crate::componentes::imagen_nueva;
use crate::datos::Datos;
use crate::editores::Cerrar;

mod fecha_y_portada;
mod guardar;
mod valores;

use valores::{estilo, valor, valor_mut};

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
}
