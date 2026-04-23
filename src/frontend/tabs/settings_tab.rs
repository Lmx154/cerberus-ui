use eframe::egui;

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

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SerialPortUiState {
    Closed,
    Open,
}

impl SerialPortUiState {
    fn toggle(self) -> Self {
        match self {
            Self::Closed => Self::Open,
            Self::Open => Self::Closed,
        }
    }

    fn button_label(self) -> &'static str {
        match self {
            Self::Closed => "Open",
            Self::Open => "Close",
        }
    }
}

pub struct SettingsTabState {
    serial_port_state: SerialPortUiState,
    selected_serial_port: usize,
}

impl SettingsTabState {
    pub fn new() -> Self {
        Self {
            serial_port_state: SerialPortUiState::Closed,
            selected_serial_port: 0,
        }
    }
}

pub fn render(ui: &mut egui::Ui, theme: &mut GlobalTheme, settings: &mut SettingsTabState) {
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

    let serial_port_options = ["COM1", "COM2", "COM3", "COM4"];

    ui.horizontal(|ui| {
        if ui
            .button(settings.serial_port_state.button_label())
            .clicked()
        {
            settings.serial_port_state = settings.serial_port_state.toggle();
        }

        ui.add_space(12.0);

        ui.add_enabled_ui(
            settings.serial_port_state == SerialPortUiState::Closed,
            |ui| {
                egui::ComboBox::from_id_salt("settings_serial_port_selector")
                    .width(180.0)
                    .selected_text(serial_port_options[settings.selected_serial_port])
                    .show_ui(ui, |ui| {
                        for (index, port_name) in serial_port_options.iter().enumerate() {
                            ui.selectable_value(
                                &mut settings.selected_serial_port,
                                index,
                                *port_name,
                            );
                        }
                    });
            },
        );
    });
}
