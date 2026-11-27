//! Piezas que comparten la lista y la ficha de Miniaturas: colores, muestras
//! de pintura, el chip de estado, el anillo de avance, la barra de figuras,
//! los botones de cristal y las imágenes de la carpeta `miniatures`.

use gpui_kit::{canvas, div, img, point, prelude::*, px, AnyElement, Bounds, BoxShadow, Div, ObjectFit, PathBuilder, Pixels, Rgba, SharedString, Stateful};
use todo_almacen::rutas::archivo_de;
use todo_dominio::miniaturas::{CajaMiniaturas, EstadoMiniatura};
use todo_ui_kit::icono::Icono;
use todo_ui_kit::tema::{argb, con_alfa, hsla};
use todo_ui_kit::texto::Texto;
use todo_ui_kit::{iconos as i, Tema};

pub const SECCION: &str = "miniatures";
pub const ESCENARIO_CLARO: Rgba = argb(0xFF3A_2F25);
pub const ESCENARIO_OSCURO: Rgba = argb(0xFF12_1010);
pub const ORO: Rgba = argb(0xFFE2_B85C);
pub const VERDE: Rgba = argb(0xFF4F_9A6A);
/// Tinta oscura sobre el oro.
pub const TINTA_ORO: Rgba = argb(0xFF1C_1712);
pub const BLANCO: Rgba = argb(0xFFFF_FFFF);
pub const NEGRO: Rgba = argb(0xFF00_0000);

pub const TIPOS_PINTURA: [&str; 7] = ["Imprimación", "Base", "Lavado", "Capa", "Contraste", "Técnica", "Barniz"];

/// Zonas de pintura del modelo, en el orden en que se muestran.
pub const ZONAS: [(&str, &str); 14] = [
    ("armadura", "Armadura"),
    ("capa", "Capa y faldón"),
    ("penacho", "Penacho"),
    ("traje", "Mangas y juntas"),
    ("empunadura", "Empuñaduras y metal oscuro"),
    ("hoja", "Hoja de la espada"),
    ("energia", "Energía de la hoja"),
    ("cordones", "Cordones"),
    ("gemas", "Gemas"),
    ("ojos", "Ojos"),
    ("escudo", "Escudo"),
    ("estandarte", "Estandarte"),
    ("peana", "Peana"),
    ("borde", "Borde de la peana"),
];

const METALICAS: [&str; 7] =
    ["Retributor Armour", "Retributor Armour (spray)", "Auric Armour Gold", "Liberator Gold", "Stormhost Silver", "Leadbelcher", "Ironbreaker"];

pub fn pintura_metalica(nombre: &str) -> bool {
    METALICAS.contains(&nombre)
}

/// `#RRGGBB` (con o sin `*` de metal); si no se entiende, gris.
pub fn color_hex(valor: &str) -> Rgba {
    let limpio = valor.replace(['*', '#'], "");
    let limpio = limpio.trim();
    match u32::from_str_radix(limpio, 16) {
        Ok(n) if limpio.len() == 6 => argb(0xFF00_0000 | n),
        _ => argb(0xFF8D_9198),
    }
}

pub fn color_estado(estado: EstadoMiniatura, tema: &Tema) -> Rgba {
    match estado {
        EstadoMiniatura::SinMontar => tema.texto_suave,
        EstadoMiniatura::Montada => argb(0xFF9C_7F4A),
        EstadoMiniatura::Imprimada => argb(0xFF6E_8299),
        EstadoMiniatura::Pintando => argb(0xFFD3_9A35),
        EstadoMiniatura::Terminada => VERDE,
    }
}

pub fn icono_estado(estado: EstadoMiniatura) -> char {
    match estado {
        EstadoMiniatura::SinMontar => i::INVENTORY_2_OUTLINED,
        EstadoMiniatura::Montada => i::HANDYMAN_ROUNDED,
        EstadoMiniatura::Imprimada => i::FORMAT_COLOR_FILL_ROUNDED,
        EstadoMiniatura::Pintando => i::BRUSH_ROUNDED,
        EstadoMiniatura::Terminada => i::VERIFIED_ROUNDED,
    }
}

/// `_coloresHasta`: color de cada zona tras los pasos `0..=hasta`.
pub fn colores_hasta(caja: &CajaMiniaturas, hasta: usize) -> Vec<(String, String)> {
    let mut colores: Vec<(String, String)> = Vec::new();
    let mut poner = |zona: &str, valor: &str| match colores.iter_mut().find(|(z, _)| z == zona) {
        Some(par) => par.1 = valor.to_owned(),
        None => colores.push((zona.to_owned(), valor.to_owned())),
    };
    for paso in caja.guia.iter().take(hasta + 1) {
        for (zona, valor) in &paso.zonas {
            let valor = valor.as_str().unwrap_or_default();
            if zona == "todo" {
                ZONAS.iter().for_each(|(z, _)| poner(z, valor));
            } else {
                poner(zona, valor);
            }
        }
    }
    colores
}

/// `Color.lerp` entre dos colores opacos.
pub fn mezcla(a: Rgba, b: Rgba, t: f32) -> Rgba {
    Rgba { r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t, a: a.a + (b.a - a.a) * t }
}

/// `_MiniSwatch`: gota de color con brillo arriba a la izquierda, borde
/// blanco y sombra de su color. GPUI no tiene degradado radial: se imita
/// con discos que se encogen hacia el brillo.
pub fn muestra(color: Rgba, tam: f32, metal: bool) -> Div {
    let claro = mezcla(color, BLANCO, if metal { 0.55 } else { 0.28 });
    let oscuro = mezcla(color, NEGRO, 0.35);
    // Color del degradado (paradas 0, 0,55 y 1) a la distancia `t` del brillo.
    let en = |t: f32| if t <= 0.55 { mezcla(claro, color, t / 0.55) } else { mezcla(color, oscuro, ((t - 0.55) / 0.45).min(1.0)) };
    let radio = tam / 2.0;
    // Centro del brillo (-0,35, -0,45) y alcance del degradado (0,95 del lado).
    let (bx, by) = (-0.35 * radio, -0.45 * radio);
    let alcance = 0.95 * tam;
    const PASOS: usize = 14;
    let mut gota = div().relative().size(px(tam)).flex_none().rounded_full().shadow(vec![BoxShadow {
        color: hsla(con_alfa(color, 0.35)),
        offset: point(px(0.0), px(tam * 0.1)),
        blur_radius: px(tam * 0.35),
        spread_radius: px(0.0),
        inset: false,
    }]);
    for k in 0..PASOS {
        let s = k as f32 / PASOS as f32;
        let r = radio * (1.0 - s);
        let (cx, cy) = (radio + bx * s, radio + by * s);
        // El borde de este disco queda, de media, a esta distancia del brillo.
        let t = (r + (bx * bx + by * by).sqrt() * (1.0 - s)) / alcance;
        gota = gota.child(div().absolute().left(px(cx - r)).top(px(cy - r)).size(px(2.0 * r)).rounded_full().bg(en(t)));
    }
    gota.child(div().absolute().top_0().left_0().size_full().rounded_full().border(px(1.6)).border_color(con_alfa(BLANCO, 0.7)))
}

/// Muestra del color de una pintura de la caja (gris si no está).
pub fn muestra_de_pintura(caja: &CajaMiniaturas, nombre: &str, tam: f32) -> Div {
    let color = caja.pintura(nombre).map_or("", |p| p.color.as_str());
    muestra(color_hex(color), tam, pintura_metalica(nombre))
}

/// `_SoftChip`: píldora con el color al 14 % (o `panelAlt`).
pub fn chip_suave(texto: impl Into<SharedString>, icono: Option<char>, color: Option<Rgba>, tema: &Tema) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .px(px(10.0))
        .py(px(7.0))
        .rounded_full()
        .bg(color.map_or(tema.panel_alt, |c| con_alfa(c, 0.14)))
        .when_some(icono, |d, icono| d.child(Icono::new(icono, color.unwrap_or(tema.texto_suave)).tam(15.0)).child(div().w(px(6.0))))
        .child(Texto::new(texto, tema.texto_fuerte).espaciado(0.0).una_linea())
}

/// `_MiniStatusChip(onDark: true)`: sobre las fotos.
pub fn chip_estado_oscuro(estado: EstadoMiniatura, tema: &Tema) -> Div {
    div()
        .relative()
        .flex()
        .items_center()
        .px(px(11.0))
        .py(px(7.0))
        .rounded_full()
        .bg(con_alfa(NEGRO, 0.45))
        .child(div().absolute().top_0().left_0().size_full().rounded_full().border_1().border_color(con_alfa(BLANCO, 0.16)))
        .child(Icono::new(icono_estado(estado), color_estado(estado, tema)).tam(14.0))
        .child(div().w(px(6.0)))
        .child(Texto::new(estado.etiqueta(), BLANCO).tam(12.5).peso(600).una_linea())
}

/// `_MiniProgressRing`: 52 px, círculo negro al 45 % y el arco de oro.
pub fn anillo(valor: f32, texto: String) -> Div {
    let valor = valor.clamp(0.0, 1.0);
    let dibujo = canvas(
        |_, _, _| {},
        move |limites: Bounds<Pixels>, _, window, _| {
            let grosor = 3.5;
            let centro = limites.center();
            let radio = (f32::from(limites.size.width) - grosor) / 2.0;
            if let Some(fondo) = arco((centro.x.into(), centro.y.into()), radio, 0.0, 1.0, grosor) {
                window.paint_path(fondo, con_alfa(BLANCO, 0.18));
            }
            if let Some(hecho) = arco((centro.x.into(), centro.y.into()), radio, 0.0, valor, grosor) {
                window.paint_path(hecho, ORO);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    let caja =
        div().relative().size_full().flex().items_center().justify_center().child(dibujo).child(Texto::new(texto, BLANCO).tam(12.0).peso(800).una_linea());
    div().size(px(52.0)).p(px(4.0)).rounded_full().bg(con_alfa(NEGRO, 0.45)).child(caja)
}

/// Trazo de circunferencia desde `inicio` (en vueltas, 0 = arriba), en el
/// sentido de las agujas, de la fracción `parte` (1 = entera).
fn arco((cx, cy): (f32, f32), radio: f32, inicio: f32, parte: f32, grosor: f32) -> Option<gpui_kit::Path> {
    if parte <= 0.0 {
        return None;
    }
    let mut trazo = PathBuilder::stroke(px(grosor));
    let giro = std::f32::consts::TAU * inicio;
    let punto_en = |a: f32| point(px(cx + radio * (a + giro).sin()), px(cy - radio * (a + giro).cos()));
    let pasos = (parte * 64.0).ceil().max(1.0) as usize;
    trazo.move_to(punto_en(0.0));
    for k in 1..=pasos {
        trazo.line_to(punto_en(std::f32::consts::TAU * parte * k as f32 / pasos as f32));
    }
    if parte >= 1.0 {
        trazo.close();
    }
    trazo.build().ok()
}

/// `CircularProgressIndicator` sin valor: un arco que gira.
pub fn girando(tam: f32, grosor: f32, color: Rgba) -> Div {
    let dibujo = canvas(
        |_, _, _| {},
        move |limites: Bounds<Pixels>, _, window, _| {
            let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
            let vuelta = (ms % 1333) as f32 / 1333.0;
            let centro = limites.center();
            if let Some(trazo) = arco((centro.x.into(), centro.y.into()), (tam - grosor) / 2.0, vuelta, 0.3, grosor) {
                window.paint_path(trazo, color);
            }
            window.request_animation_frame();
        },
    )
    .size_full();
    div().size(px(tam)).flex_none().child(dibujo)
}

/// `_MiniFigureBar`: un segmento por figura con el color de su estado.
pub fn barra_figuras(caja: &CajaMiniaturas, alto: f32, tema: &Tema) -> Div {
    let segmentos = caja.figuras.iter().enumerate().map(|(n, f)| {
        let color = if f.estado == EstadoMiniatura::SinMontar { con_alfa(BLANCO, 0.18) } else { color_estado(f.estado, tema) };
        div().flex_1().when(n > 0, |d| d.ml(px(4.0))).h(px(alto)).rounded_full().bg(color)
    });
    div().flex().w_full().children(segmentos)
}

/// `_MiniGlassButton`: píldora de cristal para el escenario oscuro.
pub fn boton_cristal(id: impl Into<SharedString>, icono: char, texto: impl Into<SharedString>, elegido: bool) -> Stateful<Div> {
    let fondo = if elegido { con_alfa(ORO, 0.9) } else { con_alfa(NEGRO, 0.42) };
    let tinta = if elegido { TINTA_ORO } else { BLANCO };
    div()
        .id(id.into())
        .relative()
        .flex()
        .flex_none()
        .items_center()
        // 14 y 9 de relleno más el borde, que en Flutter ocupa sitio.
        .px(px(15.0))
        .py(px(10.0))
        .rounded_full()
        .bg(fondo)
        .cursor_pointer()
        .hover(move |s| s.bg(todo_ui_kit::tema::velo(fondo, tinta)))
        .child(div().absolute().top_0().left_0().size_full().rounded_full().border_1().border_color(con_alfa(BLANCO, 0.18)))
        .child(Icono::new(icono, tinta).tam(17.0))
        .child(div().w(px(7.0)))
        .child(Texto::new(texto, tinta).tam(13.0).peso(700).una_linea())
}

/// `_MiniImagePlaceholder`: degradado del escenario y un escudo.
pub fn hueco_imagen() -> Div {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui_kit::linear_gradient(180.0, gpui_kit::linear_color_stop(ESCENARIO_CLARO, 0.0), gpui_kit::linear_color_stop(ESCENARIO_OSCURO, 1.0)))
        .child(Icono::new(i::SHIELD_OUTLINED, argb(0x88FF_FFFF)).tam(40.0))
}

/// `_MiniImage`: la imagen de la carpeta de miniaturas, recortada o entera,
/// o el hueco si no está.
pub fn imagen(relativa: &str, ajuste: ObjectFit) -> AnyElement {
    let Some(ruta) = (!relativa.is_empty()).then(|| archivo_de(SECCION, relativa)).flatten() else {
        return hueco_imagen().into_any_element();
    };
    let dibujo = img(ruta).object_fit(ajuste).with_fallback(|| hueco_imagen().into_any_element());
    div().relative().size_full().child(dibujo.absolute().top_0().left_0().size_full()).into_any_element()
}

thread_local! {
    static MEDIDAS: std::cell::RefCell<std::collections::HashMap<std::path::PathBuf, Option<(u32, u32)>>> = Default::default();
}

/// Medidas de una imagen (se leen una vez por ruta).
pub fn medidas(ruta: &std::path::Path) -> Option<(u32, u32)> {
    MEDIDAS.with(|m| *m.borrow_mut().entry(ruta.to_path_buf()).or_insert_with(|| todo_almacen::imagenes::medidas(ruta)))
}

/// `BoxFit.cover` con `alignment` (de -1 a 1 en cada eje) en una caja de
/// `ancho` × `alto` con esquinas de `radio`. GPUI solo centra al recortar y
/// no recorta los hijos con las esquinas: se recorta la imagen aquí (una vez
/// por tamaño) y se pinta estirada con sus propias esquinas redondeadas.
pub fn imagen_cubre(relativa: &str, (ancho, alto): (f32, f32), alineacion: (f32, f32), radio: f32) -> AnyElement {
    let Some(ruta) = (!relativa.is_empty()).then(|| archivo_de(SECCION, relativa)).flatten() else {
        return hueco_imagen().into_any_element();
    };
    match recorte(&ruta, (ancho, alto), alineacion) {
        Some(recortada) => img(recortada).size_full().object_fit(ObjectFit::Fill).rounded(px(radio)).into_any_element(),
        None => imagen(relativa, ObjectFit::Cover),
    }
}

type ClaveRecorte = (std::path::PathBuf, [u32; 6]);

thread_local! {
    static RECORTES: std::cell::RefCell<std::collections::HashMap<ClaveRecorte, Option<std::sync::Arc<gpui_kit::Image>>>> = Default::default();
}

/// La parte de la imagen que se ve, a doble resolución como mucho.
fn recorte(ruta: &std::path::Path, (ancho, alto): (f32, f32), (ax, ay): (f32, f32)) -> Option<std::sync::Arc<gpui_kit::Image>> {
    let (iw, ih) = medidas(ruta).filter(|_| ancho > 0.0 && alto > 0.0)?;
    let escala = (ancho / iw as f32).max(alto / ih as f32);
    let (vw, vh) = ((ancho / escala).min(iw as f32), (alto / escala).min(ih as f32));
    let (x, y) = ((iw as f32 - vw) * (ax + 1.0) / 2.0, (ih as f32 - vh) * (ay + 1.0) / 2.0);
    let (sw, sh) = ((2.0 * ancho).min(vw).round().max(1.0) as u32, (2.0 * alto).min(vh).round().max(1.0) as u32);
    let clave = (ruta.to_path_buf(), [x.round() as u32, y.round() as u32, vw.round() as u32, vh.round() as u32, sw, sh]);
    if let Some(hecha) = RECORTES.with(|r| r.borrow().get(&clave).cloned()) {
        return hecha;
    }
    let [cx, cy, cw, ch, _, _] = clave.1;
    let hecha = image::open(ruta).ok().and_then(|original| {
        let parte = original.crop_imm(cx, cy, cw.max(1), ch.max(1)).resize_exact(sw, sh, image::imageops::FilterType::Triangle);
        let mut bytes = Vec::new();
        parte.to_rgba8().write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png).ok()?;
        Some(std::sync::Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes)))
    });
    RECORTES.with(|r| r.borrow_mut().insert(clave, hecha.clone()));
    hecha
}

thread_local! {
    static ESCENARIOS: std::cell::RefCell<std::collections::HashMap<(u32, u32), std::sync::Arc<gpui_kit::Image>>> = Default::default();
}

/// Fondo del escenario oscuro: `RadialGradient(center: (0, -0,1),
/// radius: 1,05)` del claro al oscuro. GPUI no tiene degradados radiales:
/// se genera una imagen pequeña (un cuarto del tamaño) y se estira.
pub fn escenario(ancho: f32, alto: f32) -> Option<std::sync::Arc<gpui_kit::Image>> {
    let (w, h) = (((ancho / 4.0).round() as u32).max(1), ((alto / 4.0).round() as u32).max(1));
    if let Some(hecha) = ESCENARIOS.with(|e| e.borrow().get(&(w, h)).cloned()) {
        return Some(hecha);
    }
    let (cx, cy) = (w as f32 / 2.0, h as f32 * 0.45);
    let radio = 1.05 * w.min(h) as f32;
    let pixeles = image::RgbaImage::from_fn(w, h, |x, y| {
        let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
        let c = mezcla(ESCENARIO_CLARO, ESCENARIO_OSCURO, (d / radio).min(1.0));
        image::Rgba([(c.r * 255.0).round() as u8, (c.g * 255.0).round() as u8, (c.b * 255.0).round() as u8, 255])
    });
    let mut bytes = Vec::new();
    pixeles.write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png).ok()?;
    let imagen = std::sync::Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes));
    ESCENARIOS.with(|e| e.borrow_mut().insert((w, h), imagen.clone()));
    Some(imagen)
}

/// Ruta en disco de una imagen de la carpeta de miniaturas.
pub fn ruta(relativa: &str) -> Option<std::path::PathBuf> {
    (!relativa.is_empty()).then(|| archivo_de(SECCION, relativa)).flatten()
}
