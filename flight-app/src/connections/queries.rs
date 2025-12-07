pub fn get_flights_query(airport: &str, date: &str) -> String {
    format!("SELECT codigo_aerolinea, numero_vuelo, tipo, hora, hora_2, aeropuerto_2, velocidad, latitud, longitud, combustible, estado FROM vuelo WHERE aeropuerto = '{airport}' AND dia = '{date}'")
}

pub fn get_airports_query(continent: &str) -> String {
    format!("SELECT continente, iata, nombre, latitud, longitud FROM aeropuerto WHERE continente = '{continent}'")
}

pub fn update_flight_query(
    airport: &str,
    date: &str,
    time: &str,
    air_code: &str,
    flight_num: i32,
    status: &str,
) -> String {
    format!("UPDATE vuelo SET estado = '{status}' WHERE aeropuerto = '{airport}' AND dia = '{date}' AND hora = '{time}' AND codigo_aerolinea = '{air_code}' AND numero_vuelo = {flight_num}")
}

pub fn insert_flight_query(
    date: &str,
    airport: &str,
    airport_2: &str,
    time: &str,
    time_2: &str,
    air_code: &str,
    flight_num: i32,
    flight_type: &str,
    speed: f64,
    lat: f64,
    long: f64,
    fuel: f64,
    status: &str,
) -> String {
    format!("INSERT INTO vuelo (aeropuerto, dia, hora, hora_2, codigo_aerolinea, numero_vuelo, tipo, aeropuerto_2, velocidad, latitud, longitud, combustible, estado) VALUES ('{airport}', '{date}', '{time}', '{time_2}', '{air_code}', {flight_num}, '{flight_type}', '{airport_2}', {speed}, {lat}, {long}, {fuel}, '{status}')")
}
