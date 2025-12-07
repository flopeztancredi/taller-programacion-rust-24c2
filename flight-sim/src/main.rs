use rustls::StreamOwned;
use std::{net::TcpStream, thread, time::Duration};

mod connections;
mod data_client;
mod interface;
mod simulator;
mod threadpool;

const PORT: i32 = 8081;
const PORTS_NUM: i32 = 8;

pub(crate) const FORMAT_BOLD: &str = "\x1b[1m";
pub(crate) const FORMAT_GREEN: &str = "\x1b[32m";
pub(crate) const FORMAT_CYAN: &str = "\x1b[36m";
pub(crate) const FORMAT_RESET: &str = "\x1b[0m";
pub(crate) const FORMAT_DIM: &str = "\x1b[2m";

fn main() -> Result<(), ()> {
    set_terminal_name("Flight  Simulator");
    let mut n = 0;
    loop {
        println!("Conectando al servidor...");
        println!("Puerto: {}{}{}", FORMAT_GREEN, PORT + 2 * n, FORMAT_RESET);
        let client_conn = connections::safe_unwrap(connections::tls_connection())?;
        if let Ok(stream) = TcpStream::connect(format!("127.0.0.1:{}", PORT + 2 * n)) {
            let tls_stream = StreamOwned::new(client_conn, stream);
            let _ = connections::init_terminal(tls_stream);
        }
        n += 1;
        if n == PORTS_NUM {
            n = 0;
        }

        println!("Error en la conexión con el servidor. Reintentando...\n");
        thread::sleep(Duration::from_millis(500));
    }
}

fn set_terminal_name(title: &str) {
    print!("\x1b]0;{}\x07", title);
}
