use crate::connections::trade_with_server;
use crate::data_client::DataClient;
use crate::interface::{ask_for_option, interactive_interface, show_airports};
use aviation::{Airplane, Airport};
use chrono::{Local, NaiveDate};
use native_protocol::FrameBuilder;
use rand::Rng;
use rustls::{ClientConnection, StreamOwned};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::Duration;

pub enum DataClientCall {
    First,
    Another(DataClient),
}

const QUERY_INSERT_FLIGHT: &str= "INSERT INTO vuelo (aeropuerto, dia, hora, codigo_aerolinea, numero_vuelo, tipo, aeropuerto_2, velocidad, latitud, longitud, combustible, estado)";

// VALUES ('CHC', '2024-12-03', '16:33', '10:33', 'DLH', 5261, 'Salida', 'NBO', 716, -43.4884, 172.5356, 83, 'Programado');

pub fn flight_simulation(
    lock: Arc<Mutex<StreamOwned<ClientConnection, TcpStream>>>,
    flight_date: NaiveDate,
    departure_hour: String,
    origin: Airport,
    destination: Airport,
    mut airplane: Airplane,
) -> Result<(), ()> {
    let interval = 60.0; // segundos
    let start_lat = airplane.lat();
    let start_lon = airplane.lon();
    let total_distance = haversine(start_lat, start_lon, destination.lat(), destination.lon());
    let total_time = total_distance / airplane.velocity() * 3600.0; // en segundos
    let steps = (total_time / interval).ceil() as usize;
    let fraction_fuel = airplane.fuel() / steps as f64;
    for step in 0..=steps {
        let fraction = step as f64 / steps as f64;
        let (lat, lon) = interpolate(
            start_lat,
            start_lon,
            destination.lat(),
            destination.lon(),
            fraction,
        );
        airplane.set_lat(lat);
        airplane.set_lon(lon);
        let mut rng = rand::thread_rng();
        airplane.set_velocity(airplane.velocity() + rng.gen_range(-3.0..3.0));
        airplane.set_fuel(airplane.fuel() - fraction_fuel);
        if lock.is_poisoned() {
            return Err(());
        }
        send_query(
            &origin,
            &destination,
            "Salida",
            "En curso",
            &airplane,
            &flight_date,
            &departure_hour,
            Arc::clone(&lock),
        )?;
        send_query(
            &destination,
            &origin,
            "Entrada",
            "En curso",
            &airplane,
            &flight_date,
            &departure_hour,
            Arc::clone(&lock),
        )?;
        sleep(Duration::from_secs(1));
    }
    send_query(
        &origin,
        &destination,
        "Salida",
        "Finalizado",
        &airplane,
        &flight_date,
        &departure_hour,
        Arc::clone(&lock),
    )?;
    send_query(
        &destination,
        &origin,
        "Entrada",
        "Finalizado",
        &airplane,
        &flight_date,
        &departure_hour,
        Arc::clone(&lock),
    )?;
    Ok(())
}

fn send_query(
    airport_1: &Airport,
    airport_2: &Airport,
    flight_type: &str,
    state: &str,
    airplane: &Airplane,
    flight_date: &NaiveDate,
    departure_hour: &String,
    lock: Arc<Mutex<StreamOwned<ClientConnection, TcpStream>>>,
) -> Result<(), ()> {
    let query = format!(
        "{} VALUES ('{}', '{}', '{}', '{}', {}, '{}', '{}', {}, {}, {}, {}, '{}')",
        QUERY_INSERT_FLIGHT,
        airport_1.iata(),
        flight_date,
        departure_hour,
        airplane.code(),
        airplane.number(),
        flight_type,
        airport_2.iata(),
        (airplane.velocity() * 10_000.0).round() / 10_000.0,
        (airplane.lat() * 10_000.0).round() / 10_000.0,
        (airplane.lon() * 10_000.0).round() / 10_000.0,
        (airplane.fuel() * 10_000.0).round() / 10_000.0 + 200.0,
        state,
    );
    let query_frame = FrameBuilder::default()
        .query_builder()
        .set_query(&query)
        .unwrap()
        .set_timestamp(Local::now().timestamp())
        .unwrap()
        .build()
        .serialize()
        .unwrap();
    let _ = trade_with_server(Arc::clone(&lock), query_frame)?;
    Ok(())
}
//Calculo de distancias entre 2 puntos latitud longitud + curvatura de tierra
fn haversine(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6371.0; // Radio de la Tierra en km
    let dlat = (lat2 - lat1).to_radians();
    let dlon = (lon2 - lon1).to_radians();
    let a = (dlat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    r * c
}

//Calculo de nuevas distancias segun la fraccion de tiempo que va
fn interpolate(lat1: f64, lon1: f64, lat2: f64, lon2: f64, fraction: f64) -> (f64, f64) {
    let lat = lat1 + (lat2 - lat1) * fraction;
    let lon = lon1 + (lon2 - lon1) * fraction;
    (lat, lon)
}

pub fn get_date_and_hour_now() -> (NaiveDate, String) {
    let now = Local::now();
    let date = now.date_naive();
    let formatted_time = now.format("%H:%M").to_string();
    (date, formatted_time)
}

const FUEL: f64 = 1000.0;
pub fn create_flight(
    lock: Arc<Mutex<StreamOwned<ClientConnection, TcpStream>>>,
    data_client: DataClient,
) {
    show_airports(data_client.get_airports());
    let Some(origin_airport) = data_client.get_airport(&ask_for_option("Origen")) else {
        println!("Codigo de aeropuerto no valido");
        return create_flight(lock, data_client);
    };
    let origin_airport = origin_airport.clone();
    let Some(destination) = data_client.get_airport(&ask_for_option("Destino")) else {
        println!("Codigo de aeropuerto no valido");
        return create_flight(lock, data_client);
    };
    let destination = destination.clone();
    let airline_code = ask_for_option("Código de aerolínea");

    let flight_number: i32 = match ask_for_option("Número de vuelo").parse() {
        Ok(n) => n,
        Err(_) => {
            println!("\nNúmero de vuelo no válido. Reiniciando proceso...");
            return create_flight(lock, data_client);
        }
    };
    let avg_speed: f64 = match ask_for_option("Velocidad").parse() {
        Ok(n) => {
            if n > 0.0 {
                n
            } else {
                println!("\nVelocidad no válida. Reiniciando proceso...");
                return create_flight(lock, data_client);
            }
        }
        Err(_) => {
            println!("\nVelocidad no válida. Reiniciando proceso...");
            return create_flight(lock, data_client);
        }
    };
    let airplane = Airplane::new(
        airline_code,
        flight_number,
        origin_airport.lat(),
        origin_airport.lon(),
        avg_speed,
        FUEL,
    );

    println!(
        "\n\x1b[2m[+] Creando vuelo de {} a {}.\n\x1b[0m",
        origin_airport.iata(),
        destination.iata()
    );

    let (date, formatted_time) = get_date_and_hour_now();
    let lock_aux = Arc::clone(&lock);
    data_client.simulate(Box::new(move || {
        let _ = flight_simulation(
            lock_aux,
            date,
            formatted_time,
            origin_airport,
            destination,
            airplane,
        );
    }));

    interactive_interface(lock, DataClientCall::Another(data_client));
}
