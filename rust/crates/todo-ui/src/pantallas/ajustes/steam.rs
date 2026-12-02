//! Acciones de la tarjeta «Steam» (`SteamSettingsPanel`): guardar y
//! comprobar la conexión, desconectar y ver los juegos. Lo que habla con
//! Steam o con el almacenamiento seguro va en segundo plano.

use gpui_kit::{AppContext, Context, Entity, Window};
use todo_almacen::steam_red;
use todo_ui_kit::campo::{Campo, Estilo, EventoCampo};
use todo_ui_kit::Tema;

use super::deseados_steam::DeseadosSteam;
use super::juegos_steam::{Cerrar, JuegosSteam};
use super::PantallaAjustes;

/// Lo que enseña la tarjeta.
pub struct EstadoSteam {
    pub configurado: bool,
    /// Leyendo, comprobando o desconectando (`_busy`).
    pub ocupado: bool,
    pub mensaje: String,
    /// Perfil leído al abrir Ajustes, para rellenar el campo.
    perfil: Option<String>,
    /// Perfil y clave; se crean al dibujar la tarjeta (hace falta la ventana).
    pub campos: Option<(Entity<Campo>, Entity<Campo>)>,
    pub juegos: Option<Entity<JuegosSteam>>,
    pub deseados: Option<Entity<DeseadosSteam>>,
}

impl Default for EstadoSteam {
    fn default() -> Self {
        Self { configurado: false, ocupado: true, mensaje: String::new(), perfil: None, campos: None, juegos: None, deseados: None }
    }
}

const GUARDADA: &str = "Conexión guardada. Comprueba el acceso a Steam cuando quieras.";

impl PantallaAjustes {
    pub(super) fn cargar_steam(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |p, cx| {
            let perfil = cx.background_executor().spawn(async { steam_red::perfil() }).await;
            let _ = p.update(cx, |p, cx| {
                let s = &mut p.steam;
                s.ocupado = false;
                match perfil {
                    Ok(perfil) => {
                        s.configurado = perfil.is_some();
                        s.mensaje = if s.configurado { GUARDADA.to_owned() } else { String::new() };
                        if let (Some((campo, _)), Some(texto)) = (&s.campos, &perfil) {
                            campo.update(cx, |c, cx| c.poner_texto(texto.clone(), cx));
                        }
                        s.perfil = perfil;
                    }
                    Err(error) => s.mensaje = error,
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Crea los campos la primera vez que se dibuja la tarjeta abierta.
    pub(super) fn preparar_steam(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.steam.campos.is_some() {
            return;
        }
        let estilo = Estilo::campo(&Tema::actual(cx));
        let inicial = self.steam.perfil.clone().unwrap_or_default();
        let perfil = cx.new(|cx| {
            Campo::new(inicial, estilo, window, cx).lineas(1, Some(1)).etiqueta("SteamID o enlace del perfil").pista("https://steamcommunity.com/profiles/…")
        });
        let clave = cx.new(|cx| Campo::new("", estilo, window, cx).lineas(1, Some(1)).oculto().etiqueta("Clave de la API de Steam"));
        for campo in [&perfil, &clave] {
            cx.subscribe(campo, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        }
        self.steam.campos = Some((perfil, clave));
    }

    fn textos_steam(&self, cx: &Context<Self>) -> Option<(String, String)> {
        let (perfil, clave) = self.steam.campos.as_ref()?;
        Some((perfil.read(cx).texto().to_owned(), clave.read(cx).texto().to_owned()))
    }

    pub(super) fn guardar_steam(&mut self, cx: &mut Context<Self>) {
        let Some((perfil, clave)) = self.textos_steam(cx).filter(|_| !self.steam.ocupado) else { return };
        self.steam.ocupado = true;
        self.steam.mensaje = "Comprobando el acceso a Steam…".to_owned();
        cx.notify();
        cx.spawn(async move |p, cx| {
            let resultado = cx.background_executor().spawn(async move { steam_red::conectar(&perfil, &clave) }).await;
            let _ = p.update(cx, |p, cx| {
                p.steam.ocupado = false;
                match resultado {
                    Ok(juegos) => {
                        if let Some((_, clave)) = &p.steam.campos {
                            clave.update(cx, |c, cx| c.poner_texto("", cx));
                        }
                        p.steam.configurado = true;
                        p.steam.mensaje = format!("Conexión comprobada y guardada: {} juegos accesibles.", juegos.len());
                    }
                    Err(error) => p.steam.mensaje = error,
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn desconectar_steam(&mut self, cx: &mut Context<Self>) {
        if self.steam.ocupado {
            return;
        }
        self.steam.ocupado = true;
        cx.notify();
        cx.spawn(async move |p, cx| {
            let resultado = cx.background_executor().spawn(async { steam_red::desconectar() }).await;
            let _ = p.update(cx, |p, cx| {
                p.steam.ocupado = false;
                match resultado {
                    Ok(()) => {
                        if let Some((perfil, clave)) = &p.steam.campos {
                            perfil.update(cx, |c, cx| c.poner_texto("", cx));
                            clave.update(cx, |c, cx| c.poner_texto("", cx));
                        }
                        p.steam.configurado = false;
                        p.steam.mensaje = "Conexión eliminada de este PC.".to_owned();
                    }
                    Err(error) => p.steam.mensaje = error,
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn ver_juegos_steam(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.steam.ocupado {
            return;
        }
        let juegos = cx.new(|cx| JuegosSteam::new(window, cx));
        cx.subscribe(&juegos, |p, _, _: &Cerrar, cx| {
            p.steam.juegos = None;
            cx.notify();
        })
        .detach();
        self.steam.juegos = Some(juegos);
        cx.notify();
    }

    pub(super) fn limpiar_deseados(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.steam.ocupado {
            return;
        }
        let deseados = cx.new(|cx| DeseadosSteam::new(window, cx));
        cx.subscribe(&deseados, |p, _, _: &Cerrar, cx| {
            p.steam.deseados = None;
            cx.notify();
        })
        .detach();
        self.steam.deseados = Some(deseados);
        cx.notify();
    }
}
