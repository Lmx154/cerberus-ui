use eframe::egui;

use crate::bridge::AppState;

pub fn render(ui: &mut egui::Ui, state: &AppState) {
    ui.heading("Debug");
    ui.label("Placeholder content");
    ui.add_space(10.0);
    ui.label("Live time feed:");
    ui.label(
        egui::RichText::new(&state.current_time)
            .size(30.0)
            .strong(),
    );
}