//! Órdenes de Steam del puente (MCP): van a la red, así que se atienden en
//! segundo plano y la interfaz no se para mientras Steam contesta.

use gpui_kit::{App, Context, Entity};
use serde_json::{json, Value};
use todo_almacen::puente::{Peticion, Salida};
use todo_almacen::steam_red;
use todo_aplicacion::puente::steam::{Enlace, Steam};

use crate::datos::Datos;

type Respuesta = std::sync::mpsc::Sender<Salida>;

fn salida(resultado: Result<Value, String>) -> Salida {
    resultado.map_or_else(Salida::Rechazo, Salida::Hecho)
}

/// Hace el trabajo fuera de la interfaz y contesta al terminar.
fn en_segundo_plano(respuesta: Respuesta, trabajo: impl FnOnce() -> Result<Value, String> + Send + 'static, cx: &mut Context<Datos>) {
    cx.background_executor()
        .spawn(async move {
            let _ = respuesta.send(salida(trabajo()));
        })
        .detach();
}

/// Al abrir: los juegos enlazados con Steam solo en la conexión (como los
/// dejaba Flutter) reciben el enlace a la tienda, para que se vean sus logros.
pub fn completar_enlaces(datos: &Entity<Datos>, cx: &mut App) {
    let datos = datos.downgrade();
    cx.spawn(async move |cx| {
        let enlaces = cx.background_executor().spawn(async { steam_red::enlaces_guardados() }).await;
        let Ok(enlaces) = enlaces else { return };
        let _ = datos.update(cx, |d, cx| {
            if d.espacio.completar_enlaces_steam(&enlaces) > 0 {
                d.persistir(cx);
            }
        });
    })
    .detach();
}

impl Datos {
    pub(crate) fn atender_steam(&mut self, trabajo: Steam, peticion: Peticion, cx: &mut Context<Self>) {
        let Peticion { nombre, argumentos, respuesta } = peticion;
        match trabajo {
            Steam::Repetida(cuerpo) => {
                let _ = respuesta.send(Salida::Hecho(cuerpo));
            }
            Steam::Consulta => en_segundo_plano(respuesta, move || steam_red::agente::consulta(&nombre, &argumentos), cx),
            Steam::Vinculo { ficha } => en_segundo_plano(respuesta, move || steam_red::vinculo(&ficha).map(|v| json!({"link": v, "source": "app"})), cx),
            Steam::Enlazar(enlace) => enlazar(enlace, respuesta, cx),
        }
    }
}

/// Enlaza en segundo plano y, si sale bien, guarda el recibo.
fn enlazar(enlace: Enlace, respuesta: Respuesta, cx: &mut Context<Datos>) {
    let (ficha, app, titulo, version) = (enlace.ficha.clone(), enlace.app, enlace.titulo.clone(), enlace.version.clone());
    cx.spawn(async move |datos, cx| {
        let vinculo = cx
            .background_executor()
            .spawn(async move {
                steam_red::enlazar(&ficha, app, &titulo, Some(&version))?;
                steam_red::vinculo(&ficha)
            })
            .await;
        let resultado = match vinculo {
            Ok(vinculo) => datos
                .update(cx, |d, cx| {
                    let hecha = enlace.terminar(&mut d.espacio, vinculo);
                    d.cambiar(cx, |_| {});
                    d.esperar_guardado();
                    hecha.cuerpo
                })
                .map_err(|_| "Todo se está cerrando.".to_owned()),
            Err(error) => Err(error),
        };
        let _ = respuesta.send(salida(resultado));
    })
    .detach();
}
