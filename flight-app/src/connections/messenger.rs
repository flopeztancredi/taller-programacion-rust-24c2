use super::parser::{self, FlightType, Table};
use crate::app::AviationApp;
use crate::connections::queries;
use native_protocol::adapter::ResultAdapter;
use native_protocol::builder::ConsistencyLvl;
use native_protocol::{builder::ResultKind, FrameAdapter, FrameBuilder};
use rustls::{ClientConnection, StreamOwned};
use std::io::Write;
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

pub const CONSISTENCY_ERR: &str = "No se cumplió el nivel de consistencia";

/// Estructura para manejar las conexiones
///
/// # Campos
///
/// - `stream`: Flujo de datos
/// - `airports`: Aeropuertos
pub struct Messenger {
    stream: Arc<Mutex<StreamOwned<ClientConnection, TcpStream>>>,
    airports: Arc<Mutex<AviationApp>>,
}

impl Messenger {
    /// Crea un nuevo manejador de conexiones
    pub fn new(
        stream: Arc<Mutex<StreamOwned<ClientConnection, TcpStream>>>,
        airports: Arc<Mutex<AviationApp>>,
    ) -> Self {
        Messenger { stream, airports }
    }

    /// Obtiene los aeropuertos
    pub fn get_airports(self) -> Result<(), String> {
        let stream = &mut *self.stream.lock().map_err(|_| "Couldn't acquire lock")?;
        let queries = [
            queries::get_airports_query("North America"),
            queries::get_airports_query("South America"),
            queries::get_airports_query("Europe"),
            queries::get_airports_query("Africa"),
            queries::get_airports_query("Asia"),
            queries::get_airports_query("Oceania"),
            queries::get_airports_query("Antarctica"),
        ];
        for query in queries.iter() {
            Self::handle_query(
                stream,
                Arc::clone(&self.airports),
                query.to_string(),
                Table::Airports,
                None,
            )?;
        }
        Ok(())
    }

    pub fn set_consistency(self, consistency_lvl: ConsistencyLvl) -> Result<(), String> {
        let stream = &mut *self.stream.lock().map_err(|_| "Couldn't acquire lock")?;
        Self::handle_query(
            stream,
            self.airports,
            format!("CONSISTENCY {consistency_lvl}"),
            Table::Flights,
            None,
        )
    }

    /// Obtiene los vuelos de un aeropuerto en una fecha
    pub fn get_flights(self, airport: String, date: chrono::NaiveDate) -> Result<(), String> {
        let stream = &mut *self.stream.lock().map_err(|_| "Couldn't acquire lock")?;
        Self::handle_query(
            stream,
            self.airports,
            queries::get_flights_query(&airport, &date.to_string()),
            Table::Flights,
            Some(&airport),
        )
    }

    pub fn update_flight(
        self,
        airport: String,
        status: String,
        date: chrono::NaiveDate,
        time: String,
        air_code: String,
        flight_num: i32,
    ) -> Result<(), String> {
        println!("Actualizando vuelo");
        let stream = &mut *self.stream.lock().map_err(|_| "Couldn't acquire lock")?;
        Self::handle_query(
            stream,
            self.airports,
            queries::update_flight_query(
                &airport,
                &date.to_string(),
                &time,
                &air_code,
                flight_num,
                &status,
            ),
            Table::Flights,
            Some(&airport),
        )
    }

    pub fn insert_flight(
        &self,
        date: chrono::NaiveDate,
        airport: String,
        airport_2: String,
        time: String,
        time_2: String,
        air_code: String,
        flight_num: i32,
        speed: f64,
        lat: f64,
        long: f64,
        fuel: f64,
        status: String,
    ) -> Result<(), String> {
        println!("Insertando vuelo");
        let stream = &mut *self.stream.lock().map_err(|_| "Couldn't acquire lock")?;
        Self::handle_query(
            stream,
            Arc::clone(&self.airports),
            queries::insert_flight_query(
                &date.to_string(),
                &airport,
                &airport_2,
                &time,
                &time_2,
                &air_code,
                flight_num,
                &FlightType::Departure.to_string(),
                speed,
                lat,
                long,
                fuel,
                &status,
            ),
            Table::Flights,
            Some(&airport),
        )?;
        Self::handle_query(
            stream,
            Arc::clone(&self.airports),
            queries::insert_flight_query(
                &date.to_string(),
                &airport_2,
                &airport,
                &time,
                &time_2,
                &air_code,
                flight_num,
                &FlightType::Arrival.to_string(),
                speed,
                lat,
                long,
                fuel,
                &status,
            ),
            Table::Flights,
            Some(&airport_2),
        )
    }

    pub fn handle_query(
        stream: &mut StreamOwned<ClientConnection, TcpStream>,
        airports: Arc<Mutex<AviationApp>>,
        query: String,
        table: Table,
        key: Option<&str>,
    ) -> Result<(), String> {
        // Send QUERY
        Self::send_query(stream, &query)?;

        // Receive RESULT
        let result_adapter = Self::receive_result(stream)?;

        match result_adapter.kind() {
            ResultKind::Rows => Self::parse_result(result_adapter, table, airports, key),
            ResultKind::Void => Ok(()),
            ResultKind::SetKeyspace => Ok(()),
            _ => Err("Expected Rows or Void Result".to_string()),
        }
    }

    fn parse_result(
        result_adapter: ResultAdapter,
        table: Table,
        airports: Arc<Mutex<AviationApp>>,
        key: Option<&str>,
    ) -> Result<(), String> {
        // Parse rows
        let rows = result_adapter.get_rows().map_err(|_| "Couldn't get rows")?;
        let columns = result_adapter
            .get_columns()
            .map_err(|_| "Couldn't get columns")?;
        parser::parse(rows, columns.len(), &table, airports, key)
    }

    /// Envía una consulta al servidor
    fn send_query(
        stream: &mut StreamOwned<ClientConnection, TcpStream>,
        query: &str,
    ) -> Result<(), String> {
        // Send QUERY
        let mut frame = FrameBuilder::default()
            .query_builder()
            .set_query(query)
            .map_err(|_| "Failed to set query".to_string())?
            .build();
        let serialized = frame.serialize().map_err(|_| "Failed to serialize frame")?;
        stream
            .write(&serialized)
            .map_err(|_| "Failed to write to stream")?;
        Ok(())
    }

    /// Recibe un resultado del servidor
    fn receive_result(
        stream: &mut StreamOwned<ClientConnection, TcpStream>,
    ) -> Result<ResultAdapter, String> {
        // Receive RESULT
        let response =
            native_protocol::deserialize(stream).map_err(|_| "Failed to deserialize frame")?;
        let adapter = FrameAdapter::new(response);
        match adapter {
            FrameAdapter::Result(result) => Ok(result),
            FrameAdapter::Error(e) => {
                if e.error_message() == CONSISTENCY_ERR {
                    Err(e.error_message().to_string())
                } else {
                    Err(format!(
                        "Expected RESULT frame, received error: {}",
                        e.error_message()
                    ))
                }
            }
            _ => Err(format!("Expected RESULT frame, received: {adapter:?}")),
        }
    }
}
