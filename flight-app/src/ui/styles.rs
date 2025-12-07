use crate::ui::windows::{
    PRIMARY_COLOR, PRIMARY_COLOR_ACTIVE, PRIMARY_COLOR_HOVER, SECONDARY_COLOR,
};
use eframe::epaint::Stroke;
use egui::style::WidgetVisuals;
use egui::Color32;
pub const MY_BG_COLOR: Color32 = Color32::from_rgb(31, 42, 94);

pub fn ui_style(ui: &mut egui::Ui) {
    let mut style = (*ui.ctx().style()).clone();
    style.visuals.widgets.noninteractive = WidgetVisuals {
        weak_bg_fill: SECONDARY_COLOR,
        bg_fill: SECONDARY_COLOR,
        bg_stroke: Stroke::new(1.0, PRIMARY_COLOR), // separators, indentation lines
        fg_stroke: Stroke::new(1.0, PRIMARY_COLOR), // normal text color
        rounding: egui::Rounding::same(2.0),
        expansion: 0.0,
    };
    style.visuals.widgets.inactive = WidgetVisuals {
        weak_bg_fill: PRIMARY_COLOR, // button background
        bg_fill: PRIMARY_COLOR,      // checkbox background
        bg_stroke: Default::default(),
        fg_stroke: Stroke::new(1.0, SECONDARY_COLOR), // button text
        rounding: egui::Rounding::same(2.0),
        expansion: 0.0,
    };
    style.visuals.widgets.hovered = WidgetVisuals {
        weak_bg_fill: PRIMARY_COLOR_HOVER,
        bg_fill: PRIMARY_COLOR_HOVER,
        bg_stroke: Stroke::new(1.0, SECONDARY_COLOR), // e.g. hover over window edge or button
        fg_stroke: Stroke::new(1.5, SECONDARY_COLOR),
        rounding: egui::Rounding::same(3.0),
        expansion: 1.0,
    };
    style.visuals.widgets.active = WidgetVisuals {
        weak_bg_fill: PRIMARY_COLOR_ACTIVE,
        bg_fill: PRIMARY_COLOR_ACTIVE,
        bg_stroke: Stroke::new(1.0, SECONDARY_COLOR),
        fg_stroke: Stroke::new(2.0, SECONDARY_COLOR),
        rounding: egui::Rounding::same(2.0),
        expansion: 1.0,
    };
    style.visuals.widgets.open = WidgetVisuals {
        weak_bg_fill: SECONDARY_COLOR,
        bg_fill: SECONDARY_COLOR,
        bg_stroke: Stroke::new(1.0, PRIMARY_COLOR),
        fg_stroke: Stroke::new(1.0, PRIMARY_COLOR),
        rounding: egui::Rounding::same(2.0),
        expansion: 0.0,
    };
    style.visuals.selection.bg_fill = PRIMARY_COLOR_ACTIVE;
    // style.visuals.dark_mode = false;
    // style.visuals.warn_fg_color = PRIMARY_COLOR;
    style.visuals.selection.stroke = Stroke::new(1.0, PRIMARY_COLOR);
    // style.visuals.error_fg_color = PRIMARY_COLOR;
    style.visuals.panel_fill = SECONDARY_COLOR;
    style.visuals.window_fill = MY_BG_COLOR;
    style.visuals.extreme_bg_color = PRIMARY_COLOR;
    style.visuals.faint_bg_color = SECONDARY_COLOR;
    style.visuals.window_stroke = Stroke::new(1.0, PRIMARY_COLOR);
    ui.ctx().set_style(style);
}
