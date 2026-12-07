//! Pantalla Ajustes (`settings_page.dart`).
//!
//! - `tarjeta`: las tarjetas plegables (todas empiezan plegadas) y sus filas.
//! - `dia`: «Regla del día» y «Notificaciones», con sus desplegables.
//! - `conexiones`: Kindle, Google Calendar y Steam.
//! - `sistema`: copias de seguridad, «Estado del sistema» y «Consejos y atajos».
//! - `lateral`: Ropa, «Secciones y pestañas», Categorías y Completadas.
//! - `secciones`: el diálogo «Secciones y pestañas».
//!
//! Las
//! copias completas y los recordatorios solo se hacen con los datos reales
//! (con una carpeta de pruebas, las pruebas de avisos sí funcionan). «Conexión
//! Android» no está porque la app de Android se retira.

mod conexiones;
mod deseados_steam;
mod dia;
mod google;
mod juegos_steam;
mod kindle;
mod lateral;
mod secciones;
mod sistema;
mod steam;
mod tarjeta;

use std::collections::HashSet;

use gpui_kit::{div, prelude::*, px, AnyElement, Context, Div, Entity, Window};
use todo_almacen::sistema::{self as externo, Kindle, ResumenCopias};
use todo_aplicacion::Espacio;
use todo_dominio::enumerados::EstadoBiblioteca;
use todo_dominio::enumerados::Seccion;
use todo_ui_kit::aviso::Aviso;
use todo_ui_kit::menu::Medida;
use todo_ui_kit::tema::argb;
use todo_ui_kit::{pagina, Tema};

use crate::datos::Datos;
use crate::editores::selector_color::{ColorElegido, SelectorColor};
use tarjeta::Tarjeta;

/// Ancho del contenido a partir del cual hay dos columnas (`maxWidth < 1040`).
const ANCHO_DOS_COLUMNAS: f32 = 1040.0;
/// Lo que ocupan la barra lateral y los márgenes de la página en 1080p.
const FUERA_DEL_CONTENIDO: f32 = 314.0;

/// Desplegable abierto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Desplegable {
    FinDelDia,
    SiguienteDia,
    Recordatorio,
}

pub struct PantallaAjustes {
    datos: Entity<Datos>,
    abiertas: HashSet<Tarjeta>,
    selector_marco: Option<Entity<SelectorColor>>,
    desplegable: Option<Desplegable>,
    medida_fin: Medida,
    medida_siguiente: Medida,
    medida_recordatorio: Medida,
    /// Diálogo «Secciones y pestañas» y las secciones desplegadas dentro.
    secciones: bool,
    pestanas_abiertas: HashSet<Seccion>,
    copias: Option<ResumenCopias>,
    kindle: Kindle,
    /// Instalando el complemento por USB (`_lanSyncBusy`).
    kindle_ocupado: bool,
    steam: steam::EstadoSteam,
    /// ID y secreto del cliente OAuth de Google.
    google_campos: Option<(Entity<todo_ui_kit::campo::Campo>, Entity<todo_ui_kit::campo::Campo>)>,
    aviso: Option<(String, u32)>,
    /// Último fallo al mostrar un aviso de prueba (`notificationError`).
    error_avisos: Option<String>,
    /// Confirmación de «Crear copia ahora» abierta.
    copia_pedida: bool,
    /// La copia se está lanzando (`_backupBusy`).
    preparando_copia: bool,
}

impl PantallaAjustes {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        cx.observe(&datos, |_, _, cx| cx.notify()).detach();
        let pantalla = Self {
            datos,
            abiertas: HashSet::new(),
            selector_marco: None,
            desplegable: None,
            medida_fin: Medida::default(),
            medida_siguiente: Medida::default(),
            medida_recordatorio: Medida::default(),
            secciones: false,
            pestanas_abiertas: HashSet::new(),
            copias: None,
            kindle: externo::kindle(&externo::carpeta_agente()),
            kindle_ocupado: false,
            steam: steam::EstadoSteam::default(),
            google_campos: None,
            aviso: None,
            error_avisos: None,
            copia_pedida: false,
            preparando_copia: false,
        };
        pantalla.cargar_copias(cx);
        pantalla.cargar_steam(cx);
        pantalla
    }

    fn cargar_copias(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |p, cx| {
            let resumen = cx.background_executor().spawn(async { externo::resumen_copias(&externo::carpeta_copias()) }).await;
            let _ = p.update(cx, |p, cx| {
                p.copias = Some(resumen);
                cx.notify();
            });
        })
        .detach();
    }

    fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        self.datos.update(cx, |d, cx| d.cambiar(cx, cambio));
    }

    fn alternar(&mut self, tarjeta: Tarjeta, cx: &mut Context<Self>) {
        if !self.abiertas.remove(&tarjeta) {
            self.abiertas.insert(tarjeta);
        }
        cx.notify();
    }

    fn marcos_biblioteca(&self, tema: &Tema, cx: &Context<Self>) -> Div {
        let espacio = &self.datos.read(cx).espacio;
        div().flex().flex_col().children(EstadoBiblioteca::TODOS.iter().copied().map(|estado| {
            let rotulo = todo_aplicacion::biblioteca::textos::estado_singular(Some(estado));
            let color = espacio.color_marco_biblioteca(estado);
            let boton = todo_ui_kit::boton::texto(format!("marco-{estado:?}"), "Cambiar color", tema)
                .on_click(cx.listener(move |p, _, window, cx| p.elegir_marco(estado, color, window, cx)));
            let muestra = div().size(px(16.0)).rounded_full().bg(argb(color));
            tarjeta::fila(rotulo, div().flex().items_center().gap(px(8.0)).child(muestra).child(boton), tema)
        }))
    }

    fn elegir_marco(&mut self, estado: EstadoBiblioteca, color: u32, window: &mut Window, cx: &mut Context<Self>) {
        let selector = cx.new(|cx| SelectorColor::new(color, "Color del marco", "Elige un color para este estado de Biblioteca.", window, cx));
        cx.subscribe(&selector, move |p, _, elegido: &ColorElegido, cx| {
            p.selector_marco = None;
            if let Some(color) = elegido.0 {
                p.cambiar(cx, |e| e.poner_color_marco_biblioteca(estado, color));
            }
            cx.notify();
        })
        .detach();
        self.selector_marco = Some(selector);
        cx.notify();
    }

    fn abrir_desplegable(&mut self, cual: Desplegable, cx: &mut Context<Self>) {
        self.desplegable = Some(cual);
        cx.notify();
    }

    /// «Crear copia ahora». Con la copia de datos de la migración no se hace:
    /// la rotación borraría copias buenas de los datos reales.
    fn pedir_copia(&mut self, cx: &mut Context<Self>) {
        if self.preparando_copia {
            return;
        }
        if !todo_almacen::rutas::usa_datos_reales() {
            self.avisar("Las copias completas se siguen creando desde la app actual.", cx);
            return;
        }
        self.copia_pedida = true;
        cx.notify();
    }

    fn cerrar_copia(&mut self, cx: &mut Context<Self>) {
        self.copia_pedida = false;
        cx.notify();
    }

    /// Guarda lo pendiente, deja la copia lanzada y cierra la app.
    fn crear_copia(&mut self, cx: &mut Context<Self>) {
        self.copia_pedida = false;
        self.preparando_copia = true;
        self.datos.read(cx).esperar_guardado();
        match todo_almacen::copia::programar_al_cerrar() {
            Ok(()) => cx.quit(),
            Err(error) => {
                self.preparando_copia = false;
                self.avisar(format!("No se pudo iniciar la copia: {error}"), cx);
                self.cargar_copias(cx);
            }
        }
    }

    /// «Enviar prueba» y «Probar alarma importante».
    fn probar_aviso(&mut self, alarma: bool, cx: &mut Context<Self>) {
        let avisos = &self.datos.read(cx).avisos;
        let respuesta = if alarma { avisos.probar_alarma() } else { avisos.probar() };
        cx.spawn(async move |p, cx| {
            let resultado = cx.background_executor().spawn(async move { respuesta.recv().unwrap_or_else(|_| Err(String::new())) }).await;
            let _ = p.update(cx, |p, cx| {
                // La alarma de prueba, como en Flutter, solo avisa si falla.
                let texto = match (&resultado, alarma) {
                    (Ok(()), true) => None,
                    (Ok(()), false) => Some("Notificación de prueba enviada."),
                    (Err(_), _) => Some("No se pudo mostrar la notificación."),
                };
                p.error_avisos = resultado.err().filter(|e| !e.is_empty());
                match texto {
                    Some(texto) => p.avisar(texto, cx),
                    None => cx.notify(),
                }
            });
        })
        .detach();
    }

    /// `SnackBar` de 4 segundos.
    fn avisar(&mut self, texto: impl Into<String>, cx: &mut Context<Self>) {
        let numero = self.aviso.as_ref().map_or(1, |(_, n)| n + 1);
        self.aviso = Some((texto.into(), numero));
        cx.notify();
        cx.spawn(async move |pantalla, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = pantalla.update(cx, |p, cx| {
                if p.aviso.as_ref().is_some_and(|(_, n)| *n == numero) {
                    p.aviso = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Tarjeta plegable con su contenido si está abierta.
    fn tarjeta(&self, t: Tarjeta, tema: &Tema, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let contenido = self.abiertas.contains(&t).then(|| match t {
            Tarjeta::Dia => dia::regla(self, tema, cx),
            Tarjeta::Avisos => dia::avisos(self, tema, cx),
            Tarjeta::Kindle => conexiones::kindle(self, tema, cx),
            Tarjeta::Google => conexiones::google(self, tema, window, cx),
            Tarjeta::Steam => conexiones::steam(self, tema, window, cx),
            Tarjeta::Copias => sistema::copias(self, tema, cx),
            Tarjeta::Ropa => lateral::ropa(self, tema, cx),
            Tarjeta::MarcosBiblioteca => self.marcos_biblioteca(tema, cx).into_any_element(),
            Tarjeta::Secciones => lateral::secciones(tema, cx),
            Tarjeta::Categorias => lateral::categorias(self, tema, cx),
            Tarjeta::Completadas => lateral::completadas(tema, cx),
            Tarjeta::Estado => sistema::estado(self, tema, cx),
            Tarjeta::Consejos => sistema::consejos(tema),
        });
        tarjeta::tarjeta(t, contenido, tema, cx).into_any_element()
    }

    fn columna(&self, id: &'static str, tarjetas: &[Tarjeta], window: &Window, cx: &mut Context<Self>) -> Div {
        let tema = &Tema::actual(cx);
        let lista = div().id(id).size_full().overflow_y_scroll().flex().flex_col().gap(px(16.0));
        let lista = tarjetas.iter().fold(lista, |l, &t| l.child(self.tarjeta(t, tema, window, cx)));
        div().h_full().min_h_0().child(lista)
    }
}

impl Render for PantallaAjustes {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        if self.abiertas.contains(&Tarjeta::Steam) {
            self.preparar_steam(window, cx);
        }
        if self.abiertas.contains(&Tarjeta::Google) {
            self.preparar_google(window, cx);
        }
        let ancho = f32::from(window.viewport_size().width) - FUERA_DEL_CONTENIDO;
        let cuerpo = if ancho < ANCHO_DOS_COLUMNAS {
            self.columna("ajustes", &Tarjeta::UNA_COLUMNA, window, cx).w_full()
        } else {
            let izquierda = self.columna("ajustes-izquierda", &Tarjeta::IZQUIERDA, window, cx).flex_1().min_w_0();
            let derecha = self.columna("ajustes-derecha", &Tarjeta::DERECHA, window, cx).w(px(360.0)).flex_none();
            div().size_full().flex().child(izquierda).child(div().w(px(18.0)).flex_none()).child(derecha)
        };
        div()
            .size_full()
            .pt(px(18.0))
            .px(px(22.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .child(pagina::cabecera("Ajustes", div(), &tema))
            .child(div().h(px(14.0)).flex_none())
            .child(div().flex_1().min_h_0().child(cuerpo))
            .children(dia::menu(self, cx))
            .children(self.secciones.then(|| secciones::dialogo(self, &tema, window, cx)))
            .children(self.copia_pedida.then(|| sistema::dialogo_copia(&tema, cx)))
            .children(self.steam.juegos.clone())
            .children(self.selector_marco.clone())
            .children(self.steam.deseados.clone())
            .children(self.aviso.as_ref().map(|(t, _)| Aviso::new(t.clone())))
    }
}
