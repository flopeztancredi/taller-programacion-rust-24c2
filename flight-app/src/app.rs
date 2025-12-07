pub(crate) mod airplane_app;
pub(crate) mod airport_app;
pub mod flight_app;

use crate::app::flight_app::FlightCreator;
use crate::connections::{Manager, Query};
use crate::listener::Listener;
use crate::ui::map::MapState;
use crate::ui::windows::{airport_information, flight_creator, flight_information, zoom};
use crate::ui::{plugins, styles};
use airport_app::AirportApp;
use aviation::{Airline, Airplane};
use egui::{Ui, Widget};
use native_protocol::builder::ConsistencyLvl;
use std::collections::HashMap;
use std::error::Error;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use walkers::Map;

pub enum AviationApp {
    Airport(HashMap<String, AirportApp>),
    _Airplane(Vec<Airplane>),
    _Airline(Vec<Airline>),
}

/// Estado de la aplicación
///
/// # Campos
///
/// - `map`: Estado del mapa
/// - `airports`: Aeropuertos
/// - `tx`: Canal de comunicación con el hilo de las conexiones
/// - `listener`: Listener de eventos
pub struct AppState {
    map: MapState,
    airports: Arc<Mutex<AviationApp>>,
    tx: Sender<Query>,
    listener: Listener,
    flight_creator: FlightCreator,
}

impl AppState {
    /// Crea un nuevo estado de la aplicación.
    ///
    /// Recibe un [`eframe::CreationContext`] y una lista de direcciones
    ///
    /// Devuelve un [`Result`] con el estado de la aplicación o un error, si lo hubo
    pub fn new(
        cc: &eframe::CreationContext,
        addresses: Vec<String>,
    ) -> Result<Self, Box<dyn Error>> {
        let airports = Arc::new(Mutex::new(AviationApp::Airport(HashMap::new())));
        let tx = Manager::new(addresses, Arc::clone(&airports)).run();
        Ok(Self {
            map: MapState::new(cc)?,
            airports,
            tx,
            listener: Listener::default(),
            flight_creator: FlightCreator::default(),
        })
    }

    fn send_queries(&mut self) {
        // Si cambió el aeropuerto o la fecha seleccionada, se envía una consulta
        if let Some(airport_iata) = self.listener.get_airport_selected() {
            let iata = airport_iata.to_string();
            if self.listener.new_changes() {
                // Solamente si se cambió la fecha o el aeropuerto
                let _ = self.tx.send(Query::Flights(
                    iata.clone(),
                    *self.listener.get_mut_date(),
                    ConsistencyLvl::Quorum,
                ));
                self.listener.changes_used();
            } else if self.listener.real_time_flights() {
                // Si se están mostrando aviones
                let _ = self.tx.send(Query::Flights(
                    iata.clone(),
                    *self.listener.get_mut_date(),
                    ConsistencyLvl::One,
                ));
                self.listener.changes_used();
            }
        }

        // Si hay aviones por actualizar, se envía una consulta
        while self.listener.updates_pending() {
            if let Some((flight, iata, date)) = self.listener.get_flight_update() {
                let _ = self.tx.send(Query::UpdateFlight(
                    iata,
                    date,
                    flight.airplane().airline_code().to_string(),
                    flight.airplane().flight_number(),
                    flight.time().to_string(),
                    flight.status().to_string(),
                ));
            }
        }

        // Si se creó un vuelo, se envía una consulta
        if self.flight_creator.is_ready() {
            let (
                date,
                airport,
                airport_2,
                time,
                time_2,
                air_code,
                flight_num,
                speed,
                lat,
                long,
                fuel,
                status,
            ) = self.flight_creator.unpack();
            let _ = self.tx.send(Query::CreateFlight(
                date, airport, airport_2, time, time_2, air_code, flight_num, speed, lat, long,
                fuel, status,
            ));
            self.flight_creator.cancel();
        }
    }

    fn load_map(&mut self, ui: &mut Ui) {
        // Cargar el mapa
        let zoom_level = self.map.memory.zoom();
        let mut map = Map::new(
            Some(&mut self.map.tiles),
            &mut self.map.memory,
            self.map.my_position,
        );

        // Agregar los aeropuertos
        map = map.with_plugin(plugins::airports(
            Arc::clone(&self.airports),
            zoom_level,
            &mut self.listener,
            &self.map.textures,
            self.map.projector.as_ref(),
        ));

        // Agregar vuelos en curso, si hay
        if let Some(airport) = self.listener.get_airport_selected().cloned() {
            let AviationApp::Airport(airports) = &mut *self.airports.lock().unwrap() else {
                return;
            };
            map = map.with_plugin(plugins::flights(
                airports,
                &airport,
                &self.map.textures,
                &mut self.listener,
                self.map.projector.as_ref(),
            ));
        }

        // Agregar el listener
        map = map.with_plugin(&mut self.listener);

        // Actualiza el proyector del mapa
        let response = map
            .ui(ui)
            .on_hover_and_drag_cursor(egui::CursorIcon::Crosshair);
        self.map.update_projector(response.rect);
    }
}

impl eframe::App for AppState {
    /// Actualiza el estado de la aplicación
    ///
    /// Muestra el mapa y los aeropuertos
    ///
    /// Si se hizo click en un aeropuerto, se envía una consulta al hilo de conexiones y se
    /// muestra la información del aeropuerto, junto con los vuelos del día seleccionado
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.send_queries();

        egui::CentralPanel::default()
            .frame(egui::Frame::default())
            .show(ctx, |ui| {
                styles::ui_style(ui);

                // Cargar el mapa
                self.load_map(ui);

                // Ventana para manejar el zoom
                zoom::zoom(ui, &mut self.map.memory);

                // Ventana para crear aviones
                if let AviationApp::Airport(airports) = &mut *self.airports.lock().unwrap() {
                    flight_creator::flight_creation(ui, &mut self.flight_creator, airports);
                }

                // Ventana para mostrar la información de un aeropuerto
                let flight = self.listener.get_flight_selected().cloned();
                if let Some(selected) = self.listener.get_airport_selected() {
                    let AviationApp::Airport(airports) = &mut *self.airports.lock().unwrap() else {
                        return;
                    };
                    let airport = airports.get(selected).unwrap();
                    if let Some(flight) = flight {
                        if let Some(updated_flight) = airport.find_flight(&flight.airplane().id()) {
                            flight_information::flight_info(ui, updated_flight);
                        }
                    }
                    airport_information::airport_info(
                        ui,
                        airports.get_mut(selected).unwrap(),
                        &mut self.listener,
                        &mut self.map,
                    );
                }
            });
        ctx.request_repaint();
    }
}
