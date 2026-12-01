//! Aviso flotante de Wrapped listo (`AvisoWrapped` y `_TarjetaAviso`):
//! cada 20 minutos mira si toca publicar alguno, lo anuncia abajo a la
//! derecha y, una sola vez, con un aviso de Windows.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use gpui_kit::{
    div, linear_color_stop, linear_gradient, point, prelude::*, px, AppContext, BoxShadow, Context, Div, Entity, Render, Subscription, Task, Window,
};
use todo_aplicacion::wrapped::modelo::listos;
use todo_aplicacion::wrapped::obras::terminado_en;
use todo_aplicacion::wrapped::{es_del_tipo, hay_datos, EstadoWrapped, Tipo};
use todo_ui_kit::boton;

use super::lienzo::{blanco, color, Curva, Lienzo};
use super::pantalla::{leer_ajustes, EventoWrapped, PantallaWrapped};
use super::piezas::portada;
use crate::datos::Datos;

const ESTADO: &str = "estado.json";
/// Id del aviso de Windows (el mismo que en Flutter).
const ID_AVISO: u32 = 920_031;
const ENTRADA: f32 = 0.4;

pub struct AvisoWrapped {
    datos: Entity<Datos>,
    listos: Vec<(Tipo, i32)>,
    descartados: HashSet<(Tipo, i32)>,
    /// El que se ve y desde cuándo (para la entrada animada).
    mostrado: Option<((Tipo, i32), Instant)>,
    abierto: Option<(Entity<PantallaWrapped>, Subscription)>,
    _comprobar: Task<()>,
}

impl AvisoWrapped {
    pub fn new(datos: Entity<Datos>, cx: &mut Context<Self>) -> Self {
        // Se espera a que la app termine de arrancar.
        let comprobar = cx.spawn(async move |a, cx| {
            cx.background_executor().timer(Duration::from_secs(6)).await;
            loop {
                if a.update(cx, |a, cx| a.comprobar(cx)).is_err() {
                    return;
                }
                cx.background_executor().timer(Duration::from_secs(20 * 60)).await;
            }
        });
        AvisoWrapped { datos, listos: Vec::new(), descartados: HashSet::new(), mostrado: None, abierto: None, _comprobar: comprobar }
    }

    fn comprobar(&mut self, cx: &mut Context<Self>) {
        let datos = self.datos.read(cx);
        let ahora = datos.espacio.ahora();
        let biblioteca = &datos.espacio.estado.biblioteca;
        let ajustes = leer_ajustes();
        let mut estado = todo_almacen::wrapped::leer_archivo(ESTADO).map(|v| EstadoWrapped::desde_json(&v)).unwrap_or_default();
        let lista = listos(ahora, &ajustes, &estado, |tipo, anio| hay_datos(tipo, anio, biblioteca));
        // Un solo aviso de Windows aunque se publiquen varios a la vez.
        let nuevos: Vec<(Tipo, i32)> = lista.iter().copied().filter(|&(t, a)| !estado.avisado(t, a)).collect();
        if !nuevos.is_empty() {
            for &(t, a) in &nuevos {
                estado.marcar_avisado(t, a, ahora);
            }
            let (titulo, cuerpo) = textos_aviso(&nuevos);
            // Con datos de prueba avisa la app de Flutter, que sigue al mando.
            if todo_almacen::rutas::usa_datos_reales() {
                let _ = datos.avisos.avisar(ID_AVISO, &titulo, &cuerpo);
            }
            let _ = todo_almacen::wrapped::escribir(ESTADO, &estado.json());
        }
        self.listos = lista;
        cx.notify();
    }

    fn visible(&self) -> Option<(Tipo, i32)> {
        self.listos.iter().copied().find(|w| !self.descartados.contains(w))
    }

    fn ver(&mut self, (tipo, anio): (Tipo, i32), window: &mut Window, cx: &mut Context<Self>) {
        let datos = self.datos.clone();
        let pantalla = cx.new(|cx| PantallaWrapped::new((tipo, anio), datos, crate::pantallas::catalogo_colecciones(), window, cx));
        let sub = cx.subscribe(&pantalla, |a, _, e: &EventoWrapped, cx| match e {
            EventoWrapped::Cerrar => {
                a.abierto = None;
                a.comprobar(cx);
            }
        });
        self.abierto = Some((pantalla, sub));
        cx.notify();
    }

    fn luego(&mut self, w: (Tipo, i32), cx: &mut Context<Self>) {
        self.descartados.insert(w);
        cx.notify();
    }
}

fn textos_aviso(nuevos: &[(Tipo, i32)]) -> (String, String) {
    let mut anios: Vec<String> = Vec::new();
    for (_, a) in nuevos {
        if !anios.contains(&a.to_string()) {
            anios.push(a.to_string());
        }
    }
    let anios = anios.join(" y ");
    let titulo = if nuevos.len() == 1 { format!("✨ Tu Wrapped {anios} ya está listo") } else { format!("✨ Tus Wrapped de {anios} ya están listos") };
    let nombres: Vec<&str> = nuevos.iter().map(|(t, _)| t.nombre()).collect();
    let cuerpo = format!("{}: ábrelos en Todo para verlos con música y descargar el vídeo.", nombres.join(", "));
    (titulo, cuerpo)
}

impl Render for AvisoWrapped {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let raiz = div().absolute().right(px(28.0)).bottom(px(28.0));
        let abierto = self.abierto.as_ref().map(|(p, _)| p.clone());
        let Some(w) = self.visible().filter(|_| abierto.is_none()) else {
            self.mostrado = None;
            return raiz.children(abierto);
        };
        let desde = match self.mostrado {
            Some((m, desde)) if m == w => desde,
            _ => {
                let ahora = Instant::now();
                self.mostrado = Some((w, ahora));
                ahora
            }
        };
        let x = (desde.elapsed().as_secs_f32() / ENTRADA).min(1.0);
        if x < 1.0 {
            window.request_animation_frame();
        }
        let tarjeta = tarjeta(self, w, cx);
        let v = Curva::SalidaAtras.aplicar(x);
        raiz.child(div().relative().top(px(40.0 * (1.0 - v))).opacity(x.min(1.0)).child(tarjeta))
    }
}

/// `_TarjetaAviso`: portadas, «Tu Wrapped está listo» y los dos botones.
fn tarjeta(a: &AvisoWrapped, w: (Tipo, i32), cx: &mut Context<AvisoWrapped>) -> Div {
    let l = Lienzo { k: 1.0, t: 1.0 };
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(l.texto("TU WRAPPED ESTÁ LISTO", 9.5).peso(800).espaciado(2.6).color(blanco(0.7)))
        .child(l.alto(3.0))
        .child(l.titular(format!("{} · {}", w.0.titulo(), w.1), 21.0).espaciado(-0.6).alto(1.05))
        .child(l.alto(8.0))
        .child(botones(w, cx));
    div()
        .w(px(360.0))
        .rounded(px(22.0))
        .bg(linear_gradient(135.0, linear_color_stop(color(0xFF4C_1D95), 0.0), linear_color_stop(color(0xFFBE_185D), 1.0)))
        .shadow(vec![BoxShadow {
            color: color(0x6600_0000).into(),
            offset: point(px(0.0), px(14.0)),
            blur_radius: px(30.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .occlude()
        .pt(px(14.0))
        .pr(px(10.0))
        .pb(px(12.0))
        .pl(px(16.0))
        .flex()
        .items_center()
        .child(portadas(a, w, &l, cx))
        .child(l.ancho(12.0))
        .child(textos)
}

/// Hasta tres portadas de las últimas terminadas, escalonadas.
fn portadas(a: &AvisoWrapped, (tipo, anio): (Tipo, i32), l: &Lienzo, cx: &Context<AvisoWrapped>) -> Div {
    let biblioteca = &a.datos.read(cx).espacio.estado.biblioteca;
    let mut obras: Vec<_> =
        biblioteca.iter().filter(|e| es_del_tipo(tipo, e) && terminado_en(e, anio) && e.portada.as_deref().is_some_and(|p| !p.trim().is_empty())).collect();
    obras.sort_by_key(|e| std::cmp::Reverse(e.completado.as_ref().map(|c| c.en_local())));
    obras.truncate(3);
    let capas = obras.iter().rev().enumerate().map(|(i, o)| {
        let i = i as f32;
        div().absolute().left(px(i * 14.0)).top(px(i * 3.0)).child(portada(l, o.portada.as_deref(), &o.titulo, (46.0, 69.0), 3.0))
    });
    div().relative().w(px(74.0)).h(px(76.0)).flex_none().children(capas)
}

/// «Verlo ahora» (blanco, compacto) y «Más tarde».
fn botones(w: (Tipo, i32), cx: &mut Context<AvisoWrapped>) -> Div {
    let ver = div()
        .id("wrapped-verlo")
        .h(px(32.0))
        .px(px(24.0))
        .rounded_full()
        .bg(color(0xFFFF_FFFF))
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(|s| s.bg(color(0xFFEB_EBEB)))
        .child(boton::etiqueta("Verlo ahora", color(0xFF00_0000)))
        .on_click(cx.listener(move |a, _, window, cx| a.ver(w, window, cx)));
    let luego = div()
        .id("wrapped-luego")
        .h(px(32.0))
        .px(px(12.0))
        .rounded_full()
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(|s| s.bg(blanco(0.08)))
        .child(boton::etiqueta("Más tarde", blanco(0.7)))
        .on_click(cx.listener(move |a, _, _, cx| a.luego(w, cx)));
    div().flex().items_center().child(ver).child(div().w(px(6.0))).child(luego)
}
