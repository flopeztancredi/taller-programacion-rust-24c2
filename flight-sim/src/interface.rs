use crate::connections::{safe_unwrap, trade_with_server};
use crate::data_client::init_data_client;
use crate::simulator::{create_flight, DataClientCall};
use crate::{FORMAT_BOLD, FORMAT_CYAN, FORMAT_DIM, FORMAT_GREEN, FORMAT_RESET};
use aviation::Airport;
use native_protocol::{FrameAdapter, FrameBuilder};
use rustls::{ClientConnection, StreamOwned};
use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::net::TcpStream;
use std::process::exit;
use std::sync::{Arc, Mutex};

pub fn ask_for_option(option_str: &str) -> String {
    print!(
        "{}{}{}: {}",
        FORMAT_BOLD, FORMAT_CYAN, option_str, FORMAT_RESET
    );
    io::stdout().flush().unwrap();
    let mut option = String::new();
    io::stdin().read_line(&mut option).unwrap();
    option.trim().to_string()
}

pub fn show_airports(airports: &HashMap<String, Airport>) {
    println!(
        "\n{}Código IATA de los aeropuertos registrados en el sistema:\x1b[0m",
        FORMAT_BOLD
    );
    for (i, airport) in airports.iter().enumerate() {
        print!(" {:<7}  ", airport.0);
        io::stdout().flush().unwrap();
        if (i + 1) % 5 == 0 {
            println!();
        }
    }
    println!()
}

pub fn interactive_interface(
    lock: Arc<Mutex<StreamOwned<ClientConnection, TcpStream>>>,
    data_client: DataClientCall,
) {
    let data_client = match data_client {
        DataClientCall::First => init_data_client(Arc::clone(&lock)).unwrap(),
        DataClientCall::Another(dc) => dc,
    };

    println!(
        "\n{}{}Bienvenido al Simulador de Vuelos 3000{}",
        FORMAT_BOLD, FORMAT_GREEN, FORMAT_RESET
    );
    println!("{}1.{} Crear vuelo", FORMAT_GREEN, FORMAT_RESET);
    println!("{}2.{} Refrescar", FORMAT_GREEN, FORMAT_RESET);
    println!("{}3.{} Salir", FORMAT_GREEN, FORMAT_RESET);
    let option = ask_for_option("\nOpción");
    match option.as_str() {
        "1" => create_flight(lock, data_client),
        "2" => {
            println!("\nVerificando la conexión con el servidor...");
            if lock.is_poisoned() {
                data_client.destroy();
                return;
            }
            println!("La conexión con el servidor está activa.");
            interactive_interface(lock, DataClientCall::Another(data_client));
        }
        "3" => exit(1),
        _ => interactive_interface(lock, DataClientCall::Another(data_client)),
    }
}

pub fn plain_interface(
    lock: Arc<Mutex<StreamOwned<ClientConnection, TcpStream>>>,
) -> Result<(), ()> {
    println!("Conexión con el servidor establecida.");

    let stdin = io::stdin();
    let mut _status = String::new();
    print_info();
    for (i, line) in stdin.lock().lines().enumerate() {
        let query = safe_unwrap(line)?;
        let query_builder = safe_unwrap(FrameBuilder::default().query_builder().set_query(&query))?;
        let request = safe_unwrap(query_builder.build().serialize())?;
        let frame_response = trade_with_server(Arc::clone(&lock), request)?;
        match FrameAdapter::new(frame_response) {
            FrameAdapter::Error(e) => {
                _status = format!("ERROR {:?}: {}", e.error_code(), e.error_message());
                println!("{}", _status);
            }
            FrameAdapter::Result(r) => {
                if r.get_rows().is_ok() {
                    let cols = safe_unwrap(r.get_columns())?;
                    let rows = safe_unwrap(r.get_rows())?;

                    let mut max_widths: Vec<usize> =
                        cols.iter().map(|col| col.get_name().len()).collect();
                    for row in &rows {
                        for (i, val) in row.iter().enumerate() {
                            let val_str = format!("{}", val);
                            max_widths[i] = max_widths[i].max(val_str.len());
                        }
                    }

                    print!("\n\x1b[4m");
                    for (i, col) in cols.iter().enumerate() {
                        print!("{:<width$} ", col.get_name(), width = max_widths[i]);
                        if i != cols.len() - 1 {
                            print!("│");
                        }
                    }
                    println!("{}", FORMAT_RESET);

                    for row in rows {
                        for (i, val) in row.iter().enumerate() {
                            let val_str = format!("{}", val);
                            print!("{:<width$} ", val_str, width = max_widths[i]);
                            if i != row.len() - 1 {
                                print!("│");
                            }
                        }
                        println!();
                    }
                }

                _status = String::from("\n\nQuery ejecutada con éxito.");
            }
            _ => _status = String::from("Error: Unexpected frame."),
        };
        println!(
            "\n{}({} consulta(s) enviada(s)) {}",
            FORMAT_DIM,
            i + 1,
            FORMAT_RESET
        );
        print!("{}Ingrese una consulta:{} ", FORMAT_BOLD, FORMAT_RESET);
        io::stdout().flush().unwrap();
    }

    exit(0);
}

const COLS_VUELO: [&str; 13] = [
    " 1. aeropuerto: varchar,",
    " 2. dia: date,",
    " 3. hora: varchar,",
    " 4. hora_2: varchar,",
    " 5. codigo_aerolinea: varchar,",
    " 6. numero_vuelo: int,",
    " 7. tipo: varchar,",
    " 8. aeropuerto_2: varchar,",
    " 9. velocidad: double,",
    "10. latitud: double,",
    "11. longitud: double,",
    "12. combustible: double,",
    "13. estado: varchar",
];

const COLS_AEROPUERTO: [&str; 5] = [
    " 1. continente: varchar,",
    " 2. iata: varchar,",
    " 3. nombre: varchar,",
    " 4. latitud: double,",
    " 5. longitud: double",
];

const MAX_WIDTH: usize = 70;

fn print_info() {
    println!(
        "\n{}{}KEYSPACES disponibles:{}",
        FORMAT_BOLD, FORMAT_CYAN, FORMAT_RESET
    );
    println!(
        " {}▸{} {}airlines{}",
        FORMAT_CYAN, FORMAT_RESET, FORMAT_BOLD, FORMAT_RESET
    );
    println!(
        "\n{}{}TABLES disponibles:{}",
        FORMAT_BOLD, FORMAT_CYAN, FORMAT_RESET
    );
    println!(
        " {}▸{} {}vuelo{} (",
        FORMAT_CYAN, FORMAT_RESET, FORMAT_BOLD, FORMAT_RESET
    );
    print_columns(&COLS_VUELO);
    println!("   ),");
    println!(
        "   {}Primary Key:{} ((aeropuerto, dia), hora, codigo_aerolineas, numero_vuelo).",
        FORMAT_BOLD, FORMAT_RESET
    );
    println!(
        "\n {}▸{} {}aeropuerto{} (",
        FORMAT_CYAN, FORMAT_RESET, FORMAT_BOLD, FORMAT_RESET
    );
    print_columns(&COLS_AEROPUERTO);
    println!("   ),");
    println!(
        "   {}Primary Key:{} (continente, iata)",
        FORMAT_BOLD, FORMAT_RESET
    );

    print!("\n{}Ingrese una consulta:{} ", FORMAT_BOLD, FORMAT_RESET);
    io::stdout().flush().unwrap();
}

fn print_columns(columns: &[&str]) {
    let mut line = String::from("      ");
    let mut current_width = 0;

    for (i, col) in columns.iter().enumerate() {
        let entry = format!("{:<30} ", col);
        current_width += entry.len();

        if current_width > MAX_WIDTH {
            println!("{}", line.trim_end());
            line.clear();
            line.push_str("      ");
            current_width = entry.len();
        }
        line.push_str(&entry);
    }

    if !line.is_empty() {
        println!("{}", line.trim_end());
    }
}
