use eframe::egui;

use crate::bridge::AppState;

use super::tabs::settings_tab::GlobalTheme;
use super::tabs::{data_tab, debug_tab, hil_tab, mission_tab, settings_tab};

#[derive(Clone, Copy, PartialEq, Eq)]
enum FrontendTab {
    Settings,
    Debug,
    Mission,
    Hil,
    Data,
}

pub struct FrontendView {
    active_tab: FrontendTab,
    theme: GlobalTheme,
}

impl FrontendView {
    pub fn new() -> Self {
        Self {
            active_tab: FrontendTab::Mission,
            theme: GlobalTheme::Dark,
        }
    }

    pub fn render(&mut self, ctx: &egui::Context, state: &AppState) {
        self.theme.apply(ctx);

        egui::TopBottomPanel::top("tab_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                self.render_tab_button(ui, FrontendTab::Settings, "Settings");
                self.render_tab_button(ui, FrontendTab::Debug, "Debug");
                self.render_tab_button(ui, FrontendTab::Mission, "Mission");
                self.render_tab_button(ui, FrontendTab::Hil, "HIL");
                self.render_tab_button(ui, FrontendTab::Data, "Data");
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| match self.active_tab {
            FrontendTab::Settings => settings_tab::render(ui, &mut self.theme),
            FrontendTab::Debug => debug_tab::render(ui, state),
            FrontendTab::Mission => mission_tab::render(ui),
            FrontendTab::Hil => hil_tab::render(ui),
            FrontendTab::Data => data_tab::render(ui),
        });
    }

    fn render_tab_button(&mut self, ui: &mut egui::Ui, tab: FrontendTab, label: &str) {
        if ui.selectable_label(self.active_tab == tab, label).clicked() {
            self.active_tab = tab;
        }
    }
}