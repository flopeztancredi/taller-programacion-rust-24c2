use crate::app::airport_app::AirportApp;
use crate::app::flight_app::FlightCreator;
use crate::ui::windows::{MY_GREEN, MY_RED, PRIMARY_COLOR, SECONDARY_COLOR};
use chrono::Timelike;
use eframe::emath::{vec2, Align};
use eframe::epaint::{Color32, Shadow, Stroke};
use egui::{ComboBox, Layout, RichText, Widget, Window};
use std::collections::HashMap;

pub fn flight_creation(
    ui: &mut egui::Ui,
    flight_creator: &mut FlightCreator,
    airports: &HashMap<String, AirportApp>,
) {
    let is_open = flight_creator.currently_creating();
    if !*is_open {
        let style = (*ui.ctx().style()).clone();
        Window::new("Registrar un nuevo vuelo")
            .frame(egui::Frame {
                inner_margin: style.spacing.window_margin,
                rounding: style.visuals.window_rounding,
                shadow: Shadow {
                    offset: vec2(7.5, 7.5),
                    blur: 5.0,
                    spread: 0.0,
                    color: Color32::from_black_alpha(96),
                },
                fill: PRIMARY_COLOR,
                stroke: Stroke::new(2.0, SECONDARY_COLOR),
                ..Default::default()
            })
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .anchor(egui::Align2::RIGHT_TOP, [-20., 20.])
            .show(ui.ctx(), |ui| {
                if ui
                    .button(RichText::new("(➕) Registrar un nuevo vuelo").color(SECONDARY_COLOR))
                    .clicked()
                {
                    *is_open = true;
                }
            });
        return;
    }

    flight_creation_window(ui, flight_creator, airports);
}

fn flight_creation_window(
    ui: &mut egui::Ui,
    flight_creator: &mut FlightCreator,
    airports: &HashMap<String, AirportApp>,
) {
    let style = (*ui.ctx().style()).clone();
    Window::new("Registro de vuelos")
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
        .collapsible(false)
        .resizable(false)
        .title_bar(true)
        .anchor(egui::Align2::RIGHT_TOP, [-20., 20.])
        .show(ui.ctx(), |ui| {
            ui.with_layout(Layout::left_to_right(Align::Min), |ui: &mut egui::Ui| {
                ui.label("Fecha del vuelo:");
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let today = chrono::Local::now().date_naive();
                    let selected_date = flight_creator.date();
                    if egui_extras::DatePickerButton::new(selected_date)
                        .show_icon(true)
                        .format("%Y-%m-%d")
                        .highlight_weekends(false)
                        .ui(ui)
                        .changed()
                        && *selected_date < today
                    {
                        *selected_date = today + chrono::Duration::days(1);
                        // ui.label("La fecha seleccionada debe ser posterior a la actual.");
                    }
                });
            });
            ui.with_layout(Layout::left_to_right(Align::Min), |ui: &mut egui::Ui| {
                ui.label("IATA del aeropuerto de origen:");
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let destination = flight_creator.see_destination();
                    let origin = flight_creator.origin();
                    ComboBox::from_id_salt("iata_origen".to_string())
                        .selected_text(origin.to_string())
                        .show_ui(ui, |ui| {
                            let airport_iatas = airports.keys().map(|k| k.as_str());
                            for iata in airport_iatas {
                                if iata == destination {
                                    continue;
                                }
                                ui.selectable_value(origin, iata.to_string(), iata);
                            }
                        })
                });
            });
            ui.with_layout(Layout::left_to_right(Align::Min), |ui: &mut egui::Ui| {
                ui.label("IATA del aeropuerto de destino:");
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let origin = flight_creator.see_origin();
                    let destination = flight_creator.destination();
                    ComboBox::from_id_salt("iata_destino".to_string())
                        .selected_text(destination.to_string())
                        .show_ui(ui, |ui| {
                            let airport_iatas = airports.keys().map(|k| k.as_str());
                            for iata in airport_iatas {
                                if iata == origin {
                                    continue;
                                }
                                ui.selectable_value(destination, iata.to_string(), iata);
                            }
                        })
                });
            });
            ui.with_layout(Layout::left_to_right(Align::Min), |ui: &mut egui::Ui| {
                ui.label("Horario de salida:");
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let time = flight_creator.departure_time();
                    let mut hour_buffer = time.hour().to_string();
                    let mut minute_buffer = time.minute().to_string();
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut minute_buffer).desired_width(20.0));
                        ui.label(":");
                        ui.add(egui::TextEdit::singleline(&mut hour_buffer).desired_width(20.0));
                    });
                    if let (Ok(hour), Ok(minute)) =
                        (hour_buffer.parse::<u32>(), minute_buffer.parse::<u32>())
                    {
                        if hour > 23 {
                            // ui.label("La hora debe ser un número entre 0 y 23.");
                        } else if minute > 59 {
                            // ui.label("Los minutos deben ser un número entre 0 y 59.");
                        } else if let Some(new_time) =
                            chrono::NaiveTime::from_hms_opt(hour, minute, 0)
                        {
                            *time = new_time;
                        }
                    } else {
                        println!("{}:{}", hour_buffer, minute_buffer);
                        // ui.label("El número de vuelo debe ser un número entero.");
                    }
                });
            });
            ui.with_layout(Layout::left_to_right(Align::Min), |ui: &mut egui::Ui| {
                ui.label("Código de la aerolínea:");
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    ui.add(
                        egui::TextEdit::singleline(flight_creator.airline_code())
                            .desired_width(80.0),
                    );
                });
            });
            ui.with_layout(Layout::left_to_right(Align::Min), |ui: &mut egui::Ui| {
                ui.label("Número de vuelo:");
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let number = flight_creator.flight_number();
                    let mut buffer = number.to_string();
                    ui.add(egui::TextEdit::singleline(&mut buffer).desired_width(80.0));
                    if let Ok(new_number) = buffer.parse::<i32>() {
                        if new_number < 0 {
                            ui.label("El número de vuelo debe ser un número positivo.");
                        } else {
                            *number = new_number;
                        }
                    } else {
                        // ui.label("El número de vuelo debe ser un número entero.");
                    }
                });
            });
            ui.with_layout(Layout::left_to_right(Align::Min), |ui: &mut egui::Ui| {
                ui.label("Velocidad:");
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let number = flight_creator.speed();
                    let mut buffer = number.to_string();
                    ui.add(egui::TextEdit::singleline(&mut buffer).desired_width(80.0));
                    if let Ok(new_number) = buffer.parse::<f64>() {
                        if new_number < 0.0 {
                            ui.label("La velocidad debe ser un número positivo.");
                        } else {
                            *number = new_number;
                        }
                    } else {
                        // ui.label("La velocidad debe ser un número real.");
                    }
                });
            });
            ui.with_layout(Layout::left_to_right(Align::Min), |ui: &mut egui::Ui| {
                ui.label("Combustible:");
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let number = flight_creator.fuel();
                    let mut buffer = number.to_string();
                    ui.add(egui::TextEdit::singleline(&mut buffer).desired_width(80.0));
                    if let Ok(new_number) = buffer.parse::<f64>() {
                        if new_number < 0.0 {
                            ui.label("El combustible debe ser un número positivo.");
                        } else {
                            *number = new_number;
                        }
                    } else {
                        // ui.label("La velocidad debe ser un número real.");
                    }
                });
            });
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                creation_button(ui, "Registrar", MY_GREEN, flight_creator.can_send()).then(|| {
                    let origin_iata = flight_creator.see_origin();
                    let lat = flight_creator.latitude();
                    *lat = airports.get(&origin_iata).unwrap().pos().lat();
                    let lon = flight_creator.longitude();
                    *lon = airports.get(&origin_iata).unwrap().pos().lon();
                    flight_creator.ready()
                });
                creation_button(ui, "Cancelar", MY_RED, true).then(|| flight_creator.cancel());
            });
        });
}

fn creation_button(ui: &mut egui::Ui, text: &str, fill: Color32, enabled: bool) -> bool {
    ui.add_enabled(enabled, egui::Button::new(text).fill(fill))
        .clicked()
}
