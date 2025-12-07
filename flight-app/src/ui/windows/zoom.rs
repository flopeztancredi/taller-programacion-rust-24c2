use crate::ui::windows::{PRIMARY_COLOR, SECONDARY_COLOR};
use eframe::emath::vec2;
use eframe::epaint::{Color32, Shadow, Stroke};
use egui::Window;
use walkers::MapMemory;

/// Muestra botones para manejar el zoom del mapa
///
/// Recibe un [`egui::Ui`] y un [`MapMemory`] para manejar el zoom
pub fn zoom(ui: &mut egui::Ui, map_memory: &mut MapMemory) {
    let style = (*ui.ctx().style()).clone();
    Window::new("Map")
        .collapsible(false)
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
        .resizable(false)
        .title_bar(false)
        .anchor(egui::Align2::RIGHT_BOTTOM, [-20., -20.])
        .show(ui.ctx(), |ui| {
            ui.horizontal(|ui| {
                if ui.button(egui::RichText::new("➕").heading()).clicked() {
                    let _ = map_memory.zoom_in();
                }

                if ui.button(egui::RichText::new("➖").heading()).clicked() {
                    let _ = map_memory.zoom_out();
                }
            });
        });
}
