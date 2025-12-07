use crate::app::flight_app::Flight;
use crate::ui::windows::{PRIMARY_COLOR, SECONDARY_COLOR};
use eframe::emath::vec2;
use eframe::epaint::{Color32, Shadow, Stroke};
use egui::{RichText, Window};

pub fn flight_info(ui: &mut egui::Ui, flight: &Flight) {
    let style = (*ui.ctx().style()).clone();
    Window::new(
        RichText::new(format!("✈   {}", flight.airplane().id()))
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
    .anchor(egui::Align2::LEFT_TOP, [20., 20.])
    .show(ui.ctx(), |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label("Velocidad:");
                ui.label("Combustible:");
                ui.label("Latitud:");
                ui.label("Longitud:");
            });
            ui.vertical(|ui| {
                ui.label(format!("{} km/h", flight.airplane().plane().velocity()));
                ui.label(format!("{} litros", flight.airplane().plane().fuel()));
                ui.label(format!("{}", flight.airplane().plane().lat()));
                ui.label(format!("{}", flight.airplane().plane().lon()));
            });
        });
    });
}
