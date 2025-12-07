use std::{collections::HashSet, env, io::Write, net::TcpStream};

use node::classes::{deserialize_from_stream, states::EndPointState};

fn main() {
    let args: Vec<String> = env::args().collect();
    let node_number: u32 = match args[1].parse() {
        Ok(num) => num,
        Err(_) => {
            eprintln!("El argumento debe ser un número entero.");
            return;
        }
    };
    let port = 80 + (node_number - 1) * 2;
    let mut stream = TcpStream::connect(format!("127.0.0.1:80{}", port)).unwrap();
    parse_command(&args[2], &mut stream);
}

fn parse_command(c: &str, stream: &mut TcpStream) {
    match c.to_uppercase().as_str() {
        "CLUSTER" => {
            let _ = stream.write(&[0xFF, 0x01]).unwrap();
            let mut cluster: Vec<EndPointState> = deserialize_from_stream(stream);
            cluster.sort_by_key(|ep| ep.get_ip());
            for ep in cluster {
                println!(
                    "{} │ {:^4} │ {}",
                    ep.get_ip(),
                    ep.get_version(),
                    ep.get_status()
                );
            }
        }
        "RING" => {
            let _ = stream.write(&[0xFF, 0x02]).unwrap();
            let ring: HashSet<String> = deserialize_from_stream(stream);
            for node in ring {
                println!("{}", node);
            }
        }
        "KILL" => {
            let _ = stream.write(&[0xFF, 0x03]).unwrap();
        }
        _ => {}
    }
}
