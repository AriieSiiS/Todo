//! Imágenes nítidas (`Image` con `FilterQuality.medium` de Flutter).
//!
//! GPUI pinta los mapas de bits con un filtro bilineal y sin mipmaps, así
//! que una foto grande reducida a su hueco (una portada de 1000 px en una
//! tarjeta de 200) sale áspera. Skia usa mipmaps. Aquí la imagen se reduce
//! en la CPU, con Lanczos y el alfa premultiplicado, al tamaño en píxeles
//! del hueco (redondeado hacia arriba para no repetirlo a cada píxel), y la
//! GPU la pinta casi 1:1. Mientras se prepara otro tamaño se sigue viendo el
//! anterior, y un tamaño ya listo se reutiliza mientras valga. Las imágenes
//! grandes se reducen desde una copia mediana guardada en disco (`disco`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use fast_image_resize::{FilterType, ResizeAlg, ResizeOptions, Resizer};
use gpui_kit::{canvas, prelude::*, px, AnyElement, App, Asset, Bounds, Canvas, Corners, ImageCacheError, ObjectFit, Pixels, RenderImage, Window};
use image::{DynamicImage, Frame, ImageDecoder, ImageReader, RgbaImage};

mod disco;

/// Cómo se encaja: como `ObjectFit`, pero que se pueda usar de clave.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
enum Encaje {
    Cubrir,
    Contener,
    Estirar,
}

impl Encaje {
    fn de(ajuste: &ObjectFit) -> Self {
        match ajuste {
            ObjectFit::Cover => Self::Cubrir,
            ObjectFit::Fill => Self::Estirar,
            _ => Self::Contener,
        }
    }

    fn ajuste(self) -> ObjectFit {
        match self {
            Self::Cubrir => ObjectFit::Cover,
            Self::Contener => ObjectFit::Contain,
            Self::Estirar => ObjectFit::Fill,
        }
    }
}

/// Imagen y tamaño (en píxeles del dispositivo) en que se quiere.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct Pedido {
    ruta: PathBuf,
    ancho: u32,
    alto: u32,
    encaje: Encaje,
}

/// Una imagen ya preparada; `entera` si el archivo era más pequeño que el
/// hueco y no se redujo.
#[derive(Clone)]
struct Lista {
    imagen: Arc<RenderImage>,
    entera: bool,
}

impl Lista {
    /// Si sirve para un hueco de `w`×`h` píxeles: la GPU no la amplía (salvo
    /// que no haya más) ni la reduce más de un 20 % (se vería áspera).
    fn sirve(&self, (w, h): (f32, f32), encaje: Encaje) -> bool {
        let tam = self.imagen.size(0);
        let (sx, sy) = (w / tam.width.0.max(1) as f32, h / tam.height.0.max(1) as f32);
        let escala = if encaje == Encaje::Contener { sx.min(sy) } else { sx.max(sy) };
        escala >= 0.8 && (escala <= 1.0 || self.entera)
    }
}

enum Reducida {}

impl Asset for Reducida {
    type Source = Pedido;
    type Output = Result<Lista, ImageCacheError>;

    #[allow(clippy::manual_async_fn)] // el rasgo pide `impl Future + Send`.
    fn load(pedido: Pedido, _: &mut App) -> impl std::future::Future<Output = Self::Output> + Send + 'static {
        async move { reducir(&pedido).map_err(ImageCacheError::from) }
    }
}

thread_local! {
    /// Último tamaño listo de cada imagen: se reutiliza mientras sirva (así
    /// un cambio de unos píxeles en el hueco no vuelve a leer el archivo) y
    /// llena el hueco mientras se prepara otro tamaño.
    static ULTIMAS: RefCell<HashMap<(PathBuf, Encaje), Lista>> = RefCell::new(HashMap::new());
}

/// La imagen al tamaño pedido, con los píxeles en BGRA, como los quiere GPUI.
fn reducir(p: &Pedido) -> io::Result<Lista> {
    let (mut datos, entera) = reducir_original(p)?;
    for pixel in datos.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Ok(Lista { imagen: Arc::new(RenderImage::new(vec![Frame::new(datos)])), entera })
}

/// Lee el original (o su mediana, si basta) y lo reduce si hace falta;
/// devuelve los píxeles en RGBA y si quedó entera.
fn reducir_original(p: &Pedido) -> io::Result<(RgbaImage, bool)> {
    let origen = origen(p)?;
    let destino = destino(p, (origen.width(), origen.height()));
    let datos = match destino {
        None => origen.into_rgba8(),
        Some(tam) => redimensionar(&origen, tam)?,
    };
    Ok((datos, destino.is_none()))
}

/// La mediana, si basta para el pedido; si no, el original (y de paso se
/// guarda su mediana, si es grande y aún no la tiene).
fn origen(p: &Pedido) -> io::Result<DynamicImage> {
    let mediana = disco::leer_mediana(&p.ruta).map(DynamicImage::ImageRgba8);
    if let Some(m) = mediana.filter(|m| destino(p, (m.width(), m.height())).is_some()) {
        return Ok(m);
    }
    let original = leer_original(&p.ruta)?;
    guardar_mediana(&p.ruta, &original)?;
    Ok(original)
}

/// El archivo con su orientación EXIF (como GPUI), en RGBA.
fn leer_original(ruta: &Path) -> io::Result<DynamicImage> {
    let lector = ImageReader::new(Cursor::new(std::fs::read(ruta)?)).with_guessed_format()?;
    let mut decodificador = lector.into_decoder().map_err(io::Error::other)?;
    let orientacion = decodificador.orientation().map_err(io::Error::other)?;
    let mut imagen = DynamicImage::from_decoder(decodificador).map_err(io::Error::other)?;
    imagen.apply_orientation(orientacion);
    Ok(DynamicImage::ImageRgba8(imagen.into_rgba8()))
}

fn redimensionar(origen: &DynamicImage, (ancho, alto): (u32, u32)) -> io::Result<RgbaImage> {
    let mut reducida = DynamicImage::new_rgba8(ancho, alto);
    let opciones = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Lanczos3));
    Resizer::new().resize(origen, &mut reducida, &opciones).map_err(io::Error::other)?;
    Ok(reducida.into_rgba8())
}

/// Guarda la mediana de un original que no quepa en `MEDIANA` (si aún no
/// la tiene).
fn guardar_mediana(ruta: &Path, original: &DynamicImage) -> io::Result<()> {
    let (ancho, alto) = (original.width(), original.height());
    let escala = (disco::MEDIANA.0 as f32 / ancho as f32).min(disco::MEDIANA.1 as f32 / alto as f32);
    if escala < 1.0 && !disco::hay_mediana(ruta) {
        let tam = (((ancho as f32 * escala).round() as u32).max(1), ((alto as f32 * escala).round() as u32).max(1));
        disco::guardar_mediana(ruta, &redimensionar(original, tam)?);
    }
    Ok(())
}

/// Prepara en un hilo aparte, de una en una, la mediana de cada imagen
/// grande de estas carpetas que aún no la tenga, para que la primera vez
/// que se vea no haya que leer el original.
pub fn preparar_medianas(carpetas: Vec<PathBuf>) {
    let preparar = move || {
        let archivos = carpetas.iter().filter_map(|c| std::fs::read_dir(c).ok()).flatten().flatten().map(|e| e.path());
        for ruta in archivos {
            let grande = image::image_dimensions(&ruta).is_ok_and(|(w, h)| w.max(h) > disco::MEDIANA.0);
            if grande && !disco::hay_mediana(&ruta) {
                let _ = leer_original(&ruta).and_then(|original| guardar_mediana(&ruta, &original));
            }
        }
    };
    let _ = std::thread::Builder::new().name("medianas".into()).spawn(preparar);
}

/// Tamaño al que reducirla, o `None` si ya es tan pequeña como el hueco (la
/// GPU la amplía bien). Se reduce entera, sin recortar: al pintarla se
/// encaja en el hueco real, así que el recorte de `Cubrir` es el exacto
/// aunque el pedido esté redondeado.
fn destino(p: &Pedido, (ancho, alto): (u32, u32)) -> Option<(u32, u32)> {
    let (sx, sy) = (p.ancho as f32 / ancho.max(1) as f32, p.alto as f32 / alto.max(1) as f32);
    let escala = match p.encaje {
        Encaje::Cubrir => sx.max(sy),
        Encaje::Contener => sx.min(sy),
        Encaje::Estirar => return (sx < 1.0 || sy < 1.0).then_some((p.ancho.min(ancho), p.alto.min(alto))),
    };
    (escala < 1.0).then(|| (((ancho as f32 * escala).round() as u32).max(1), ((alto as f32 * escala).round() as u32).max(1)))
}

/// Redondea hacia arriba a un paso de 1/8 del tamaño (potencia de dos):
/// basta con unos pocos tamaños y la GPU reduce como mucho un 12 %.
fn redondear(valor: f32) -> u32 {
    let valor = valor.ceil().max(1.0) as u32;
    let paso = valor.div_ceil(8).next_power_of_two().max(8);
    valor.div_ceil(paso) * paso
}

/// Lo que se pinta: la imagen, la reserva (si no se pudo leer) o nada
/// (mientras se lee por primera vez).
pub enum Pintura {
    Nada,
    Imagen(Arc<RenderImage>),
    Reserva(AnyElement),
}

type Reserva = Rc<dyn Fn() -> AnyElement>;

/// Imagen de un archivo que llena su hueco (`size_full`).
pub struct Nitida {
    ruta: PathBuf,
    encaje: Encaje,
    esquinas: Corners<Pixels>,
    reserva: Option<Reserva>,
    gris: bool,
}

pub fn nitida(ruta: impl Into<PathBuf>) -> Nitida {
    Nitida { ruta: ruta.into(), encaje: Encaje::Contener, esquinas: Corners::default(), reserva: None, gris: false }
}

impl Nitida {
    pub fn object_fit(mut self, ajuste: ObjectFit) -> Self {
        self.encaje = Encaje::de(&ajuste);
        self
    }

    /// Esquinas redondeadas de la propia imagen (GPUI no recorta los hijos
    /// con las esquinas del padre, como `ClipRRect`).
    pub fn radio(self, radio: f32) -> Self {
        self.esquinas(Corners::all(px(radio)))
    }

    /// Cada esquina con su radio (p. ej. un cuarto de un mosaico).
    pub fn esquinas(mut self, esquinas: Corners<Pixels>) -> Self {
        self.esquinas = esquinas;
        self
    }

    /// En escala de grises.
    pub fn gris(mut self, gris: bool) -> Self {
        self.gris = gris;
        self
    }

    /// Lo que se ve si el archivo no existe o no es una imagen.
    pub fn with_fallback(mut self, reserva: impl Fn() -> AnyElement + 'static) -> Self {
        self.reserva = Some(Rc::new(reserva));
        self
    }

    fn preparar(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Pintura {
        let escala = window.scale_factor();
        let (w, h) = (f32::from(bounds.size.width) * escala, f32::from(bounds.size.height) * escala);
        // En el primer fotograma de una rejilla el hueco aún no tiene su
        // tamaño: no merece leer el archivo para unos pocos píxeles.
        if w < 12.0 || h < 12.0 {
            return Pintura::Nada;
        }
        let encaje = self.encaje;
        let clave = (self.ruta.clone(), encaje);
        let ultima = ULTIMAS.with(|u| u.borrow().get(&clave).cloned());
        if let Some(lista) = ultima.as_ref().filter(|l| l.sirve((w, h), encaje)) {
            return Pintura::Imagen(lista.imagen.clone());
        }
        let pedido = Pedido { ruta: self.ruta.clone(), ancho: redondear(w), alto: redondear(h), encaje };
        match window.use_asset::<Reducida>(&pedido, cx) {
            Some(Ok(lista)) => {
                let imagen = lista.imagen.clone();
                ULTIMAS.with(|u| u.borrow_mut().insert(clave, lista));
                Pintura::Imagen(imagen)
            }
            Some(Err(_)) => match &self.reserva {
                Some(reserva) => {
                    let mut elemento = reserva();
                    elemento.prepaint_as_root(bounds.origin, bounds.size.into(), window, cx);
                    Pintura::Reserva(elemento)
                }
                None => Pintura::Nada,
            },
            None => ultima.map_or(Pintura::Nada, |l| Pintura::Imagen(l.imagen)),
        }
    }
}

impl IntoElement for Nitida {
    type Element = Canvas<Pintura>;

    fn into_element(self) -> Self::Element {
        let (ajuste, esquinas, gris) = (self.encaje.ajuste(), self.esquinas, self.gris);
        canvas(
            move |bounds, window, cx| self.preparar(bounds, window, cx),
            move |bounds, pintura, window, cx| match pintura {
                Pintura::Imagen(imagen) => {
                    let encajada = ajuste.get_bounds(bounds, imagen.size(0));
                    let _ = window.paint_image(bounds, encajada, esquinas, imagen, 0, gris);
                }
                Pintura::Reserva(mut elemento) => elemento.paint(window, cx),
                Pintura::Nada => {}
            },
        )
        .size_full()
    }
}
