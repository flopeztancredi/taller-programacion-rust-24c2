use crate::connections::trade_with_server;
use crate::simulator::{flight_simulation, get_date_and_hour_now};
use crate::threadpool::{Job, ThreadPool};
use aviation::{parse_airports, Airplane, Airport};
use chrono::Local;
use native_protocol::builder::CQLValue;
use native_protocol::{FrameAdapter, FrameBuilder};
use rustls::{ClientConnection, StreamOwned};
use std::collections::HashMap;
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

pub struct DataClient {
    airports: HashMap<String, Airport>,
    simulator: ThreadPool,
}

const N_FLIGHTS: usize = 40;
const AIRPORTS_QUERY: &str = "SELECT continente, iata, nombre, latitud, longitud FROM aeropuerto";
const CONTINENT: &str = "South America-North America-Europe-Asia-Africa-Oceania-Antarctica";
const QUERY_KEYSPACE_AIRPORTS: &str = "USE airlines;";

impl DataClient {
    pub fn new(size: usize) -> DataClient {
        DataClient {
            airports: HashMap::new(),
            simulator: ThreadPool::new(size),
        }
    }

    pub fn simulate(&self, f: Job) {
        self.simulator.execute(f)
    }
    pub fn set_airports(&mut self, airports: HashMap<String, Airport>) {
        self.airports = airports;
    }

    pub fn get_airport(&self, code: &str) -> Option<&Airport> {
        self.airports.get(code)
    }

    pub fn get_airports(&self) -> &HashMap<String, Airport> {
        &self.airports
    }

    pub fn destroy(self) {
        self.simulator.destroy();
    }
}

pub fn init_data_client(
    lock: Arc<Mutex<StreamOwned<ClientConnection, TcpStream>>>,
) -> Result<DataClient, ()> {
    let airports = get_airports_db(Arc::clone(&lock))?;
    //retorna aeropuertos y vuelos del dia de hoy
    let mut data_client = DataClient::new(N_FLIGHTS);
    data_client.set_airports(airports);
    let data_client = match get_flights_db(Arc::clone(&lock), data_client) {
        Ok(dc) => dc,
        Err(e) => {
            println!("Error: {:?}", e);
            return Err(());
        }
    };
    Ok(data_client)
}

fn get_airports_db(
    lock: Arc<Mutex<StreamOwned<ClientConnection, TcpStream>>>,
) -> Result<HashMap<String, Airport>, ()> {
    let frame_query_use = FrameBuilder::default()
        .query_builder()
        .set_query(QUERY_KEYSPACE_AIRPORTS)
        .unwrap()
        .build()
        .serialize()
        .unwrap();
    let frame_response = trade_with_server(Arc::clone(&lock), frame_query_use)?;
    match FrameAdapter::new(frame_response) {
        FrameAdapter::Result(_) => {}
        _ => {
            return Err(());
        }
    }

    let continent = CONTINENT.split("-").collect::<Vec<&str>>();
    let mut airports = HashMap::new();
    for c in continent {
        let query = format!("{} WHERE continente = '{}'", AIRPORTS_QUERY, c);
        let query_frame = FrameBuilder::default()
            .query_builder()
            .set_query(&query)
            .unwrap()
            .build()
            .serialize()
            .unwrap();
        let frame_response = trade_with_server(Arc::clone(&lock), query_frame)?;
        if let FrameAdapter::Result(result) = FrameAdapter::new(frame_response) {
            let rows = result.get_rows().unwrap();
            let r = parse_airports(rows, Airport::new, &mut airports);
            match r {
                Ok(_) => {}
                Err(e) => {
                    println!("Error: {:?}", e);
                    return Err(());
                }
            }
        }
    }
    Ok(airports)
}

const FLIGHT_QUERY: &str = "SELECT codigo_aerolinea, numero_vuelo, tipo, hora, hora_2, aeropuerto_2, velocidad, latitud, longitud, combustible, estado FROM vuelo";

fn get_flights_db(
    lock: Arc<Mutex<StreamOwned<ClientConnection, TcpStream>>>,
    data_client: DataClient,
) -> Result<DataClient, String> {
    let (date, _) = get_date_and_hour_now();
    for airport in data_client.get_airports().iter() {
        let query = format!(
            "{} WHERE aeropuerto = '{}' AND dia = '{}'",
            FLIGHT_QUERY, airport.0, date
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
        let frame_response = trade_with_server(Arc::clone(&lock), query_frame);
        let frame_response = match frame_response {
            Ok(frame) => frame,
            Err(_) => return Err("Error al obtener vuelos".to_string()),
        };
        if let FrameAdapter::Result(result) = FrameAdapter::new(frame_response) {
            let rows = result.get_rows().unwrap();
            parse_to_sim_flights(Arc::clone(&lock), airport.1.clone(), rows, &data_client)?;
        }
    }
    Ok(data_client)
}

fn parse_to_sim_flights(
    lock: Arc<Mutex<StreamOwned<ClientConnection, TcpStream>>>,
    origin_airport: Airport,
    rows: Vec<Vec<CQLValue>>,
    data_client: &DataClient,
) -> Result<(), String> {
    for row in rows.into_iter() {
        let mut iter = row.iter();
        let airline_code = CQLValue::text(iter.next())?;
        let flight_number = CQLValue::int(iter.next())?;
        let tipo = CQLValue::text(iter.next())?;
        if tipo != "Salida" {
            continue;
        }
        let departure_time = CQLValue::text(iter.next())?;
        let _ = CQLValue::text(iter.next())?;
        let secondary_airport = CQLValue::text(iter.next())?;
        let speed = CQLValue::double(iter.next())?;
        let latitude = CQLValue::double(iter.next())?;
        let longitude = CQLValue::double(iter.next())?;
        let fuel = CQLValue::double(iter.next())?;
        let status = CQLValue::text(iter.next())?;
        if status != "En curso" {
            continue;
        }
        let airplane = Airplane::new(
            airline_code,
            flight_number,
            latitude,
            longitude,
            speed,
            fuel,
        );

        let origin_airport = origin_airport.to_owned().clone();
        if data_client.get_airport(&secondary_airport).is_none() {
            continue;
        }
        let airport_destination = data_client.get_airport(&secondary_airport).unwrap().clone();
        let (date_aux, _) = get_date_and_hour_now();
        let lock_aux = Arc::clone(&lock);
        data_client.simulate(Box::new(move || {
            let _ = flight_simulation(
                lock_aux,
                date_aux,
                departure_time,
                origin_airport,
                airport_destination,
                airplane,
            );
        }));
    }
    Ok(())
}
