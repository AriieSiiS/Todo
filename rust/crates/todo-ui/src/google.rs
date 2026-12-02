//! Google Calendar desde la interfaz: conectar, desconectar y sincronizar
//! (al abrir, cada 5 minutos, tras cada cambio y con «Sincronizar ahora»).
//! La red va en segundo plano con `todo_almacen::google`; los cambios se
//! aplican al `Espacio` con `todo_aplicacion::calendario_google`.

use std::time::Duration;

use chrono::{DateTime, Utc};
use gpui_kit::{App, AsyncApp, Context, Entity, WeakEntity};
use todo_almacen::google::{self, ErrorTraer, TareaGoogle};
use todo_aplicacion::calendario_google::{Envio, Lectura, TareaParaGoogle};
use todo_dominio::calendario::{DeltaRemoto, EventoCalendario};
use todo_dominio::fecha::FechaHora;

use crate::datos::Datos;

/// Cada cuánto se sincroniza sola.
const CADA: Duration = Duration::from_secs(5 * 60);
/// Espera tras un cambio, para juntar varios seguidos.
const TRAS_CAMBIO: Duration = Duration::from_millis(1500);

#[derive(Default)]
pub struct EstadoGoogle {
    /// Conectando con el navegador (`calendarBusy`).
    pub conectando: bool,
    pub sincronizando: bool,
    /// Llegó otra petición mientras se sincronizaba.
    otra_vez: bool,
    /// Número de la última espera tras un cambio.
    espera: u64,
}

impl EstadoGoogle {
    pub fn ocupado(&self) -> bool {
        self.conectando || self.sincronizando
    }
}

/// Id que da Google al evento subido y su fecha de modificación.
type Subido = Result<(String, Option<DateTime<Utc>>), String>;

/// Resultado de enviar lo pendiente.
struct Enviado {
    borrados: Vec<(String, Result<(), String>)>,
    eventos: Vec<(EventoCalendario, Subido)>,
    tareas: Vec<(TareaParaGoogle, Result<String, String>)>,
}

/// Al abrir la app: sincroniza si hay sesión y luego cada 5 minutos.
pub fn iniciar(datos: &Entity<Datos>, cx: &mut App) {
    let datos = datos.downgrade();
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(3)).await;
        loop {
            let hay = cx.background_executor().spawn(async { google::hay_sesion() }).await;
            if hay && datos.update(cx, |d, cx| d.sincronizar_google(cx)).is_err() {
                return;
            }
            cx.background_executor().timer(CADA).await;
        }
    })
    .detach();
}

fn traer(lectura: &Lectura) -> Result<DeltaRemoto, String> {
    match google::traer(&lectura.sync_token, lectura.desde, lectura.hasta) {
        // Si Google invalida el token, se parte de cero con la ventana completa.
        Err(ErrorTraer::TokenCaducado) => google::traer("", lectura.desde, lectura.hasta).map_err(|e| match e {
            ErrorTraer::TokenCaducado => "No se pudieron leer los eventos de Google Calendar.".to_owned(),
            ErrorTraer::Otro(texto) => texto,
        }),
        Err(ErrorTraer::Otro(texto)) => Err(texto),
        Ok(delta) => Ok(delta),
    }
}

fn enviar(envio: &Envio, tareas: Vec<TareaParaGoogle>) -> Enviado {
    let borrados = envio.borrados.iter().map(|id| (id.clone(), google::borrar_evento(id))).collect();
    let eventos = envio.eventos.iter().map(|e| (e.clone(), google::subir_evento(e))).collect();
    let tareas = tareas
        .into_iter()
        .map(|t| {
            let datos = TareaGoogle {
                id: t.id.clone(),
                titulo: t.titulo.clone(),
                descripcion: t.descripcion.clone(),
                inicio: FechaHora::local(t.inicio).instante(),
                calendario: t.calendario.clone(),
                evento: t.evento.clone(),
            };
            let resultado = google::subir_tarea(&datos);
            (t, resultado)
        })
        .collect();
    Enviado { borrados, eventos, tareas }
}

impl Datos {
    /// `syncCalendar`: primero trae los cambios de Google y después envía
    /// los de Todo; ante un conflicto gana el cambio más reciente.
    pub fn sincronizar_google(&mut self, cx: &mut Context<Self>) {
        if !self.espacio.google_activo() {
            return;
        }
        if self.google.sincronizando {
            self.google.otra_vez = true;
            return;
        }
        self.google.sincronizando = true;
        cx.notify();
        let lectura = self.espacio.google_lectura();
        cx.spawn(async move |d, cx| {
            let traido = cx.background_executor().spawn({
                let lectura = lectura.clone();
                async move { traer(&lectura) }
            });
            let (error, leido) = match traido.await {
                Ok(delta) => (enviar_tras_traer(&d, delta, &lectura, cx).await, true),
                Err(error) => (google::texto_error(&error), false),
            };
            let _ = d.update(cx, |d, cx| d.terminar_google(&error, leido, cx));
        })
        .detach();
    }

    fn terminar_google(&mut self, error: &str, leido: bool, cx: &mut Context<Self>) {
        self.espacio.google_terminar(error, leido);
        self.google.sincronizando = false;
        self.persistir(cx);
        if std::mem::take(&mut self.google.otra_vez) {
            self.sincronizar_google(cx);
        }
    }

    fn aplicar_enviado(&mut self, enviado: Enviado) -> String {
        let mut errores = Vec::new();
        for (id, resultado) in enviado.borrados {
            match resultado {
                Ok(()) => self.espacio.google_borrado_hecho(&id),
                Err(e) => errores.push(e),
            }
        }
        for (evento, resultado) in enviado.eventos {
            match resultado {
                Ok((id, actualizado)) => self.espacio.google_evento_subido(&evento, &id, actualizado),
                Err(e) => errores.push(e),
            }
        }
        for (tarea, resultado) in enviado.tareas {
            if let Err(e) = &resultado {
                errores.push(e.clone());
            }
            self.espacio.google_tarea_enviada(&tarea.id, &tarea.calendario, resultado);
        }
        errores.first().map(|e| google::texto_error(e)).unwrap_or_default()
    }

    /// Tras un cambio con algo por enviar, sincroniza al poco.
    pub(crate) fn tras_cambio_google(&mut self, cx: &mut Context<Self>) {
        if !self.espacio.google_activo() || !self.espacio.google_hay_envio() {
            return;
        }
        self.google.espera += 1;
        let numero = self.google.espera;
        cx.spawn(async move |d, cx| {
            cx.background_executor().timer(TRAS_CAMBIO).await;
            let _ = d.update(cx, |d, cx| {
                if d.google.espera == numero {
                    d.sincronizar_google(cx);
                }
            });
        })
        .detach();
    }

    /// «Conectar con Google»: abre el navegador y espera la autorización.
    pub fn conectar_google(&mut self, id: &str, secreto: &str, cx: &mut Context<Self>) {
        if self.google.ocupado() {
            return;
        }
        self.espacio.google_poner_cliente(id, secreto);
        let (escucha, url) = match google::preparar_conexion(id.trim(), secreto.trim()) {
            Ok(preparada) => preparada,
            Err(error) => {
                self.espacio.google_resultado_conexion(Err(error));
                self.persistir(cx);
                return;
            }
        };
        cx.open_url(&url);
        self.google.conectando = true;
        self.persistir(cx);
        cx.spawn(async move |d, cx| {
            let resultado = cx.background_executor().spawn(async move { google::esperar_conexion(escucha) }).await;
            let _ = d.update(cx, |d, cx| {
                let bien = resultado.is_ok();
                d.espacio.google_resultado_conexion(resultado.map(|c| (c.correo, c.calendarios)));
                d.google.conectando = false;
                d.persistir(cx);
                if bien {
                    d.sincronizar_google(cx);
                }
            });
        })
        .detach();
    }

    /// `disconnectCalendar`.
    pub fn desconectar_google(&mut self, cx: &mut Context<Self>) {
        if self.google.ocupado() {
            return;
        }
        google::borrar_sesion();
        self.espacio.google_desconectar();
        self.persistir(cx);
    }
}

/// Aplica lo traído, envía lo pendiente y devuelve el primer error.
async fn enviar_tras_traer(d: &WeakEntity<Datos>, delta: DeltaRemoto, lectura: &Lectura, cx: &mut AsyncApp) -> String {
    let pendiente = d.update(cx, |d, cx| {
        d.espacio.google_aplicar(&delta, lectura);
        d.persistir(cx);
        let tareas: Vec<TareaParaGoogle> = d.espacio.google_tareas_pendientes().iter().filter_map(|id| d.espacio.google_tarea(id)).collect();
        (d.espacio.google_envio(), tareas)
    });
    let Ok((envio, tareas)) = pendiente else { return String::new() };
    let enviado = cx.background_executor().spawn(async move { enviar(&envio, tareas) }).await;
    d.update(cx, |d, _| d.aplicar_enviado(enviado)).unwrap_or_default()
}
