pub(crate) mod airport_information;
pub(crate) mod flight_creator;
pub(crate) mod flight_information;
pub(crate) mod zoom;

use eframe::epaint::Color32;
use egui::RichText;
pub const PRIMARY_COLOR: Color32 = Color32::from_rgb(54, 91, 166);
pub const PRIMARY_COLOR_HOVER: Color32 = Color32::from_rgb(47, 85, 160);
pub const PRIMARY_COLOR_ACTIVE: Color32 = Color32::from_rgb(29, 64, 133);
pub const SECONDARY_COLOR: Color32 = Color32::from_rgb(240, 238, 233);
pub const MY_RED: Color32 = Color32::from_rgb(179, 82, 82);
pub const MY_GREEN: Color32 = Color32::from_rgb(54, 138, 81);

fn formatted_text(text: &str, strong: bool) -> RichText {
    let text = if strong {
        RichText::new(text).strong()
    } else {
        RichText::new(text)
    };
    text.color(PRIMARY_COLOR)
}
