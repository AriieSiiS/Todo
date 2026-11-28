//! Estado del editor: la lista de bloques vivos (cada uno con su campo) y
//! lo que pasa al escribir, partir, unir y moverse entre bloques.

use gpui_kit::{App, AppContext, Context, Entity, EventEmitter, Subscription, Window};

use super::markdown::{self, Bloque, Tipo};
use crate::campo::marcas::{self, Tramo};
use crate::campo::{Borde, Campo, EventoCampo};

/// `Directo`: la ficha de Notas (17 px, interlineado 1,55). `Compacto`: el
/// diálogo y el panel de edición (16 px, 1,15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modo {
    Directo,
    Compacto,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventoEditor {
    Cambio,
    /// Se eligió «Imagen» en el menú de la barra: quien lo usa pide la
    /// imagen y llama a `insertar_imagen`.
    PedirImagen,
}

pub(super) struct Vivo {
    pub tipo: Tipo,
    pub campo: Entity<Campo>,
    _aviso: Subscription,
}

/// Menú que sale al escribir «/» (`customSlashCommand`).
pub(super) struct Barra {
    pub bloque: usize,
    /// Byte donde está la «/».
    pub inicio: usize,
    pub elegido: usize,
}

pub struct EditorBloques {
    pub(super) bloques: Vec<Vivo>,
    pub(super) modo: Modo,
    pub(super) pista: String,
    pub(super) barra: Option<Barra>,
    /// Bloque con el foco (o el último que lo tuvo).
    pub(super) activo: usize,
}

impl EventEmitter<EventoEditor> for EditorBloques {}

impl EditorBloques {
    pub fn new(markdown: &str, modo: Modo, pista: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut editor = Self { bloques: Vec::new(), modo, pista: pista.to_owned(), barra: None, activo: 0 };
        editor.cargar(markdown, window, cx);
        editor
    }

    /// Bloques de un Markdown. En la ficha no se ven las líneas vacías; en
    /// el diálogo cada línea en blanco es un párrafo vacío (como en Flutter).
    fn cargar(&mut self, md: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut bloques = match self.modo {
            Modo::Directo => markdown::leer(md),
            Modo::Compacto => markdown::leer_con_huecos(md),
        };
        if bloques.is_empty() {
            bloques.push(Bloque::parrafo(""));
        }
        self.bloques = bloques.into_iter().map(|b| self.vivo(b, window, cx)).collect();
        self.activo = 0;
        self.barra = None;
    }

    pub fn poner_markdown(&mut self, md: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.cargar(md, window, cx);
        cx.notify();
    }

    fn vivo(&self, bloque: Bloque, window: &mut Window, cx: &mut Context<Self>) -> Vivo {
        let estilo = super::vista::estilo(&bloque.tipo, self.modo, cx);
        let Bloque { tipo, texto, tramos } = bloque;
        let campo = cx.new(|cx| {
            let mut c = Campo::new(texto, estilo, window, cx).en_bloque().recortado();
            c.poner_contenido(c.texto().to_owned(), tramos, cx);
            c
        });
        let aviso = cx.subscribe_in(&campo, window, |e: &mut Self, campo, evento, window, cx| e.al_campo(campo, evento, window, cx));
        Vivo { tipo, campo, _aviso: aviso }
    }

    pub fn markdown(&self, cx: &App) -> String {
        markdown::escribir(&self.datos(cx))
    }

    fn datos(&self, cx: &App) -> Vec<Bloque> {
        self.bloques
            .iter()
            .map(|v| {
                let c = v.campo.read(cx);
                Bloque { tipo: v.tipo.clone(), texto: c.texto().to_owned(), tramos: c.tramos().to_vec() }
            })
            .collect()
    }

    pub(super) fn numeros(&self) -> Vec<u32> {
        let bloques: Vec<Bloque> = self.bloques.iter().map(|v| Bloque { tipo: v.tipo.clone(), texto: String::new(), tramos: Vec::new() }).collect();
        markdown::numeros(&bloques)
    }

    fn indice(&self, campo: &Entity<Campo>) -> Option<usize> {
        self.bloques.iter().position(|v| v.campo == *campo)
    }

    fn cambio(&mut self, cx: &mut Context<Self>) {
        cx.emit(EventoEditor::Cambio);
        cx.notify();
    }

    fn al_campo(&mut self, campo: &Entity<Campo>, evento: &EventoCampo, window: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.indice(campo) else { return };
        self.activo = i;
        match evento {
            EventoCampo::Cambio => {
                self.atajo_markdown(i, window, cx);
                self.revisar_barra(cx);
                self.cambio(cx);
            }
            EventoCampo::Dividir => self.dividir(i, window, cx),
            EventoCampo::UnirAnterior => self.unir_anterior(i, window, cx),
            EventoCampo::UnirSiguiente => self.unir_siguiente(i, window, cx),
            EventoCampo::Salir(borde) => self.salir(i, *borde, window, cx),
            EventoCampo::PegarLineas(texto) => self.pegar(i, texto, window, cx),
            EventoCampo::Barra => {
                let inicio = campo.read(cx).posicion().saturating_sub(1);
                self.barra = Some(Barra { bloque: i, inicio, elegido: 0 });
                cx.notify();
            }
            EventoCampo::Enviar => {}
        }
    }

    /// Pone el cursor en el bloque `i` (o el más cercano con texto).
    pub(super) fn colocar(&mut self, i: usize, posicion: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(v) = self.bloques.get(i) else { return };
        self.activo = i;
        let campo = v.campo.clone();
        campo.update(cx, |c, cx| {
            let fin = c.texto().len();
            c.colocar(posicion.unwrap_or(fin), window, cx);
        });
    }

    fn contenido(&self, i: usize, cx: &App) -> (String, Vec<Tramo>) {
        let c = self.bloques[i].campo.read(cx);
        (c.texto().to_owned(), c.tramos().to_vec())
    }

    pub(super) fn insertar_bloque(&mut self, i: usize, bloque: Bloque, window: &mut Window, cx: &mut Context<Self>) {
        let vivo = self.vivo(bloque, window, cx);
        self.bloques.insert(i, vivo);
    }

    /// Intro: una lista vacía vuelve a ser párrafo; si no, se parte en el
    /// cursor y lo de la derecha va a un bloque nuevo (párrafo tras un título).
    fn dividir(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let (texto, tramos) = self.contenido(i, cx);
        let tipo = self.bloques[i].tipo.clone();
        let es_lista = matches!(tipo, Tipo::Vineta | Tipo::Numerada(_) | Tipo::Tarea(_) | Tipo::Cita);
        if es_lista && texto.is_empty() {
            return self.poner_tipo_en(i, Tipo::Parrafo, window, cx);
        }
        let rango = self.bloques[i].campo.read(cx).seleccion();
        let derecha = Bloque { tipo: siguiente_tipo(&tipo), texto: texto[rango.end..].to_owned(), tramos: marcas::recortar(&tramos, rango.end, texto.len()) };
        let izquierda = marcas::recortar(&tramos, 0, rango.start);
        self.bloques[i].campo.update(cx, |c, cx| c.poner_contenido(texto[..rango.start].to_owned(), izquierda, cx));
        self.insertar_bloque(i + 1, derecha, window, cx);
        self.colocar(i + 1, Some(0), window, cx);
        self.cambio(cx);
    }

    /// Retroceso al principio: un bloque con formato pasa a párrafo; un
    /// párrafo se une al anterior (o borra la imagen o el divisor de antes).
    fn unir_anterior(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.bloques[i].tipo != Tipo::Parrafo {
            return self.poner_tipo_en(i, Tipo::Parrafo, window, cx);
        }
        if i == 0 {
            return;
        }
        if self.bloques[i - 1].tipo.sin_texto() {
            self.bloques.remove(i - 1);
            self.colocar(i - 1, Some(0), window, cx);
            return self.cambio(cx);
        }
        self.juntar(i - 1, window, cx);
    }

    fn unir_siguiente(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        if i + 1 >= self.bloques.len() {
            return;
        }
        if self.bloques[i + 1].tipo.sin_texto() {
            self.bloques.remove(i + 1);
            return self.cambio(cx);
        }
        self.juntar(i, window, cx);
    }

    /// Pasa el texto del bloque `i + 1` al final del `i`.
    fn juntar(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let (texto, tramos) = self.contenido(i, cx);
        let (otro, otros) = self.contenido(i + 1, cx);
        let union = marcas::unir(tramos, texto.len(), &otros);
        let largo = texto.len();
        self.bloques[i].campo.update(cx, |c, cx| c.poner_contenido(format!("{texto}{otro}"), union, cx));
        self.bloques.remove(i + 1);
        self.colocar(i, Some(largo), window, cx);
        self.cambio(cx);
    }

    fn salir(&mut self, i: usize, borde: Borde, window: &mut Window, cx: &mut Context<Self>) {
        let arriba = matches!(borde, Borde::Arriba | Borde::Izquierda);
        let destino = if arriba {
            (0..i).rev().find(|j| !self.bloques[*j].tipo.sin_texto())
        } else {
            (i + 1..self.bloques.len()).find(|j| !self.bloques[*j].tipo.sin_texto())
        };
        if let Some(j) = destino {
            self.colocar(j, if arriba { None } else { Some(0) }, window, cx);
        }
    }

    /// Pegar varias líneas: la primera sigue en el bloque y las demás son
    /// bloques nuevos (leídos como Markdown).
    fn pegar(&mut self, i: usize, texto: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut lineas = texto.split('\n');
        let primera = lineas.next().unwrap_or_default().to_owned();
        let resto: Vec<Bloque> = lineas.flat_map(markdown::leer).collect();
        self.bloques[i].campo.update(cx, |c, cx| c.insertar_texto(&primera, window, cx));
        let mut j = i;
        for bloque in resto {
            j += 1;
            self.insertar_bloque(j, bloque, window, cx);
        }
        self.colocar(j, None, window, cx);
        self.cambio(cx);
    }

    /// «# », «- », «[] », «1. », «> » y «---» al principio de un párrafo.
    fn atajo_markdown(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.bloques[i].tipo != Tipo::Parrafo {
            return;
        }
        let (texto, tramos) = self.contenido(i, cx);
        let cursor = self.bloques[i].campo.read(cx).posicion();
        let Some((tipo, largo)) = atajo(&texto[..cursor]) else { return };
        let resto = marcas::recortar(&tramos, largo, texto.len());
        self.bloques[i].campo.update(cx, |c, cx| c.poner_contenido(texto[largo..].to_owned(), resto, cx));
        if tipo == Tipo::Divisor {
            self.bloques[i].tipo = Tipo::Divisor;
            self.insertar_bloque(i + 1, Bloque::parrafo(""), window, cx);
            return self.colocar(i + 1, Some(0), window, cx);
        }
        self.bloques[i].tipo = tipo;
        self.restilar(i, cx);
        self.colocar(i, Some(0), window, cx);
    }

    pub(super) fn restilar(&mut self, i: usize, cx: &mut Context<Self>) {
        let estilo = super::vista::estilo(&self.bloques[i].tipo, self.modo, cx);
        self.bloques[i].campo.update(cx, |c, cx| c.poner_estilo(estilo, cx));
    }

    pub(super) fn poner_tipo_en(&mut self, i: usize, tipo: Tipo, window: &mut Window, cx: &mut Context<Self>) {
        self.bloques[i].tipo = tipo;
        self.restilar(i, cx);
        let posicion = self.bloques[i].campo.read(cx).posicion();
        self.colocar(i, Some(posicion), window, cx);
        self.cambio(cx);
    }

    /// Botones de la barra de formato: el tipo del bloque activo, o párrafo
    /// si ya lo era.
    pub fn alternar_tipo(&mut self, tipo: Tipo, window: &mut Window, cx: &mut Context<Self>) {
        let i = self.activo.min(self.bloques.len().saturating_sub(1));
        if self.bloques.get(i).is_none_or(|v| v.tipo.sin_texto()) {
            return;
        }
        let mismo = std::mem::discriminant(&self.bloques[i].tipo) == std::mem::discriminant(&tipo);
        self.poner_tipo_en(i, if mismo { Tipo::Parrafo } else { tipo }, window, cx);
    }

    /// «Estilo de texto»: 0 es texto normal; 1 a 3, títulos.
    pub fn poner_titulo(&mut self, nivel: u8, window: &mut Window, cx: &mut Context<Self>) {
        let i = self.activo.min(self.bloques.len().saturating_sub(1));
        if self.bloques.get(i).is_some_and(|v| !v.tipo.sin_texto()) {
            self.poner_tipo_en(i, if nivel == 0 { Tipo::Parrafo } else { Tipo::Titulo(nivel) }, window, cx);
        }
    }

    pub fn alternar_formato(&mut self, bit: u8, window: &mut Window, cx: &mut Context<Self>) {
        let Some(v) = self.bloques.get(self.activo) else { return };
        let campo = v.campo.clone();
        campo.update(cx, |c, cx| {
            c.alternar_formato(bit, cx);
            c.enfocar(window, cx);
        });
    }

    pub fn formato_activo(&self, bit: u8, cx: &App) -> bool {
        self.bloques.get(self.activo).is_some_and(|v| v.campo.read(cx).formato_activo(bit))
    }

    /// Imagen detrás del bloque activo (si estaba vacío, lo sustituye).
    pub fn insertar_imagen(&mut self, fuente: &str, window: &mut Window, cx: &mut Context<Self>) {
        let i = self.activo.min(self.bloques.len().saturating_sub(1));
        let imagen = Bloque { tipo: Tipo::Imagen(fuente.to_owned()), texto: String::new(), tramos: Vec::new() };
        let vacio = self.bloques.get(i).is_some_and(|v| v.tipo == Tipo::Parrafo && v.campo.read(cx).texto().is_empty());
        let donde = if vacio { i } else { i + 1 };
        self.insertar_bloque(donde, imagen, window, cx);
        if donde + 1 >= self.bloques.len() || self.bloques[donde + 1].tipo.sin_texto() {
            self.insertar_bloque(donde + 1, Bloque::parrafo(""), window, cx);
        }
        self.colocar(donde + 1, Some(0), window, cx);
        self.cambio(cx);
    }

    /// Enfoca el editor (el bloque activo, al final).
    pub fn enfocar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let i = self.activo.min(self.bloques.len().saturating_sub(1));
        self.colocar(i, None, window, cx);
    }

    /// Pulsar debajo del último bloque: cursor al final (con un párrafo nuevo
    /// si el último no tiene texto).
    pub(super) fn enfocar_final(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.bloques.last().is_none_or(|v| v.tipo.sin_texto()) {
            let n = self.bloques.len();
            self.insertar_bloque(n, Bloque::parrafo(""), window, cx);
        }
        let ultimo = self.bloques.len() - 1;
        self.colocar(ultimo, None, window, cx);
    }

    pub(super) fn alternar_tarea(&mut self, i: usize, cx: &mut Context<Self>) {
        if let Some(Tipo::Tarea(hecha)) = self.bloques.get(i).map(|v| v.tipo.clone()) {
            self.bloques[i].tipo = Tipo::Tarea(!hecha);
            self.restilar(i, cx);
            self.cambio(cx);
        }
    }

    /// Algún bloque tiene el foco.
    pub fn enfocado(&self, window: &Window, cx: &App) -> bool {
        self.bloques.iter().any(|v| v.campo.read(cx).enfocado(window))
    }
}

/// Tipo del bloque que sale al pulsar Intro en uno de `tipo`.
fn siguiente_tipo(tipo: &Tipo) -> Tipo {
    match tipo {
        Tipo::Vineta | Tipo::Cita => tipo.clone(),
        Tipo::Numerada(n) => Tipo::Numerada(n + 1),
        Tipo::Tarea(_) => Tipo::Tarea(false),
        _ => Tipo::Parrafo,
    }
}

/// Atajo de Markdown al principio de `antes` (lo que hay hasta el cursor).
fn atajo(antes: &str) -> Option<(Tipo, usize)> {
    let tabla: [(&str, Tipo); 11] = [
        ("# ", Tipo::Titulo(1)),
        ("## ", Tipo::Titulo(2)),
        ("### ", Tipo::Titulo(3)),
        ("- ", Tipo::Vineta),
        ("* ", Tipo::Vineta),
        ("[] ", Tipo::Tarea(false)),
        ("[ ] ", Tipo::Tarea(false)),
        ("[x] ", Tipo::Tarea(true)),
        ("1. ", Tipo::Numerada(1)),
        ("> ", Tipo::Cita),
        ("---", Tipo::Divisor),
    ];
    tabla.into_iter().find(|(prefijo, _)| antes == *prefijo).map(|(p, t)| (t, p.len()))
}
