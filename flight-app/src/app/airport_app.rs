use crate::app::flight_app::{Flight, FlightSchedule};
use crate::listener::{CursorAction, Listener};
use crate::ui::images::{ImageData, ImageType};
use aviation::Airport;
use walkers::{Position, Projector};

/// Estructura para almacenar los datos de un aeropuerto
///
/// # Campos
///
/// - `continent`: Continente al que pertenece el aeropuerto
/// - `iata`: Código IATA del aeropuerto
/// - `name`: Nombre del aeropuerto
/// - `position`: Posición del aeropuerto
/// - `data`: Datos de la imagen del aeropuerto
/// - `flights`: Horario de vuelos del aeropuerto
pub struct AirportApp {
    airport: Airport,
    data: ImageData,
    flights: FlightSchedule,
}

impl AirportApp {
    /// Crea un nuevo aeropuerto
    pub fn new(continent: String, iata: String, name: String, lat: f64, lon: f64) -> Self {
        AirportApp {
            airport: Airport::new(continent, iata, name, lat, lon),
            data: ImageData::new(ImageType::Airport),
            flights: FlightSchedule::new(),
        }
    }

    /// Devuelve el continente al que pertenece el aeropuerto
    pub fn _continent(&self) -> &str {
        self.airport.continent()
    }

    /// Devuelve el código IATA del aeropuerto
    pub fn iata(&self) -> &str {
        self.airport.iata()
    }

    /// Devuelve el nombre del aeropuerto
    pub fn name(&self) -> &str {
        self.airport.name()
    }

    /// Devuelve la posición del aeropuerto
    pub fn pos(&self) -> Position {
        Position::from_lat_lon(self.airport.lat(), self.airport.lon())
    }

    /// Devuelve la escala de la imagen del aeropuerto
    pub fn scale(&self) -> f32 {
        self.data.get_scale().0
    }

    /// Devuelve una referencia al itinerario de vuelos del aeropuerto en forma de [`FlightSchedule`]
    pub fn _flights(&self) -> &FlightSchedule {
        &self.flights
    }

    /// Devuelve una referencia mutable al itinerario de vuelos del aeropuerto en forma de [`FlightSchedule`]
    pub fn flights_mut(&mut self) -> &mut FlightSchedule {
        &mut self.flights
    }

    /// Devuelve `true` si el cursor está haciendo click sobre la imagen del aeropuerto
    pub fn is_clicked(&self, listener: &Listener) -> bool {
        self.data.is_interacting(&CursorAction::Click, listener)
    }

    /// Devuelve `true` si el cursor está sobrevolando la imagen del aeropuerto
    pub fn is_hovered(&self, listener: &Listener) -> bool {
        self.data.is_interacting(&CursorAction::Hover, listener)
    }

    pub fn find_flight(&self, id: &str) -> Option<&Flight> {
        self.flights.find(id)
    }
}

// Setters
impl AirportApp {
    /// Establece el continente al que pertenece el aeropuerto
    pub fn set_continent(&mut self, continent: String) {
        self.airport.set_continent(continent);
    }

    /// Establece el nombre del aeropuerto
    pub fn set_name(&mut self, name: String) {
        self.airport.set_name(name);
    }

    /// Establece la posición del aeropuerto
    pub fn set_position(&mut self, lat: f64, lon: f64) {
        self.airport.set_lat(lat);
        self.airport.set_lon(lon);
    }

    /// Establece el itinerario de vuelos del aeropuerto
    pub fn set_flights(&mut self, flights: FlightSchedule) {
        self.flights = flights;
    }

    /// Establece la imagen del aeropuerto
    pub fn set_rect(&mut self, projector: &Projector) {
        self.data.rect(self.pos(), projector);
    }
}
