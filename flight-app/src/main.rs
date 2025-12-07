use crate::app::AppState;

mod app;
mod connections;
mod listener;
mod ui;

fn main() {
    set_terminal_name("Flight  App");
    let options = eframe::NativeOptions {
        ..Default::default()
    };
    let addresses = std::env::args().collect::<Vec<_>>()[1..].to_vec();
    if let Err(e) = eframe::run_native(
        "Monke Airlines",
        options,
        Box::new(|cc| Ok(Box::new(AppState::new(cc, addresses).unwrap()))),
    ) {
        eprintln!("{e}");
    }
}

fn set_terminal_name(title: &str) {
    print!("\x1b]0;{}\x07", title);
}
