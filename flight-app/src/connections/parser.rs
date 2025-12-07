use crate::app::airplane_app::AirplaneApp;
use crate::app::airport_app::AirportApp;
use crate::app::flight_app::FlightSchedule;
use crate::app::AviationApp;
use crate::connections::parser::FlightType::{Arrival, Departure};
use native_protocol::builder::CQLValue;
use std::fmt::Display;
use std::sync::{Arc, Mutex};

/// Tablas de la base de datos
///
/// - `Flights`: Vuelos(aeropuerto, dia, hora, codigo_aerolinea, numero_vuelo, tipo)
/// - `Airports`: Aeropuertos(continente, IATA, nombre, latitud, longitud)
pub enum Table {
    Flights,
    Airports,
}

/// Tipos de vuelo
pub enum FlightType {
    Arrival,
    Departure,
}

impl Display for FlightType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Arrival => write!(f, "Entrada"),
            Departure => write!(f, "Salida"),
        }
    }
}

/// Parsea los datos de las consultas
pub fn parse(
    rows: Vec<Vec<CQLValue>>,
    columns_count: usize,
    table: &Table,
    airports: Arc<Mutex<AviationApp>>,
    key: Option<&str>,
) -> Result<(), String> {
    if !rows.is_empty() && columns_count != rows.first().unwrap().len() {
        return Err("Columns and rows don't match".to_string());
    }

    match table {
        Table::Flights => {
            if let Some(key) = key {
                parse_flights(rows, airports, key)
            } else {
                Err("Key not found".to_string())
            }
        }
        Table::Airports => parse_airports(rows, airports),
    }
}

/// Parsea los vuelos
fn parse_flights(
    rows: Vec<Vec<CQLValue>>,
    airports: Arc<Mutex<AviationApp>>,
    key: &str,
) -> Result<(), String> {
    let AviationApp::Airport(airports) =
        &mut *airports.lock().map_err(|_| "Couldn't acquire lock")?
    else {
        return Err("Couldn't acquire lock".to_string());
    };
    let Some(airport) = airports.get_mut(key) else {
        return Err("Airport not found".to_string());
    };

    let mut flight_schedule = FlightSchedule::new();
    // codigo_aerolinea, numero_vuelo, tipo, hora, hora_2, aeropuerto_2, velocidad, latitud, longitud, combustible, estado
    for row in rows.into_iter() {
        let mut iter = row.iter();
        let airline_code = CQLValue::text(iter.next())?;
        let flight_number = CQLValue::int(iter.next())?;
        let tipo = CQLValue::text(iter.next())?;
        let flight_type = match tipo.as_str() {
            "Entrada" => Arrival,
            "Salida" => Departure,
            _ => return Err(format!("Invalid flight type: {}", tipo)),
        };
        let departure_time = CQLValue::text(iter.next())?;
        let arrival_time = CQLValue::text(iter.next())?;
        let secondary_airport = CQLValue::text(iter.next())?;
        let speed = CQLValue::double(iter.next())?;
        let latitude = CQLValue::double(iter.next())?;
        let longitude = CQLValue::double(iter.next())?;
        let fuel = CQLValue::double(iter.next())?;
        let status = CQLValue::text(iter.next())?;

        let airplane = AirplaneApp::new(
            airline_code,
            flight_number,
            latitude,
            longitude,
            speed,
            fuel,
        );
        match flight_type {
            Arrival => flight_schedule.add_arrival(
                airplane,
                departure_time,
                arrival_time,
                status,
                secondary_airport,
            ),
            Departure => flight_schedule.add_departure(
                airplane,
                departure_time,
                arrival_time,
                status,
                secondary_airport,
            ),
        }
    }
    airport.set_flights(flight_schedule);
    Ok(())
}

/// Parsea los aeropuertos
fn parse_airports(
    rows: Vec<Vec<CQLValue>>,
    airports: Arc<Mutex<AviationApp>>,
) -> Result<(), String> {
    let AviationApp::Airport(airports) =
        &mut *airports.lock().map_err(|_| "Couldn't acquire lock")?
    else {
        return Err("Couldn't acquire lock".to_string());
    };

    for row in rows.into_iter() {
        let mut iter = row.iter();
        let continent = CQLValue::text(iter.next())?;
        let iata = CQLValue::text(iter.next())?;
        let name = CQLValue::text(iter.next())?;
        let latitude = CQLValue::double(iter.next())?;
        let longitude = CQLValue::double(iter.next())?;

        if let Some(airport) = airports.get_mut(&iata) {
            airport.set_continent(continent);
            airport.set_name(name);
            airport.set_position(latitude, longitude);
        } else {
            airports.insert(
                iata.clone(),
                AirportApp::new(continent, iata, name, latitude, longitude),
            );
        }
    }
    Ok(())
}
