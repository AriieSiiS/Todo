//! Imágenes nítidas (`Image` con `FilterQuality.medium` de Flutter).
//!
//! GPUI pinta los mapas de bits con un filtro bilineal y sin mipmaps, así
//! que una foto grande reducida a su hueco (una portada de 1000 px en una
//! tarjeta de 200) sale áspera. Skia usa mipmaps. Aquí la imagen se reduce
//! en la CPU, con Lanczos y el alfa premultiplicado, al tamaño en píxeles
//! del hueco (redondeado hacia arriba para no repetirlo a cada píxel), y la
//! GPU la pinta casi 1:1. Mientras se prepara otro tamaño se sigue viendo el
//! anterior.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{self, Cursor};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use fast_image_resize::{FilterType, ResizeAlg, ResizeOptions, Resizer};
use gpui_kit::{canvas, prelude::*, px, AnyElement, App, Asset, Bounds, Canvas, Corners, ImageCacheError, ObjectFit, Pixels, RenderImage, Window};
use image::{DynamicImage, Frame, ImageDecoder, ImageReader};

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

enum Reducida {}

impl Asset for Reducida {
    type Source = Pedido;
    type Output = Result<Arc<RenderImage>, ImageCacheError>;

    #[allow(clippy::manual_async_fn)] // el rasgo pide `impl Future + Send`.
    fn load(pedido: Pedido, _: &mut App) -> impl std::future::Future<Output = Self::Output> + Send + 'static {
        async move { reducir(&pedido).map(Arc::new).map_err(ImageCacheError::from) }
    }
}

thread_local! {
    /// Último tamaño listo de cada imagen, para no dejar el hueco vacío
    /// mientras se prepara otro.
    static ULTIMAS: RefCell<HashMap<(PathBuf, Encaje), Arc<RenderImage>>> = RefCell::new(HashMap::new());
}

/// Lee la imagen (con su orientación EXIF, como GPUI) y la reduce si hace
/// falta; devuelve los píxeles en BGRA, como los quiere GPUI.
fn reducir(p: &Pedido) -> io::Result<RenderImage> {
    let lector = ImageReader::new(Cursor::new(std::fs::read(&p.ruta)?)).with_guessed_format()?;
    let mut decodificador = lector.into_decoder().map_err(io::Error::other)?;
    let orientacion = decodificador.orientation().map_err(io::Error::other)?;
    let mut imagen = DynamicImage::from_decoder(decodificador).map_err(io::Error::other)?;
    imagen.apply_orientation(orientacion);
    let origen = DynamicImage::ImageRgba8(imagen.into_rgba8());
    let (ancho, alto) = (origen.width(), origen.height());
    let mut datos = match destino(p, (ancho, alto)) {
        None => origen.into_rgba8(),
        Some((w, h)) => {
            let mut reducida = DynamicImage::new_rgba8(w, h);
            let mut opciones = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Lanczos3));
            if p.encaje == Encaje::Cubrir {
                opciones = opciones.fit_into_destination(Some((0.5, 0.5)));
            }
            Resizer::new().resize(&origen, &mut reducida, &opciones).map_err(io::Error::other)?;
            reducida.into_rgba8()
        }
    };
    for pixel in datos.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Ok(RenderImage::new(vec![Frame::new(datos)]))
}

/// Tamaño al que reducirla, o `None` si ya es tan pequeña como el hueco (la
/// GPU la amplía bien).
fn destino(p: &Pedido, (ancho, alto): (u32, u32)) -> Option<(u32, u32)> {
    let (sx, sy) = (p.ancho as f32 / ancho.max(1) as f32, p.alto as f32 / alto.max(1) as f32);
    match p.encaje {
        Encaje::Cubrir => (sx.max(sy) < 1.0).then_some((p.ancho, p.alto)),
        Encaje::Contener => {
            let escala = sx.min(sy);
            (escala < 1.0).then(|| (((ancho as f32 * escala).round() as u32).max(1), ((alto as f32 * escala).round() as u32).max(1)))
        }
        Encaje::Estirar => (sx < 1.0 || sy < 1.0).then_some((p.ancho.min(ancho), p.alto.min(alto))),
    }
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
}

pub fn nitida(ruta: impl Into<PathBuf>) -> Nitida {
    Nitida { ruta: ruta.into(), encaje: Encaje::Contener, esquinas: Corners::default(), reserva: None }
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

    /// Lo que se ve si el archivo no existe o no es una imagen.
    pub fn with_fallback(mut self, reserva: impl Fn() -> AnyElement + 'static) -> Self {
        self.reserva = Some(Rc::new(reserva));
        self
    }

    fn preparar(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Pintura {
        let escala = window.scale_factor();
        let (w, h) = (f32::from(bounds.size.width) * escala, f32::from(bounds.size.height) * escala);
        if w < 1.0 || h < 1.0 {
            return Pintura::Nada;
        }
        let ancho = redondear(w);
        let alto = ((ancho as f32 * h / w).round() as u32).max(1);
        let encaje = self.encaje;
        let pedido = Pedido { ruta: self.ruta.clone(), ancho, alto, encaje };
        let clave = (self.ruta.clone(), encaje);
        match window.use_asset::<Reducida>(&pedido, cx) {
            Some(Ok(imagen)) => {
                ULTIMAS.with(|u| u.borrow_mut().insert(clave, imagen.clone()));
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
            None => ULTIMAS.with(|u| u.borrow().get(&clave).cloned()).map_or(Pintura::Nada, Pintura::Imagen),
        }
    }
}

impl IntoElement for Nitida {
    type Element = Canvas<Pintura>;

    fn into_element(self) -> Self::Element {
        let (ajuste, esquinas) = (self.encaje.ajuste(), self.esquinas);
        canvas(
            move |bounds, window, cx| self.preparar(bounds, window, cx),
            move |bounds, pintura, window, cx| match pintura {
                Pintura::Imagen(imagen) => {
                    let encajada = ajuste.get_bounds(bounds, imagen.size(0));
                    let _ = window.paint_image(bounds, encajada, esquinas, imagen, 0, false);
                }
                Pintura::Reserva(mut elemento) => elemento.paint(window, cx),
                Pintura::Nada => {}
            },
        )
        .size_full()
    }
}
