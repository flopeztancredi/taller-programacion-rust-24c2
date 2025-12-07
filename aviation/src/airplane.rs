/// Estructura para almacenar la información de un avión
///
/// # Campos
///
/// - `airline_code`: Código IATA de la aerolínea
/// - `flight_number`: Número de vuelo
/// - `_position`: Posición del avión
/// - `_velocity`: Velocidad del avión
#[derive(Clone)]
pub struct Airplane {
    airline_code: String,
    flight_number: i32,
    latitude: f64,
    longitude: f64,
    velocity: f64,
    fuel: f64,
}

impl Airplane {
    /// Crea un nuevo avión
    pub fn new(
        airline_code: String,
        flight_number: i32,
        latitude: f64,
        longitude: f64,
        velocity: f64,
        fuel: f64,
    ) -> Self {
        Self {
            airline_code,
            flight_number,
            latitude,
            longitude,
            velocity,
            fuel,
        }
    }

    /// Devuelve el nombre del avión
    pub fn name(&self) -> String {
        format!("{}{}", self.airline_code, self.flight_number)
    }

    pub fn code(&self) -> &str {
        &self.airline_code
    }

    pub fn number(&self) -> i32 {
        self.flight_number
    }

    pub fn fuel(&self) -> f64 {
        self.fuel
    }

    pub fn lat(&self) -> f64 {
        self.latitude
    }

    pub fn lon(&self) -> f64 {
        self.longitude
    }
    /// Devuelve la velocidad del avión, si la tiene
    pub fn velocity(&self) -> f64 {
        self.velocity
    }
}

// Setters
impl Airplane {
    /// Establece la latitud del avión
    pub fn set_lat(&mut self, lat: f64) {
        self.latitude = lat;
    }

    /// Establece la longitud del avión
    pub fn set_lon(&mut self, lon: f64) {
        self.longitude = lon;
    }

    /// Establece la velocidad del avión
    pub fn set_velocity(&mut self, velocity: f64) {
        self.velocity = velocity;
    }

    /// Establece el combustible del avión
    pub fn set_fuel(&mut self, fuel: f64) {
        self.fuel = fuel;
    }

    /// Establece el número de vuelo del avión
    pub fn set_number(&mut self, number: i32) {
        self.flight_number = number;
    }

    /// Establece el código de la aerolínea del avión
    pub fn set_code(&mut self, code: String) {
        self.airline_code = code;
    }
}
