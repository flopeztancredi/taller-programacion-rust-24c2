use crate::app::flight_app::Flight;

#[derive(Default)]
pub struct FlightListener {
    pending: Vec<(Flight, String, chrono::NaiveDate)>,
    selected_flight: Option<Flight>,
}

impl FlightListener {
    pub fn updates_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn get_update(&mut self) -> Option<(Flight, String, chrono::NaiveDate)> {
        self.pending.pop()
    }

    pub fn add_update(&mut self, flight: Flight, iata: String, date: chrono::NaiveDate) {
        self.pending.push((flight, iata, date));
    }

    pub fn set_selected(&mut self, flight: Option<Flight>) {
        self.selected_flight = flight;
    }

    pub fn get_selected(&mut self) -> Option<&Flight> {
        self.selected_flight.as_ref()
    }
}
