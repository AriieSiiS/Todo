//! Modelo compartido por todas las vistas: el `Espacio` y el escritor único.

use futures::channel::mpsc::{unbounded, UnboundedReceiver};
use futures::StreamExt;
use gpui_kit::{App, AppContext, Context, Entity};
use todo_almacen::escritor::{Escritor, ResultadoGuardado};
use todo_almacen::puente::{Peticion, Salida};
use todo_aplicacion::Espacio;
use todo_avisos::Avisos;
use todo_dominio::enumerados::Seccion;

pub struct Datos {
    pub espacio: Espacio,
    escritor: Escritor,
    /// Último resultado de guardado (para el aviso de error).
    pub guardado: Option<ResultadoGuardado>,
    /// Hora del último guardado correcto de esta sesión (`lastSavedAt`).
    pub ultimo_guardado: Option<chrono::NaiveDateTime>,
    /// Recordatorios de Windows, que se reprograman con cada cambio.
    pub avisos: Avisos,
    /// Tarea que Hoy debe abrir porque se pulsó su aviso
    /// (`takeNotificationTaskToOpen`).
    pub tarea_pedida: Option<String>,
    /// Sincronización con Google Calendar en marcha.
    pub google: crate::google::EstadoGoogle,
}

impl Datos {
    pub fn crear(mut espacio: Espacio, ruta: std::path::PathBuf, avisos: Avisos, cx: &mut App) -> Entity<Self> {
        let (envio, recepcion) = unbounded();
        let escritor = Escritor::iniciar(ruta, move |resultado| {
            let _ = envio.unbounded_send(resultado);
        });
        let series = espacio.desglosar_series_guardadas();
        let mangas = crate::pantallas::biblioteca::colecciones::catalogo().desglosar_mangas(&mut espacio);
        if series || mangas {
            escritor.guardar(espacio.estado.clone());
        }
        avisos.programar(espacio.planes_de_aviso());
        let datos = cx.new(|_| Self { espacio, escritor, guardado: None, ultimo_guardado: None, avisos, tarea_pedida: None, google: Default::default() });
        escuchar_guardados(&datos, recepcion, cx);
        datos
    }

    /// Abre lo que pide un aviso pulsado: `todo-rust:tarea/<id>` abre Hoy
    /// con esa tarea en el editor y cualquier otro enlace solo abre Hoy.
    pub fn abrir_enlace(&mut self, enlace: &str, cx: &mut Context<Self>) {
        let tarea = enlace.strip_prefix("todo-rust:tarea/").filter(|id| self.espacio.estado.tarea(id).is_some());
        self.tarea_pedida = tarea.map(str::to_owned);
        if self.espacio.seccion() == Seccion::Hoy {
            cx.notify();
        } else {
            self.cambiar(cx, |e| e.poner_seccion(Seccion::Hoy));
        }
    }

    /// Bloquea hasta que esté guardado todo lo pendiente.
    pub fn esperar_guardado(&self) {
        self.escritor.esperar();
    }

    /// Atiende una orden del Kindle o del MCP. Si cambia datos, se guardan
    /// antes de contestar, para que el agente sepa que ya está a salvo.
    pub fn atender_puente(&mut self, peticion: Peticion, cx: &mut Context<Self>) {
        if let Some(preparada) = todo_aplicacion::puente::steam::preparar(&self.espacio, &peticion.nombre, &peticion.argumentos) {
            match preparada {
                Ok(trabajo) => self.atender_steam(trabajo, peticion, cx),
                Err(rechazo) => {
                    let _ = peticion.respuesta.send(Salida::Rechazo(rechazo.0));
                }
            }
            return;
        }
        use crate::pantallas::biblioteca::colecciones::{catalogo, CopiaPortadas};
        let colecciones = todo_aplicacion::puente::Contexto { catalogo: catalogo(), portadas: &CopiaPortadas };
        let salida = match todo_aplicacion::puente::ejecutar_con(&mut self.espacio, &peticion.nombre, &peticion.argumentos, Some(&colecciones)) {
            Ok(respuesta) => {
                if respuesta.guardar {
                    self.cambiar(cx, |_| {});
                    self.escritor.esperar();
                }
                Salida::Hecho(respuesta.cuerpo)
            }
            Err(rechazo) => Salida::Rechazo(rechazo.0),
        };
        let _ = peticion.respuesta.send(salida);
    }

    /// Aplica un cambio, lo manda guardar y redibuja.
    pub fn cambiar(&mut self, cx: &mut Context<Self>, cambio: impl FnOnce(&mut Espacio)) {
        cambio(&mut self.espacio);
        self.persistir(cx);
        self.tras_cambio_google(cx);
    }

    /// Manda guardar lo que hay, reprograma los avisos y redibuja (sin
    /// avisar a la sincronización con Google, que es quien lo usa).
    pub(crate) fn persistir(&mut self, cx: &mut Context<Self>) {
        self.escritor.guardar(self.espacio.estado.clone());
        self.avisos.programar(self.espacio.planes_de_aviso());
        cx.notify();
    }
}

fn escuchar_guardados(datos: &Entity<Datos>, mut recepcion: UnboundedReceiver<ResultadoGuardado>, cx: &mut App) {
    let datos = datos.downgrade();
    cx.spawn(async move |cx| {
        while let Some(resultado) = recepcion.next().await {
            let seguir = datos.update(cx, |d, cx| {
                if matches!(resultado, ResultadoGuardado::Guardado) {
                    d.ultimo_guardado = Some(chrono::Local::now().naive_local());
                }
                d.guardado = Some(resultado);
                cx.notify();
            });
            if seguir.is_err() {
                break;
            }
        }
    })
    .detach();
}
