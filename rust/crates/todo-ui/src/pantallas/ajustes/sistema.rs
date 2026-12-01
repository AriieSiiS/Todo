//! «Copias de seguridad», «Estado del sistema» y «Consejos y atajos».

use chrono::{DateTime, Local};
use gpui_kit::{div, prelude::*, px, AnyElement, App, Context, Window};
use todo_almacen::sistema::{self as externo, ResumenCopias};
use todo_aplicacion::ajustes::Aviso;
use todo_ui_kit::dialogo::{self, Dialogo};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::superficie::borde_de_color;
use todo_ui_kit::tema::argb;
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{boton, iconos as i, Tema};

use super::tarjeta::{consejo, estado as fila_estado};
use super::PantallaAjustes;
use crate::pantallas::miniaturas::comun::girando;

/// Lo que se enseña de las copias, ya interpretado.
struct Situacion {
    en_curso: bool,
    error: Option<String>,
    /// Fecha, archivos y tamaño de la última copia.
    ultima: Option<(String, u64, u64)>,
}

fn fecha_copia(texto: &str) -> String {
    DateTime::parse_from_rfc3339(texto).map(|f| f.with_timezone(&Local).format("%d/%m/%Y a las %H:%M").to_string()).unwrap_or_default()
}

/// Una copia «en curso» de hace más de 30 minutos es un error, como en Dart.
fn situacion(resumen: &ResumenCopias) -> Situacion {
    let mut error = resumen.error.clone();
    let mut en_curso = false;
    if let Some(desde) = &resumen.en_curso_desde {
        let reciente = DateTime::parse_from_rfc3339(desde).is_ok_and(|d| Local::now().signed_duration_since(d) < chrono::Duration::minutes(30));
        if reciente {
            en_curso = true;
        } else {
            error = Some("La última copia no terminó correctamente.".into());
        }
    }
    Situacion { en_curso, error, ultima: resumen.ultima.as_ref().map(|c| (fecha_copia(&c.creada), c.archivos, c.bytes)) }
}

fn tamano(bytes: u64) -> String {
    let mut valor = bytes as f64;
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    for unidad in ["KB", "MB"] {
        valor /= 1024.0;
        if valor < 1024.0 {
            return format!("{valor:.1} {unidad}");
        }
    }
    format!("{:.1} GB", valor / 1024.0)
}

/// Icono, título y detalle del panel según la situación de las copias.
fn textos_copias(s: &Situacion, destino: &str) -> (char, &'static str, String) {
    let icono = if s.error.is_some() {
        i::WARNING_AMBER_ROUNDED
    } else if s.ultima.is_none() {
        i::CLOUD_OFF_OUTLINED
    } else {
        i::VERIFIED_OUTLINED
    };
    let titulo = if s.en_curso {
        "Copia en curso"
    } else if s.error.is_some() {
        "La última copia necesita atención"
    } else if s.ultima.is_none() {
        "Todavía no hay una copia completa"
    } else {
        "Última copia verificada"
    };
    let detalle = match (&s.error, &s.ultima) {
        (Some(e), _) => e.clone(),
        (None, None) => format!("Se guardará en {destino}"),
        (None, Some((fecha, archivos, bytes))) => format!("{fecha} · {archivos} archivos · {}", tamano(*bytes)),
    };
    (icono, titulo, detalle)
}

/// `_BackupStatusPanel`.
fn panel_copias(resumen: Option<&ResumenCopias>, tema: &Tema) -> AnyElement {
    let destino = externo::carpeta_copias().display().to_string();
    let s = resumen.map(situacion);
    let hay_error = s.as_ref().is_some_and(|s| s.error.is_some());
    let color = if hay_error { argb(0xFF9D_5D3A) } else { argb(0xFF5E_6B50) };
    let (fondo, linea) = if hay_error { (argb(0xFFFF_F3EA), argb(0xFFE8_C7AF)) } else { (argb(0xFFF5_F8F0), argb(0xFFD9_E4CC)) };
    let (icono, titulo, detalle) = match &s {
        None => (girando(22.0, 2.0, tema.acento).into_any_element(), "Consultando las copias…", destino),
        Some(s) => {
            let (icono, titulo, detalle) = textos_copias(s, &destino);
            (Icono::new(icono, color).tam(23.0).into_any_element(), titulo, detalle)
        }
    };
    let textos = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(Texto::new(titulo, color).peso(700))
        .child(div().h(px(4.0)))
        .child(Texto::new(detalle, if hay_error { color } else { tema.texto_suave }).tam(13.0).alto(1.35));
    div()
        .relative()
        .w_full()
        .p(px(15.0)) // 14 + 1 del borde, como el Container de Flutter
        .flex()
        .items_start()
        .bg(fondo)
        .rounded(px(16.0))
        .child(borde_de_color(linea, 16.0))
        .child(icono)
        .child(div().w(px(12.0)))
        .child(textos)
        .into_any_element()
}

/// Confirmación de «Crear copia ahora».
pub fn dialogo_copia(tema: &Tema, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let texto =
        "Todo guardará los cambios pendientes, se cerrará y creará una copia completa verificada. La aplicación volverá a abrirse en Ajustes cuando termine.";
    let yo = cx.weak_entity();
    let cerrar = move |_: &mut Window, cx: &mut App| {
        let _ = yo.update(cx, |p, cx| p.cerrar_copia(cx));
    };
    let cancelar = boton::texto("cancelar-copia", "Cancelar", tema).on_click(cx.listener(|p, _, _, cx| p.cerrar_copia(cx)));
    let aceptar =
        boton::relleno_con_icono("cerrar-y-copiar", i::BACKUP_OUTLINED, "Cerrar y crear copia", tema).on_click(cx.listener(|p, _, _, cx| p.crear_copia(cx)));
    Dialogo::new("Crear copia de seguridad", dialogo::texto(texto, tema), cerrar).accion(cancelar).accion(aceptar).into_any_element()
}

pub fn copias(p: &PantallaAjustes, tema: &Tema, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let rotulo = if p.preparando_copia { "Preparando…" } else { "Crear copia ahora" };
    let crear = boton::relleno_con_icono("crear-copia", i::ADD_TO_DRIVE_OUTLINED, rotulo, tema).on_click(cx.listener(|p, _, _, cx| p.pedir_copia(cx)));
    let abrir = boton::contorno_con_icono("abrir-copias", i::FOLDER_OPEN_OUTLINED, "Abrir carpeta", tema).on_click(cx.listener(|p, _, _, cx| {
        let carpeta = externo::carpeta_copias();
        if carpeta.is_dir() {
            cx.open_with_system(&carpeta);
        } else {
            p.avisar("No se pudo abrir la carpeta: no existe todavía.", cx);
        }
    }));
    div()
        .flex()
        .flex_col()
        .child(panel_copias(p.copias.as_ref(), tema))
        .child(div().h(px(16.0)))
        .child(div().flex().flex_wrap().gap(px(10.0)).child(crear).child(abrir))
        .into_any_element()
}

/// `_backupStatusSubtitle`.
fn subtitulo_copia(resumen: Option<&ResumenCopias>) -> String {
    let Some(s) = resumen.map(situacion) else {
        return "Consultando…".into();
    };
    if s.en_curso {
        return "Copia en curso".into();
    }
    if s.error.is_some() {
        return "Necesita atención".into();
    }
    s.ultima.map_or_else(|| "Todavía no creada".into(), |(fecha, _, _)| fecha)
}

pub fn estado(p: &PantallaAjustes, tema: &Tema, cx: &mut Context<PantallaAjustes>) -> AnyElement {
    let datos = p.datos.read(cx);
    let e = &datos.espacio;
    let guardado = datos.ultimo_guardado.map_or_else(|| "Guardado automático activo".to_owned(), |h| format!("Último guardado: {}", h.format("%H:%M")));
    let copia_bien = p.copias.as_ref().is_some_and(|r| {
        let s = situacion(r);
        s.ultima.is_some() && s.error.is_none()
    });
    let avisos = e.aviso_activo(Aviso::Activados);
    div()
        .flex()
        .flex_col()
        .child(fila_estado(i::SAVE_OUTLINED, "Guardado local", guardado, true, tema))
        .child(fila_estado(i::INVENTORY_2_OUTLINED, "Contenido cargado", format!("{} elementos en la app", e.contenido_cargado()), true, tema))
        .child(fila_estado(i::BACKUP_OUTLINED, "Copia completa", subtitulo_copia(p.copias.as_ref()), copia_bien, tema))
        .child(fila_estado(i::NOTIFICATIONS_NONE_ROUNDED, "Avisos del sistema", e.texto_avisos(), avisos, tema))
        .into_any_element()
}

pub fn consejos(tema: &Tema) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .child(consejo(i::KEYBOARD_ROUNDED, "Ctrl + Mayús + N abre una nota desde cualquier sección.", tema))
        .child(consejo(i::BOLT_ROUNDED, "Ctrl + Alt + N abre la nota rápida desde cualquier programa de Windows.", tema))
        .child(consejo(i::PICTURE_IN_PICTURE_ALT_ROUNDED, "El botón de modo mini, junto al nombre de Todo, deja Hoy a un lado de la pantalla.", tema))
        .child(consejo(i::OPEN_WITH_ROUNDED, "Arrastra las tareas de Hoy para cambiar su orden.", tema))
        .child(consejo(i::MOUSE_OUTLINED, "En Biblioteca, usa el clic derecho para editar o completar rápidamente.", tema))
        .into_any_element()
}
