use crate::app::airport_app::AirportApp;
use crate::app::flight_app::{Flight, FlightStatus};
use crate::listener::Listener;
use crate::ui::map::MapState;
use crate::ui::windows;
use crate::ui::windows::{MY_GREEN, PRIMARY_COLOR, SECONDARY_COLOR};
use eframe::emath::{vec2, Align};
use eframe::epaint::{Color32, Shadow, Stroke};
use egui::{ComboBox, Layout, RichText, Widget, Window};

/// Muestra la información del [`Airport`] seleccionado
///
/// Recibe un [`egui::Ui`], un [`Airport`] y un [`Listener`] para manejar la fecha
pub fn airport_info(
    ui: &mut egui::Ui,
    airport: &mut AirportApp,
    listener: &mut Listener,
    map_state: &mut MapState,
) {
    let style = ui.style_mut();
    style.visuals.selection.bg_fill = SECONDARY_COLOR;
    style.visuals.selection.stroke = Stroke::new(1.0, PRIMARY_COLOR);
    Window::new(
        RichText::new(format!("📍 {}", airport.name()))
            .strong()
            .color(PRIMARY_COLOR),
    )
    .frame(egui::Frame {
        inner_margin: style.spacing.window_margin,
        rounding: style.visuals.window_rounding,
        shadow: Shadow {
            offset: vec2(7.5, 7.5),
            blur: 5.0,
            spread: 0.0,
            color: Color32::from_black_alpha(96),
        },
        fill: SECONDARY_COLOR,
        stroke: Stroke::new(2.0, PRIMARY_COLOR),
        ..Default::default()
    })
    .collapsible(true)
    .resizable(false)
    .title_bar(true)
    .anchor(egui::Align2::LEFT_BOTTOM, [20., -20.])
    .show(ui.ctx(), |ui| {
        ui.horizontal(|ui| {
            ui.label(windows::formatted_text(
                &format!("IATA: {}", airport.iata()),
                false,
            ));
            ui.separator();
            ui.label(windows::formatted_text(
                &format!("Lat: {}", airport.pos().lat()),
                false,
            ));
            ui.separator();
            ui.label(windows::formatted_text(
                &format!("Lon: {}", airport.pos().lon()),
                false,
            ));
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(windows::formatted_text("Fecha:", true));
            if egui_extras::DatePickerButton::new(listener.get_mut_date())
                .show_icon(true)
                .format("%Y-%m-%d")
                .highlight_weekends(false)
                .ui(ui)
                .clicked()
            {
                listener.date(listener.get_date());
            }
        });
        let flights = airport.flights_mut();
        ui.separator();
        schedule(
            flights.arrivals(),
            "Vuelos entrantes:",
            ui,
            "desde",
            listener,
            map_state,
        );
        ui.separator();
        schedule(
            flights.departures(),
            "Vuelos salientes:",
            ui,
            "hacia",
            listener,
            map_state,
        );
    });
}

/// Muestra la información de los vuelos del vector [`Flight`]
///
/// Recibe un vector de [`Flight`], un título y un [`egui::Ui`] para mostrar la información
fn schedule(
    flights: &mut Vec<Flight>,
    title: &str,
    ui: &mut egui::Ui,
    connector: &str,
    listener: &mut Listener,
    map_state: &mut MapState,
) {
    ui.label(windows::formatted_text(title, true).underline());
    if !flights.is_empty() {
        ui.vertical(|ui| {
            for flight in flights {
                ui.with_layout(Layout::left_to_right(Align::Min), |ui: &mut egui::Ui| {
                    let time = flight.time().split(" : ").collect::<Vec<&str>>().join(":");
                    ui.label(format!(
                        "{} --- {} {} {}",
                        time,
                        flight.airplane().id(),
                        connector,
                        flight.other_airport()
                    ));

                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        let mut status = flight.status();
                        ui.add_enabled_ui(
                            !(status == FlightStatus::Ongoing.as_str()
                                || status == FlightStatus::Landed.as_str()
                                || status == FlightStatus::Cancelled.as_str()),
                            |ui| {
                                ComboBox::from_id_salt(format!("status_{}", flight.airplane().id()))
                                    .selected_text(status)
                                    .show_ui(ui, |ui| {
                                        let options = FlightStatus::get();
                                        for option in options.iter().map(|o| o.as_str()) {
                                            ui.selectable_value(&mut status, option, option);
                                        }
                                    })
                            },
                        );
                        if status == FlightStatus::Ongoing.as_str()
                            && ui.add(egui::Button::new("⮊").fill(MY_GREEN)).clicked()
                        {
                            map_state.zoom_in(flight.pos());
                        }
                        if status != flight.status() {
                            flight.set_status(status.to_string());
                            listener.add_flight_update(
                                flight,
                                listener.get_airport_selected().unwrap().clone(),
                                listener.get_date(),
                            );
                        }
                    });
                });
            }
        });
    } else {
        ui.label("No se han encontrado vuelos para la fecha seleccionada.");
    }
}
