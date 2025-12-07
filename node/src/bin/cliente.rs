use std::io::{self, BufRead, BufReader, Write};
use std::{net::TcpStream, thread::sleep, time::Duration};

use native_protocol::{deserialize, FrameBuilder};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Se conecta al nodo
    let mut stream = TcpStream::connect("127.0.0.2:8083").unwrap();

    // Manda startup
    let startup = FrameBuilder::default()
        .startup_builder()
        .build()
        .serialize()
        .unwrap();
    let _ = stream.write(&startup).unwrap();
    match deserialize(&mut stream) {
        Ok(frame) => println!("{:?}\n\n", frame),
        Err(e) => println!("{:?}\n\n", e),
    }

    // Leer consultas desde stdin
    let stdin = io::stdin();
    let reader = BufReader::new(stdin);

    for line in reader.lines() {
        println!("Escribe tus consultas (una por línea). Escribe 'exit' para terminar:");
        let query = line?;
        if query.trim().eq_ignore_ascii_case("exit") {
            break; // Salir si el usuario escribe 'exit'
        }

        println!("Enviando consulta: {:?}", query);
        let request = FrameBuilder::default()
            .query_builder()
            .set_query(&query)
            .unwrap()
            .build()
            .serialize()
            .unwrap();
        let _ = stream.write(&request).unwrap();
        match deserialize(&mut stream) {
            Ok(res) => println!("{:?}\n\n", res),
            Err(e) => println!("{:?}\n\n", e),
        }

        // Pausa breve entre envíos
        sleep(Duration::from_millis(250));
    }

    // Cerrar conexión
    Ok(())
}
