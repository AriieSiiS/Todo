//! Una sola ventana de Todo (`kTodoSingleInstanceMutex` de Flutter).
//!
//! La primera instancia escucha en un puerto local. Las siguientes (por
//! ejemplo, al pulsar un aviso) le pasan su enlace `todo-rust:` y se cierran.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

const PUERTO: u16 = 47_631;
/// Lo primero que dice la instancia que escucha, para no hablar con otro
/// programa que use el mismo puerto.
const SALUDO: &[u8] = b"todo-rust\n";
const ESPERA: Duration = Duration::from_millis(500);

/// `None` si ya había una instancia abierta y se le ha pasado el enlace.
/// Si no, los enlaces que lleguen de las siguientes instancias.
pub fn reclamar(enlace: &str) -> Option<Receiver<String>> {
    let direccion = SocketAddr::from((Ipv4Addr::LOCALHOST, PUERTO));
    let (envio, recepcion) = channel();
    match TcpListener::bind(direccion) {
        Ok(escucha) => {
            let _ = std::thread::Builder::new().name("instancia".into()).spawn(move || atender(&escucha, &envio));
        }
        Err(_) if pasar_enlace(direccion, enlace).is_ok() => return None,
        // El puerto lo usa otro programa: se abre igualmente.
        Err(_) => {}
    }
    Some(recepcion)
}

fn atender(escucha: &TcpListener, envio: &Sender<String>) {
    for conexion in escucha.incoming().flatten() {
        if let Ok(enlace) = leer_enlace(conexion) {
            if envio.send(enlace).is_err() {
                return;
            }
        }
    }
}

fn leer_enlace(mut conexion: TcpStream) -> std::io::Result<String> {
    conexion.set_read_timeout(Some(ESPERA))?;
    conexion.write_all(SALUDO)?;
    let mut enlace = String::new();
    BufReader::new(conexion).read_line(&mut enlace)?;
    Ok(enlace.trim().to_owned())
}

fn pasar_enlace(direccion: SocketAddr, enlace: &str) -> std::io::Result<()> {
    let mut conexion = TcpStream::connect_timeout(&direccion, ESPERA)?;
    conexion.set_read_timeout(Some(ESPERA))?;
    let mut saludo = [0; SALUDO.len()];
    conexion.read_exact(&mut saludo)?;
    if saludo != SALUDO {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    conexion.write_all(format!("{enlace}\n").as_bytes())
}
