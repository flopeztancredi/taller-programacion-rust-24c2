use crate::app::airport_app::AirportApp;
use crate::app::flight_app::{Flight, FlightStatus};
use crate::app::AviationApp;
use crate::listener::{CursorAction, Listener};
use crate::ui::textures::MapTextures;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::{Arc, Mutex};
use walkers::extras::{Image, Images};
use walkers::{Plugin, Projector};

/// Nivel de zoom a partir del cual se muestran los aeropuertos
const AIRPORT_VIEWING_DISTANCE: f32 = 3.0;

/// Crea un plugin para mostrar los aeropuertos en el mapa
///
/// Recibe un [`Arc<Mutex<AviationApp>>`], el zoom del mapa, un [`Listener`], un [`MapTextures`] y un [`Projector`]
pub fn airports(
    airports: Arc<Mutex<AviationApp>>,
    zoom: f32,
    listener: &mut Listener,
    texture: &MapTextures,
    projector: Option<&Projector>,
) -> impl Plugin {
    if zoom < AIRPORT_VIEWING_DISTANCE {
        return Images::new(Vec::new());
    }

    match airports.lock() {
        Ok(mut aviation) => match &mut *aviation {
            AviationApp::Airport(airports) => {
                process_airports(airports, texture, listener, projector)
            }
            _ => Images::new(Vec::new()),
        },
        _ => Images::new(Vec::new()),
    }
}

/// Procesa los aeropuertos para mostrarlos en el mapa
///
/// Recibe un [`HashMap<String, Airport>`], un [`MapTextures`], un [`Listener`] y un [`Projector`]
///
/// Retorna un [`Images`] con los aeropuertos
///
/// Para cada aeropuerto, establece su imagen de acuerdo a si
/// está seleccionado (clicked) o sobrevolado (hovered)
fn process_airports(
    airports: &mut HashMap<String, AirportApp>,
    texture: &MapTextures,
    listener: &mut Listener,
    projector: Option<&Projector>,
) -> Images {
    let mut expecting_airport = listener
        .cursor_action()
        .is_some_and(|action| action == &CursorAction::Click);
    let images = airports
        .values_mut()
        .map(|airport| {
            if let Some(projector) = projector {
                airport.set_rect(projector);
            }

            let is_selected = listener
                .get_airport_selected()
                .is_some_and(|picked| picked == airport.iata());
            if airport.is_clicked(listener) {
                listener.set_airport_selected(Some(airport.iata().to_string()));
                expecting_airport = false;
            }

            let texture = texture.airport(airport.is_hovered(listener), is_selected);
            let mut image = Image::new(texture.clone(), airport.pos());
            image.scale(airport.scale(), airport.scale());
            image
        })
        .collect();

    // expecting_airport.then(|| listener.set_airport_selected(None));
    Images::new(images)
}

/// Crea un plugin para mostrar los aviones en el mapa
///
/// Recibe un vector de [`Airplane`], un [`MapTextures`] y un [`Projector`]
///
/// Retorna un [`Images`] con los aviones que tienen una posición y un ángulo
pub fn flights(
    airports: &mut HashMap<String, AirportApp>,
    current_airport: &str,
    textures: &MapTextures,
    listener: &mut Listener,
    projector: Option<&Projector>,
) -> impl Plugin {
    let mut images = Vec::new();
    let Some(current_airport) = airports.get_mut(current_airport) else {
        return Images::new(Vec::new());
    };
    let current_airport_pos = current_airport.pos();
    let flight_schedule = current_airport.flights_mut();
    let mut expecting_flight = listener
        .cursor_action()
        .is_some_and(|action| action == &CursorAction::Click);
    flight_images(
        &mut images,
        flight_schedule.departures(),
        textures,
        projector,
        current_airport_pos,
        true,
        listener,
        &mut expecting_flight,
    );
    flight_images(
        &mut images,
        flight_schedule.arrivals(),
        textures,
        projector,
        current_airport_pos,
        false,
        listener,
        &mut expecting_flight,
    );
    expecting_flight.then(|| listener.set_flight_selected(None));
    Images::new(images)
}

fn flight_images(
    images: &mut Vec<Image>,
    flights: &mut [Flight],
    textures: &MapTextures,
    projector: Option<&Projector>,
    current_airport: walkers::Position,
    is_departure: bool,
    listener: &mut Listener,
    expecting_flight: &mut bool,
) {
    flights.iter_mut().for_each(|flight| {
        if flight.status() == FlightStatus::Ongoing.as_str() {
            // Calculate angle
            let angle = if is_departure {
                calculate_angle(current_airport, flight.airplane().pos())
            } else {
                calculate_angle(flight.airplane().pos(), current_airport)
            };

            if let Some(projector) = projector {
                flight.airplane_mut().set_rect(projector);
            }

            let is_selected = listener
                .get_flight_selected()
                .is_some_and(|selected| selected.airplane().id() == flight.airplane().id());
            if is_selected {
                listener.set_flight_selected(Some(flight));
            }
            if flight.airplane().is_clicked(listener) {
                listener.set_flight_selected(Some(flight));
                *expecting_flight = false;
            }

            let texture = textures.airplane(flight.airplane().is_hovered(listener), is_selected);
            let mut image = Image::new(texture.clone(), flight.pos());
            image.angle(angle as f32);
            image.scale(flight.airplane().scale(), flight.airplane().scale());
            images.push(image);
        }
    });
}

/// Calcula el ángulo entre dos posiciones, en radianes
fn calculate_angle(origin: walkers::Position, destination: walkers::Position) -> f64 {
    let lat1_rad = origin.lat().to_radians();
    let lon1_rad = origin.lon().to_radians();
    let lat2_rad = destination.lat().to_radians();
    let lon2_rad = destination.lon().to_radians();

    let dx = lon2_rad - lon1_rad;
    let dy = lat2_rad - lat1_rad;

    let mut angle_rad = dy.atan2(dx);
    angle_rad = -angle_rad;

    if angle_rad < 0.0 {
        angle_rad += 2.0 * PI;
    }
    angle_rad
}
