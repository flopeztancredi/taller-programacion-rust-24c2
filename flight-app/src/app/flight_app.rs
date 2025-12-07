use crate::app::airplane_app::AirplaneApp;
use chrono::NaiveTime;

pub enum FlightStatus {
    Programmed,
    Ongoing,
    Delayed,
    Landed,
    Cancelled,
}

impl FlightStatus {
    pub fn get() -> Vec<FlightStatus> {
        vec![
            FlightStatus::Programmed,
            FlightStatus::Delayed,
            FlightStatus::Cancelled,
        ]
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            FlightStatus::Programmed => "Programado",
            FlightStatus::Ongoing => "En curso",
            FlightStatus::Delayed => "Demorado",
            FlightStatus::Cancelled => "Cancelado",
            FlightStatus::Landed => "Finalizado",
        }
    }
}

/// Estructura para almacenar los datos de un vuelo
///
/// # Campos
///
/// - `airplane`: Avión del vuelo
/// - `time`: Hora del vuelo
#[derive(Clone)]
pub struct Flight {
    airplane: AirplaneApp,
    // flight_data: FlightData,
    departure_time: String,
    arrival_time: String,
    status: String,
    other_airport: String,
}

impl Flight {
    /// Crea un nuevo vuelo
    pub fn new(
        airplane: AirplaneApp,
        departure_time: String,
        arrival_time: String,
        status: String,
        other_airport: String,
    ) -> Self {
        Flight {
            airplane,
            departure_time,
            arrival_time,
            status,
            other_airport,
        }
    }

    /// Devuelve el avión [`AirplaneApp`] del vuelo
    pub fn airplane(&self) -> &AirplaneApp {
        &self.airplane
    }

    pub fn airplane_mut(&mut self) -> &mut AirplaneApp {
        &mut self.airplane
    }

    /// Devuelve la hora del vuelo
    pub fn time(&self) -> &str {
        &self.departure_time
    }

    pub fn arrival_time(&self) -> &str {
        &self.arrival_time
    }

    /// Devuelve el otro aeropuerto (puede ser el aeropuerto del que viene o al que va)
    pub fn other_airport(&self) -> &str {
        &self.other_airport
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn pos(&self) -> walkers::Position {
        self.airplane.pos()
    }

    pub fn set_status(&mut self, status: String) {
        self.status = status;
    }
}

/// Estructura para almacenar el horario de vuelos de un aeropuerto
///
/// # Campos
///
/// - `arrivals`: Vector con los vuelos de llegada
/// - `departures`: Vector con los vuelos de salida
#[derive(Default)]
pub struct FlightSchedule {
    arrivals: Vec<Flight>,
    departures: Vec<Flight>,
}

impl FlightSchedule {
    /// Crea un nuevo horario de vuelos
    pub fn new() -> Self {
        FlightSchedule {
            arrivals: Vec::new(),
            departures: Vec::new(),
        }
    }

    /// Añade un vuelo de llegada, con su avión y hora
    pub fn add_arrival(
        &mut self,
        airplane: AirplaneApp,
        departure_time: String,
        arrival_time: String,
        status: String,
        from: String,
    ) {
        self.arrivals.push(Flight::new(
            airplane,
            departure_time,
            arrival_time,
            status,
            from,
        ));
    }

    /// Añade un vuelo de salida, con su avión y hora
    pub fn add_departure(
        &mut self,
        airplane: AirplaneApp,
        departure_time: String,
        arrival_time: String,
        status: String,
        to: String,
    ) {
        self.departures.push(Flight::new(
            airplane,
            departure_time,
            arrival_time,
            status,
            to,
        ));
    }

    /// Devuelve los vuelos de llegada
    pub fn arrivals(&mut self) -> &mut Vec<Flight> {
        &mut self.arrivals
    }

    /// Devuelve los vuelos de salida
    pub fn departures(&mut self) -> &mut Vec<Flight> {
        &mut self.departures
    }

    pub fn _see_arrivals(&self) -> &Vec<Flight> {
        &self.arrivals
    }

    pub fn _see_departures(&self) -> &Vec<Flight> {
        &self.departures
    }

    pub fn find(&self, id: &str) -> Option<&Flight> {
        self.arrivals
            .iter()
            .find(|flight| flight.airplane().id() == id)
            .or_else(|| {
                self.departures
                    .iter()
                    .find(|flight| flight.airplane().id() == id)
            })
    }
}

pub struct FlightCreator {
    origin: String,
    destination: String,
    date: chrono::NaiveDate,
    departure_time: NaiveTime,
    arrival_time: NaiveTime,
    airline_code: String,
    flight_number: i32,
    speed: f64,
    latitude: f64,
    longitude: f64,
    fuel: f64,
    status: String,
    currently_creating: bool,
    ready_to_create: bool,
}

impl Default for FlightCreator {
    fn default() -> Self {
        FlightCreator {
            origin: String::new(),
            destination: String::new(),
            date: chrono::Local::now().date_naive() + chrono::Duration::days(1),
            departure_time: chrono::Local::now().time(),
            arrival_time: chrono::Local::now().time(),
            airline_code: String::new(),
            flight_number: 0,
            speed: 0.0,
            latitude: 0.0,
            longitude: 0.0,
            fuel: 0.0,
            status: FlightStatus::Programmed.as_str().to_string(),
            currently_creating: false,
            ready_to_create: false,
        }
    }
}

impl FlightCreator {
    pub fn origin(&mut self) -> &mut String {
        &mut self.origin
    }

    pub fn destination(&mut self) -> &mut String {
        &mut self.destination
    }

    pub fn date(&mut self) -> &mut chrono::NaiveDate {
        &mut self.date
    }

    pub fn departure_time(&mut self) -> &mut NaiveTime {
        &mut self.departure_time
    }

    pub fn _arrival_time(&mut self) -> &mut NaiveTime {
        &mut self.arrival_time
    }

    pub fn airline_code(&mut self) -> &mut String {
        &mut self.airline_code
    }

    pub fn flight_number(&mut self) -> &mut i32 {
        &mut self.flight_number
    }

    pub fn speed(&mut self) -> &mut f64 {
        &mut self.speed
    }

    pub fn latitude(&mut self) -> &mut f64 {
        &mut self.latitude
    }

    pub fn longitude(&mut self) -> &mut f64 {
        &mut self.longitude
    }

    pub fn fuel(&mut self) -> &mut f64 {
        &mut self.fuel
    }

    pub fn _status(&mut self) -> &mut String {
        &mut self.status
    }

    pub fn see_origin(&self) -> String {
        self.origin.clone()
    }

    pub fn see_destination(&self) -> String {
        self.destination.clone()
    }

    pub fn ready(&mut self) {
        self.ready_to_create = true;
        self.currently_creating = false;
    }

    pub fn can_send(&self) -> bool {
        let empty_string =
            self.origin.is_empty() || self.destination.is_empty() || self.airline_code.is_empty();
        let zero_values = self.flight_number == 0 || self.speed == 0.0 || self.fuel == 0.0;
        let too_many_characters = self.airline_code.len() > 6;
        !empty_string && !zero_values && !too_many_characters
    }

    pub fn is_ready(&self) -> bool {
        self.ready_to_create
    }

    pub fn unpack(
        &mut self,
    ) -> (
        chrono::NaiveDate,
        String,
        String,
        String,
        String,
        String,
        i32,
        f64,
        f64,
        f64,
        f64,
        String,
    ) {
        (
            self.date,
            self.origin.clone(),
            self.destination.clone(),
            self.departure_time.format("%H:%M").to_string(),
            self.arrival_time.format("%H:%M").to_string(),
            self.airline_code.clone(),
            self.flight_number,
            self.speed,
            self.latitude,
            self.longitude,
            self.fuel,
            self.status.clone(),
        )
    }

    pub fn cancel(&mut self) {
        self.origin.clear();
        self.destination.clear();
        self.date = chrono::Local::now().date_naive() + chrono::Duration::days(1);
        self.departure_time = chrono::Local::now().time();
        self.arrival_time = chrono::Local::now().time();
        self.airline_code.clear();
        self.flight_number = 0;
        self.speed = 0.0;
        self.latitude = 0.0;
        self.longitude = 0.0;
        self.fuel = 0.0;
        self.status = FlightStatus::Programmed.as_str().to_string();
        self.currently_creating = false;
        self.ready_to_create = false;
    }

    pub fn currently_creating(&mut self) -> &mut bool {
        &mut self.currently_creating
    }
}
