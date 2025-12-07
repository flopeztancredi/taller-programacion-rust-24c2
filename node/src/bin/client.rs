use std::io::BufRead;
use std::{
    fs::File,
    io::{BufReader, Write},
    net::TcpStream,
    thread::sleep,
    time::Duration,
};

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
    let dump_files = vec!["settings.txt", "aeropuertos.txt", "vuelos.txt"];
    for dfile in dump_files {
        let file = File::open(format!("./dump/{dfile}"))?;
        let reader = BufReader::new(file);

        for line in reader.lines() {
            let query = line?;
            println!("{:?}", query);
            let request = FrameBuilder::default()
                .query_builder()
                .set_query(&query)
                .unwrap()
                .build()
                .serialize()
                .unwrap();
            let _ = stream.write(&request).unwrap();
            match deserialize(&mut stream) {
                Ok(_) => (),
                Err(e) => println!("{:?}\n\n", e),
            }
        }
        sleep(Duration::from_millis(250));
    }

    // Cerrar conexion
    Ok(())
}
