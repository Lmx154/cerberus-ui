use eframe::egui;

use crate::bridge::{AppBridge, AppState};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GlobalTheme {
    Dark,
    Light,
}

impl GlobalTheme {
    pub fn apply(self, ctx: &egui::Context) {
        match self {
            Self::Dark => ctx.set_visuals(egui::Visuals::dark()),
            Self::Light => ctx.set_visuals(egui::Visuals::light()),
        }
    }
}

pub struct SettingsTabState {
    selected_serial_port: Option<String>,
}

impl SettingsTabState {
    pub fn new() -> Self {
        Self {
            selected_serial_port: None,
        }
    }
}

pub fn render(
    ui: &mut egui::Ui,
    state: &AppState,
    bridge: &mut AppBridge,
    theme: &mut GlobalTheme,
    settings: &mut SettingsTabState,
) {
    ui.heading("Settings");
    ui.label("Choose a global color theme for the full front end.");
    ui.add_space(10.0);

    let mut theme_changed = false;
    theme_changed |= ui.radio_value(theme, GlobalTheme::Dark, "Dark").changed();
    theme_changed |= ui.radio_value(theme, GlobalTheme::Light, "Light").changed();

    if theme_changed {
        theme.apply(ui.ctx());
    }

    ui.add_space(16.0);
    ui.separator();
    ui.add_space(8.0);

    sync_selected_serial_port(settings, state);

    ui.horizontal(|ui| {
        let button_label = if state.uart.connected {
            "Close"
        } else {
            "Open"
        };
        if ui.button(button_label).clicked() {
            if state.uart.connected {
                bridge.close_uart();
            } else {
                let port_name = settings.selected_serial_port.as_deref().unwrap_or_default();
                if let Err(error) = bridge.open_uart(port_name) {
                    eprintln!("failed to open UART port: {error}");
                }
            }
            ui.ctx().request_repaint();
        }

        ui.add_space(12.0);

        ui.add_enabled_ui(!state.uart.connected, |ui| {
            let combo_response = egui::ComboBox::from_id_salt("settings_serial_port_selector")
                .width(220.0)
                .selected_text(selected_serial_port_label(settings, state))
                .show_ui(ui, |ui| {
                    if state.uart.available_ports.is_empty() {
                        ui.label("No UART ports found");
                    } else {
                        for port in &state.uart.available_ports {
                            ui.selectable_value(
                                &mut settings.selected_serial_port,
                                Some(port.port_name.clone()),
                                &port.display_name,
                            );
                        }
                    }
                });

            if combo_response.response.clicked() {
                bridge.list_uart_ports();
                ui.ctx().request_repaint();
            }
        });
    });

    ui.add_space(8.0);
    ui.label(format!(
        "UART status: {}",
        if state.uart.connected {
            state
                .uart
                .selected_port
                .as_deref()
                .unwrap_or("Open")
                .to_string()
        } else {
            "Closed".to_string()
        }
    ));

    if let Some(error) = &state.uart.last_error {
        ui.colored_label(egui::Color32::LIGHT_RED, format!("UART error: {error}"));
    }
}

fn sync_selected_serial_port(settings: &mut SettingsTabState, state: &AppState) {
    if state.uart.connected {
        settings.selected_serial_port = state.uart.selected_port.clone();
        return;
    }

    let selected_is_available = settings
        .selected_serial_port
        .as_ref()
        .is_some_and(|selected| {
            state
                .uart
                .available_ports
                .iter()
                .any(|port| port.port_name == *selected)
        });

    if !selected_is_available {
        settings.selected_serial_port = state
            .uart
            .available_ports
            .first()
            .map(|port| port.port_name.clone());
    }
}

fn selected_serial_port_label(settings: &SettingsTabState, state: &AppState) -> String {
    if let Some(port_name) = &settings.selected_serial_port {
        if let Some(port) = state
            .uart
            .available_ports
            .iter()
            .find(|port| port.port_name == *port_name)
        {
            return port.display_name.clone();
        }
        return port_name.clone();
    }

    if state.uart.available_ports.is_empty() {
        "No UART ports found".to_string()
    } else {
        "Select UART port".to_string()
    }
}
