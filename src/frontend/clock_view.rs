use eframe::egui;

use crate::bridge::AppState;

pub struct ClockView;

impl ClockView {
    pub fn new() -> Self {
        Self
    }

    pub fn render(&mut self, ctx: &egui::Context, state: &AppState) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(48.0);
                ui.heading("Cerberus");
                ui.label("Local system time (12-hour)");
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new(&state.current_time)
                        .size(40.0)
                        .strong(),
                );
            });
        });
    }
}