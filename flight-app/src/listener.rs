use crate::app::flight_app::Flight;
use crate::listener::airport_listener::AirportListener;
use crate::listener::date_listener::DateListener;
use crate::listener::flight_listener::FlightListener;

mod airport_listener;
mod date_listener;
mod flight_listener;

/// Acciones que puede realizar el cursor
///
/// - `Click` Se presionó el botón del mouse
/// - `Hover` Se movió el cursor sobre un elemento
/// - `Drag` Se arrastró un elemento
#[derive(PartialEq)]
pub enum CursorAction {
    Click,
    Hover,
    Drag,
}

/// Listener para capturar eventos del mouse
///
/// # Campos
///
/// - `cursor_action` Acción realizada por el cursor
/// - `cursor_pos` Posición del cursor
/// - `airport_picked` Código IATA del aeropuerto seleccionado
/// - `previous_airport` Código IATA del aeropuerto seleccionado anteriormente
/// - `date_picked` Fecha seleccionada
/// - `last_date_picked` Fecha seleccionada anteriormente
pub struct Listener {
    cursor_action: Option<CursorAction>,
    cursor_pos: Option<egui::Pos2>,
    last_update: chrono::NaiveTime,
    flight_listener: FlightListener,
    airport_listener: AirportListener,
    date_listener: DateListener,
}

const UPDATE_INTERVAL: i64 = 2;

impl Default for Listener {
    fn default() -> Self {
        Self {
            cursor_action: None,
            cursor_pos: None,
            last_update: chrono::Local::now().time(),
            flight_listener: Default::default(),
            airport_listener: Default::default(),
            date_listener: Default::default(),
        }
    }
}

impl Listener {
    /// Devuelve la acción realizada por el cursor
    pub fn cursor_action(&self) -> Option<&CursorAction> {
        self.cursor_action.as_ref()
    }

    /// Devuelve la posición [`Pos2`] del cursor
    pub fn cursor_pos(&self) -> Option<egui::Pos2> {
        self.cursor_pos
    }

    /// Devuelve el identificador IATA del [`Aeropuerto`] seleccionado
    pub fn get_airport_selected(&self) -> Option<&String> {
        self.airport_listener.get_airport()
    }

    /// Devuelve una referencia mutable a la fecha seleccionada
    pub fn get_mut_date(&mut self) -> &mut chrono::NaiveDate {
        self.date_listener.get_mut_date()
    }

    /// Devuelve la fecha seleccionada
    pub fn get_date(&self) -> chrono::NaiveDate {
        self.date_listener.get_date()
    }

    /// Devuelve `true` si hubo cambios en el aeropuerto o la fecha seleccionada
    pub fn new_changes(&self) -> bool {
        self.airport_listener.has_changed() || self.date_listener.has_changed()
    }

    pub fn real_time_flights(&self) -> bool {
        self.real_time_updates()
    }

    /// Devuelve `true` si se deben actualizar los datos en tiempo real
    /// Esto sucede si la fecha seleccionada es la de hoy y pasaron UPDATE_INTERVAL segundos desde la última actualización
    fn real_time_updates(&self) -> bool {
        self.date_listener.is_today()
            && self.last_update
                <= chrono::Local::now().time() - chrono::Duration::seconds(UPDATE_INTERVAL)
    }

    pub fn get_flight_update(&mut self) -> Option<(Flight, String, chrono::NaiveDate)> {
        self.flight_listener.get_update()
    }

    pub fn updates_pending(&self) -> bool {
        self.flight_listener.updates_pending()
    }

    pub fn add_flight_update(&mut self, flight: &Flight, iata: String, date: chrono::NaiveDate) {
        self.flight_listener.add_update(flight.clone(), iata, date);
    }

    pub fn set_flight_selected(&mut self, flight: Option<&Flight>) {
        self.flight_listener.set_selected(flight.cloned());
    }

    pub fn get_flight_selected(&mut self) -> Option<&Flight> {
        self.flight_listener.get_selected()
    }

    /// Establece el aeropuerto seleccionado
    ///
    /// Recibe el código IATA del aeropuerto.
    ///
    /// Si es igual al seleccionado actualmente, se deselecciona.
    pub fn set_airport_selected(&mut self, airport: Option<String>) {
        self.airport_listener.set_airport(airport);
    }

    /// Establece la fecha seleccionada
    ///
    /// Recibe una fecha en formato [`NaiveDate`]
    pub fn date(&mut self, date: chrono::NaiveDate) {
        self.date_listener.set_date(date);
    }

    /// Marca como usados los cambios realizados
    pub fn changes_used(&mut self) {
        self.airport_listener.changes_used();
        self.date_listener.changes_used();
        self.last_update = chrono::Local::now().time();
    }
}

impl walkers::Plugin for &mut Listener {
    fn run(&mut self, response: &egui::Response, _: egui::Painter, _: &walkers::Projector) {
        self.cursor_action = if response.dragged() {
            self.cursor_pos = response.interact_pointer_pos();
            Some(CursorAction::Drag)
        } else if response.clicked() {
            self.cursor_pos = response.interact_pointer_pos();
            Some(CursorAction::Click)
        } else if response.hovered() {
            self.cursor_pos = response.hover_pos();
            Some(CursorAction::Hover)
        } else {
            None
        };

        // Usar si se quiere convertir una posición de pantalla a una posición en el mapa:
        // response.interact_pointer_pos().map(|pos| projector.unproject(pos - response.rect.center()));
    }
}
