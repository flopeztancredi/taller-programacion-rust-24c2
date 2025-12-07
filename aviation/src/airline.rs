/// Estructura para almacenar la información de una aerolínea
///
/// # Campos
///
/// - `name`: Nombre de la aerolínea
/// - `code`: Código IATA de la aerolínea
/// - `country`: País de origen de la aerolínea
pub struct Airline {
    _name: String,
    _code: String,
    _country: String,
}

impl Airline {
    /// Crea una nueva aerolínea
    pub fn _new(name: String, code: String, country: String) -> Self {
        Airline {
            _name: name,
            _code: code,
            _country: country,
        }
    }

    /// Devuelve el nombre de la aerolínea
    pub fn _name(&self) -> &str {
        &self._name
    }

    /// Devuelve el código IATA de la aerolínea
    pub fn _code(&self) -> &str {
        &self._code
    }

    /// Devuelve el país de origen de la aerolínea
    pub fn _country(&self) -> &str {
        &self._country
    }
}
