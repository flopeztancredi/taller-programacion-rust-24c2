use crate::listener::CursorAction;
use crate::listener::Listener;
use crate::ui::images::{ImageData, ImageType};
use aviation::Airplane;
use walkers::Position;

#[derive(Clone)]
pub struct AirplaneApp {
    airplane: Airplane,
    data: ImageData,
}

impl AirplaneApp {
    /// Crea un nuevo avión
    pub fn new(
        airline_code: String,
        flight_number: i32,
        latitude: f64,
        longitude: f64,
        velocity: f64,
        fuel: f64,
    ) -> Self {
        AirplaneApp {
            airplane: Airplane::new(
                airline_code,
                flight_number,
                latitude,
                longitude,
                velocity,
                fuel,
            ),
            data: ImageData::new(ImageType::_Airplane),
        }
    }

    /// Devuelve una referencia al avión
    pub fn plane(&self) -> &Airplane {
        &self.airplane
    }

    /// Devuelve una referencia mutable al avión
    pub fn plane_mut(&mut self) -> &mut Airplane {
        &mut self.airplane
    }

    /// Devuelve el identificador del vuelo (código de aerolínea y número de vuelo)
    pub fn id(&self) -> String {
        format!("{}{}", self.airplane.code(), self.airplane.number())
    }

    /// Devuelve la posición del avión
    pub fn pos(&self) -> Position {
        Position::from_lat_lon(self.airplane.lat(), self.airplane.lon())
    }

    /// Devuelve la escala de la imagen del avión
    pub fn scale(&self) -> f32 {
        self.data.get_scale().0
    }

    /// Devuelve `true` si el cursor está haciendo click sobre la imagen del aeropuerto
    pub fn is_clicked(&self, listener: &Listener) -> bool {
        self.data.is_interacting(&CursorAction::Click, listener)
    }

    /// Devuelve `true` si el cursor está sobrevolando la imagen del aeropuerto
    pub fn is_hovered(&self, listener: &Listener) -> bool {
        self.data.is_interacting(&CursorAction::Hover, listener)
    }

    /// Devuelve el código de la aerolínea
    pub fn airline_code(&self) -> &str {
        self.airplane.code()
    }

    /// Devuelve el número de vuelo
    pub fn flight_number(&self) -> i32 {
        self.airplane.number()
    }
}

// Setters
impl AirplaneApp {
    pub fn set_rect(&mut self, projector: &walkers::Projector) {
        self.data.rect(self.pos(), projector);
    }
}
