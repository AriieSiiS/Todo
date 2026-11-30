//! Música del Wrapped: un hilo propio con `rodio` (el flujo de audio no se
//! puede mover entre hilos). Suena en bucle, entra con un fundido suave y
//! sale bajando el volumen.

use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use rodio::{Decoder, OutputStream, Sink, Source};

const VOLUMEN: f32 = 0.7;

enum Orden {
    Sonar(PathBuf),
    Pausar,
    Seguir,
    Parar,
}

/// Mando del hilo de música; al soltarlo, la música se apaga.
pub struct Musica {
    envio: Sender<Orden>,
}

impl Musica {
    pub fn nueva() -> Self {
        let (envio, recibo) = channel();
        std::thread::Builder::new().name("musica-wrapped".into()).spawn(move || bucle(&recibo)).ok();
        Musica { envio }
    }

    /// Empieza otra pista desde el principio (sustituye a la que sonara).
    pub fn sonar(&self, ruta: PathBuf) {
        let _ = self.envio.send(Orden::Sonar(ruta));
    }

    pub fn pausar(&self) {
        let _ = self.envio.send(Orden::Pausar);
    }

    pub fn seguir(&self) {
        let _ = self.envio.send(Orden::Seguir);
    }

    pub fn parar(&self) {
        let _ = self.envio.send(Orden::Parar);
    }
}

impl Drop for Musica {
    fn drop(&mut self) {
        let _ = self.envio.send(Orden::Parar);
    }
}

/// Ruta de una pista: las del catálogo están en `assets/wrapped/musica`.
pub fn ruta_de(musica: &todo_aplicacion::wrapped::modelo::Musica) -> Option<PathBuf> {
    use todo_aplicacion::wrapped::modelo::Musica as M;
    let ruta = match musica {
        M::Ninguna => return None,
        M::Pista(archivo) => todo_almacen::rutas::recurso(&format!("assets/wrapped/musica/{archivo}")),
        M::Archivo(ruta) => PathBuf::from(ruta),
    };
    ruta.is_file().then_some(ruta)
}

fn abrir(ruta: &PathBuf, salida: &rodio::OutputStreamHandle) -> Option<Sink> {
    let fuente = Decoder::new(BufReader::new(File::open(ruta).ok()?)).ok()?;
    let sink = Sink::try_new(salida).ok()?;
    sink.set_volume(0.0);
    sink.append(fuente.repeat_infinite());
    Some(sink)
}

/// Sube el volumen poco a poco; se corta si llega otra orden.
fn fundido_entrada(sink: &Sink, recibo: &Receiver<Orden>) -> Option<Orden> {
    for paso in 1..=12 {
        match recibo.recv_timeout(Duration::from_millis(90)) {
            Ok(orden) => return Some(orden),
            Err(RecvTimeoutError::Disconnected) => return Some(Orden::Parar),
            Err(RecvTimeoutError::Timeout) => sink.set_volume(VOLUMEN * paso as f32 / 12.0),
        }
    }
    None
}

fn fundido_salida(sink: &Sink) {
    let inicial = sink.volume();
    for paso in (0..6).rev() {
        sink.set_volume(inicial * paso as f32 / 6.0);
        std::thread::sleep(Duration::from_millis(60));
    }
    sink.stop();
}

fn bucle(recibo: &Receiver<Orden>) {
    let Ok((_flujo, salida)) = OutputStream::try_default() else { return };
    let mut actual: Option<Sink> = None;
    let mut pendiente = None;
    loop {
        let orden = match pendiente.take() {
            Some(o) => o,
            None => match recibo.recv() {
                Ok(o) => o,
                Err(_) => break,
            },
        };
        match orden {
            Orden::Sonar(ruta) => {
                if let Some(viejo) = actual.take() {
                    viejo.stop();
                }
                actual = abrir(&ruta, &salida);
                if let Some(sink) = &actual {
                    sink.play();
                    pendiente = fundido_entrada(sink, recibo);
                }
            }
            Orden::Pausar => actual.iter().for_each(Sink::pause),
            Orden::Seguir => actual.iter().for_each(Sink::play),
            Orden::Parar => {
                if let Some(sink) = actual.take() {
                    fundido_salida(&sink);
                }
            }
        }
    }
}
