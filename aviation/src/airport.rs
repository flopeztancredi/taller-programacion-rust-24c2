#[derive(Clone)]

pub struct Airport {
    continent: String,
    iata: String,
    name: String,
    longitude: f64,
    latitude: f64,
}

impl Airport {
    pub fn new(
        continent: String,
        iata: String,
        name: String,
        latitude: f64,
        longitude: f64,
    ) -> Self {
        Airport {
            continent,
            iata,
            name,
            longitude,
            latitude,
        }
    }

    pub fn continent(&self) -> &str {
        &self.continent
    }

    pub fn iata(&self) -> &str {
        &self.iata
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn lat(&self) -> f64 {
        self.latitude
    }

    pub fn lon(&self) -> f64 {
        self.longitude
    }

    pub fn set_continent(&mut self, continent: String) {
        self.continent = continent;
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    pub fn set_lat(&mut self, lat: f64) {
        self.latitude = lat;
    }

    pub fn set_lon(&mut self, lon: f64) {
        self.longitude = lon;
    }
}
