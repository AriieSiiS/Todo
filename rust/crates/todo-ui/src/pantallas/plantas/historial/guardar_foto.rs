//! «Guardar foto»: la fecha y la nota de una foto nueva del historial.

use super::*;

/// «Guardar foto del ejemplar» (`_savePlantHistoryPhoto`): la foto, su
/// fecha (hoy por defecto) y las observaciones.
pub struct GuardarFoto {
    datos: Entity<Datos>,
    planta: String,
    nueva: Nueva,
    dia: NaiveDate,
    notas: Entity<Campo>,
    selector: Option<Entity<SelectorFecha>>,
    ocupado: bool,
    error: Option<String>,
}

impl EventEmitter<Cerrar> for GuardarFoto {}

impl GuardarFoto {
    pub(super) fn new(datos: Entity<Datos>, planta: String, nueva: Nueva, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tema = Tema::actual(cx);
        let notas = cx.new(|cx| {
            Campo::new("", Estilo::campo(&tema), window, cx).lineas(1, Some(3)).etiqueta("Observaciones").pista("Hojas nuevas, trasplante, cambios…")
        });
        cx.subscribe(&notas, |_, _, _: &EventoCampo, cx| cx.notify()).detach();
        let dia = chrono::Local::now().date_naive();
        Self { datos, planta, nueva, dia, notas, selector: None, ocupado: false, error: None }
    }

    pub(super) fn abrir_fecha(&mut self, cx: &mut Context<Self>) {
        let hoy = chrono::Local::now().date_naive();
        let primera = NaiveDate::from_ymd_opt(2000, 1, 1).unwrap_or(hoy);
        let selector = cx.new(|cx| SelectorFecha::new(self.dia.clamp(primera, hoy), primera, hoy, hoy, cx));
        cx.subscribe(&selector, |g, _, evento: &EventoFecha, cx| {
            if let EventoFecha::Elegida(dia) = evento {
                g.dia = *dia;
            }
            g.selector = None;
            cx.notify();
        })
        .detach();
        self.selector = Some(selector);
        cx.notify();
    }

    /// Copia la foto en segundo plano y la añade al historial.
    pub(super) fn guardar(&mut self, cx: &mut Context<Self>) {
        if self.ocupado {
            return;
        }
        self.ocupado = true;
        self.error = None;
        cx.notify();
        let (planta, foto, bytes) = (self.planta.clone(), id_foto(), self.nueva.bytes.clone());
        let clave = format!("{planta}-{foto}");
        cx.spawn(async move |guardar, cx| {
            let copia = cx.background_executor().spawn(async move { imagenes::importar(SECCION, &clave, &bytes) }).await;
            let _ = guardar.update(cx, |g, cx| match copia {
                Ok(c) => {
                    let notas = g.notas.read(cx).texto().to_owned();
                    let nueva = foto_nueva(foto, g.dia, &notas, (c.imagen, c.miniatura, c.sha));
                    g.datos.update(cx, |d, cx| d.cambiar(cx, |e| e.anadir_foto_planta(&planta, nueva)));
                    g.ocupado = false;
                    cx.emit(Cerrar);
                }
                Err(error) => {
                    g.ocupado = false;
                    g.error = Some(format!("No se pudo guardar la foto: {error}"));
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

impl Render for GuardarFoto {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::actual(cx);
        let apagado = if self.ocupado { 0.38 } else { 1.0 };
        let fecha = boton::texto_con_icono("foto-fecha", i::CALENDAR_TODAY_OUTLINED, fecha_corta(self.dia.and_time(chrono::NaiveTime::MIN)), &tema)
            .opacity(apagado)
            .on_click(cx.listener(|g, _, _, cx| {
                if !g.ocupado {
                    g.abrir_fecha(cx);
                }
            }));
        let error = self.error.clone().map(|e| Texto::cuerpo(e, todo_ui_kit::tema::argb(0xFFF4_4336)));
        let contenido = div()
            .w(px(480.0))
            .flex()
            .flex_col()
            .items_center()
            .child(div().w_full().h(px(180.0)).child(self.nueva.dibujar(&tema)))
            .child(fecha)
            .child(div().w_full().child(marco::con_etiqueta(&tema, &self.notas, None, window, cx)))
            .children(error);
        let yo = cx.weak_entity();
        let cerrar: Accion = Rc::new(move |_, cx: &mut App| {
            let _ = yo.update(cx, |g, cx| {
                if !g.ocupado {
                    cx.emit(Cerrar);
                }
            });
        });
        let no = cerrar.clone();
        let cancelar = boton::texto("foto-cancelar", "Cancelar", &tema).opacity(apagado).on_click(move |_, w, cx| no(w, cx));
        let texto = if self.ocupado { "Guardando…" } else { "Guardar foto" };
        let guardar = boton::relleno_de_color("foto-guardar", texto, tema.acento, boton::tinta_relleno(&tema))
            .opacity(apagado)
            .on_click(cx.listener(|g, _, _, cx| g.guardar(cx)));
        let dialogo =
            Dialogo::new("Guardar foto del ejemplar", contenido, move |w, cx| cerrar(w, cx)).accion(cancelar).accion(guardar).prioridad(PRIORIDAD_DIALOGO);
        div().child(dialogo).children(self.selector.clone())
    }
}
