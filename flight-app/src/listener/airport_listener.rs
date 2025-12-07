#[derive(Default)]
pub struct AirportListener {
    current_airport: Option<String>,
    previous_airport: Option<String>,
}

impl AirportListener {
    pub fn set_airport(&mut self, airport: Option<String>) {
        self.previous_airport = self.current_airport.take();
        self.current_airport = if airport == self.current_airport {
            None
        } else {
            airport
        }
    }

    pub fn get_airport(&self) -> Option<&String> {
        self.current_airport.as_ref()
    }

    pub fn has_changed(&self) -> bool {
        self.current_airport != self.previous_airport
    }

    pub fn changes_used(&mut self) {
        self.previous_airport = self.current_airport.to_owned();
    }
}
