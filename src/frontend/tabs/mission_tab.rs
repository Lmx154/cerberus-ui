use eframe::egui;

use crate::bridge::AppState;

const DISPLAY_SELECTOR_COUNT: usize = 3;
const SELECTOR_COLUMN_WIDTH: f32 = 240.0;
const CENTER_FRAME_WIDTH: f32 = 560.0;
const CENTER_FRAME_HEIGHT: f32 = 320.0;
const DISPLAY_GAP: f32 = 12.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum CenterFrameMode {
    TelemetryList,
    Visual3d,
}

struct TelemetryField {
    group: String,
    parameter: String,
    unit: String,
    value: String,
}

pub struct MissionTab {
    telemetry_fields: Vec<TelemetryField>,
    selector_indices: [[usize; DISPLAY_SELECTOR_COUNT]; 2],
    center_frame_mode: CenterFrameMode,
}

impl MissionTab {
    pub fn new() -> Self {
        Self {
            telemetry_fields: fallback_telemetry_fields(),
            selector_indices: [[0, 1, 2], [3, 4, 5]],
            center_frame_mode: CenterFrameMode::TelemetryList,
        }
    }

    pub fn render(&mut self, ui: &mut egui::Ui, state: &AppState) {
        self.telemetry_fields = telemetry_fields_from_state(state);
        self.clamp_selector_indices();

        ui.heading("Mission");
        ui.label("Live HILink UART telemetry workspace.");
        ui.add_space(8.0);

        self.render_protocol_status(ui, state);
        ui.add_space(8.0);

        self.render_primary_display(ui);
        ui.add_space(10.0);

        egui::CollapsingHeader::new("Telemetry Fields")
            .id_salt("mission_telemetry_fields")
            .default_open(false)
            .show(ui, |ui| {
                for (index, group) in self.group_names().into_iter().enumerate() {
                    if index > 0 {
                        ui.add_space(8.0);
                    }
                    self.render_group(ui, &group);
                }
            });
    }

    fn render_protocol_status(&self, ui: &mut egui::Ui, state: &AppState) {
        ui.horizontal_wrapped(|ui| {
            ui.label(format!(
                "UART: {}",
                state
                    .uart
                    .selected_port
                    .as_deref()
                    .filter(|_| state.uart.connected)
                    .unwrap_or("closed")
            ));
            ui.separator();
            ui.label(format!("HILink RX: {}", state.hilink.rx_frames));
            ui.separator();
            ui.label(format!("TX: {}", state.hilink.tx_frames));
            ui.separator();
            ui.label(format!("Parse errors: {}", state.hilink.parse_errors));
            if let Some(last_message) = &state.hilink.last_message {
                ui.separator();
                ui.label(format!("Last: {last_message}"));
            }
        });

        if let Some(error) = &state.hilink.last_error {
            ui.colored_label(egui::Color32::LIGHT_RED, format!("HILink parser: {error}"));
        }
    }

    fn render_primary_display(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.label(egui::RichText::new("Mission Display").strong());
            ui.add_space(4.0);

            let total_width =
                (SELECTOR_COLUMN_WIDTH * 2.0) + CENTER_FRAME_WIDTH + (DISPLAY_GAP * 2.0);

            ui.horizontal(|ui| {
                let lead_space = (ui.available_width() - total_width).max(0.0) * 0.5;
                if lead_space > 0.0 {
                    ui.add_space(lead_space);
                }

                ui.allocate_ui_with_layout(
                    egui::vec2(SELECTOR_COLUMN_WIDTH, CENTER_FRAME_HEIGHT),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.render_selector_column(ui, 0, "Left"),
                );
                ui.add_space(DISPLAY_GAP);

                ui.allocate_ui_with_layout(
                    egui::vec2(CENTER_FRAME_WIDTH, CENTER_FRAME_HEIGHT),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.render_center_frame(ui),
                );
                ui.add_space(DISPLAY_GAP);

                ui.allocate_ui_with_layout(
                    egui::vec2(SELECTOR_COLUMN_WIDTH, CENTER_FRAME_HEIGHT),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.render_selector_column(ui, 1, "Right"),
                );
            });
        });
    }

    fn render_selector_column(&mut self, ui: &mut egui::Ui, side_index: usize, side_name: &str) {
        let field_options: Vec<(usize, String)> = self
            .telemetry_fields
            .iter()
            .enumerate()
            .map(|(idx, field)| (idx, Self::field_row_label(field)))
            .collect();

        ui.vertical(|ui| {
            ui.label(egui::RichText::new(side_name).strong());

            for slot in 0..DISPLAY_SELECTOR_COUNT {
                let selected_idx = self.selector_indices[side_index][slot];
                let selected_text = field_options
                    .iter()
                    .find(|(idx, _)| *idx == selected_idx)
                    .map(|(_, label)| label.clone())
                    .unwrap_or_else(|| "Select telemetry".to_string());
                let selector_idx = &mut self.selector_indices[side_index][slot];

                egui::ComboBox::from_id_salt(format!("mission_selector_{side_index}_{slot}"))
                    .width(SELECTOR_COLUMN_WIDTH - 10.0)
                    .selected_text(selected_text)
                    .show_ui(ui, |ui| {
                        for (field_index, option) in &field_options {
                            ui.selectable_value(selector_idx, *field_index, option);
                        }
                    });
            }
        });
    }

    fn render_center_frame(&mut self, ui: &mut egui::Ui) {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_size(egui::vec2(
                CENTER_FRAME_WIDTH - 16.0,
                CENTER_FRAME_HEIGHT - 16.0,
            ));
            ui.label(egui::RichText::new("Center Frame").strong());
            ui.separator();

            match self.center_frame_mode {
                CenterFrameMode::TelemetryList => self.render_long_telemetry_list(ui),
                CenterFrameMode::Visual3d => self.render_visual_placeholder(ui),
            }

            ui.separator();
            ui.horizontal(|ui| {
                ui.label("View");
                egui::ComboBox::from_id_salt("mission_center_frame_mode")
                    .width(220.0)
                    .selected_text(self.center_frame_mode.label())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.center_frame_mode,
                            CenterFrameMode::TelemetryList,
                            CenterFrameMode::TelemetryList.label(),
                        );
                        ui.selectable_value(
                            &mut self.center_frame_mode,
                            CenterFrameMode::Visual3d,
                            CenterFrameMode::Visual3d.label(),
                        );
                    });
            });
        });
    }

    fn render_long_telemetry_list(&self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("mission_center_long_telemetry")
            .max_height(250.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [280.0, 0.0],
                        egui::Label::new(egui::RichText::new("Parameter").strong()),
                    );
                    ui.add_sized(
                        [90.0, 0.0],
                        egui::Label::new(egui::RichText::new("Value").strong()),
                    );
                    ui.add_sized(
                        [80.0, 0.0],
                        egui::Label::new(egui::RichText::new("Unit").strong()),
                    );
                });
                ui.separator();

                for field in &self.telemetry_fields {
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [280.0, 0.0],
                            egui::Label::new(egui::RichText::new(&field.parameter).monospace()),
                        );
                        ui.add_sized(
                            [90.0, 0.0],
                            egui::Label::new(egui::RichText::new(&field.value).monospace().weak()),
                        );
                        ui.add_sized(
                            [80.0, 0.0],
                            egui::Label::new(egui::RichText::new(&field.unit).monospace()),
                        );
                    });
                }
            });
    }

    fn render_visual_placeholder(&self, ui: &mut egui::Ui) {
        egui::Frame::canvas(ui.style()).show(ui, |ui| {
            ui.set_min_size(egui::vec2(540.0, 250.0));
            ui.centered_and_justified(|ui| {
                ui.label(
                    egui::RichText::new("3D visual placeholder")
                        .heading()
                        .italics(),
                );
            });
        });
    }

    fn field_row_label(field: &TelemetryField) -> String {
        format!("{} | {} | {}", field.parameter, field.value, field.unit)
    }

    fn render_group(&self, ui: &mut egui::Ui, group: &str) {
        ui.label(egui::RichText::new(group).strong());

        egui::Grid::new(format!("mission_telemetry_grid_{group}"))
            .num_columns(3)
            .striped(true)
            .show(ui, |ui| {
                ui.strong("Parameter");
                ui.strong("Value");
                ui.strong("Unit");
                ui.end_row();

                for field in self
                    .telemetry_fields
                    .iter()
                    .filter(|field| field.group == group)
                {
                    ui.monospace(&field.parameter);
                    ui.label(egui::RichText::new(&field.value).monospace().weak());
                    ui.monospace(&field.unit);
                    ui.end_row();
                }
            });
    }

    fn group_names(&self) -> Vec<String> {
        let mut groups = Vec::new();
        for field in &self.telemetry_fields {
            if !groups.iter().any(|group| group == &field.group) {
                groups.push(field.group.clone());
            }
        }
        groups
    }

    fn clamp_selector_indices(&mut self) {
        let max_index = self.telemetry_fields.len().saturating_sub(1);
        for side in &mut self.selector_indices {
            for index in side {
                *index = (*index).min(max_index);
            }
        }
    }
}

impl CenterFrameMode {
    fn label(self) -> &'static str {
        match self {
            CenterFrameMode::TelemetryList => "Long Telemetry List",
            CenterFrameMode::Visual3d => "3D Visual",
        }
    }
}

fn telemetry_fields_from_state(state: &AppState) -> Vec<TelemetryField> {
    if state.hilink.fields.is_empty() {
        return fallback_telemetry_fields();
    }

    state
        .hilink
        .fields
        .iter()
        .map(|field| TelemetryField {
            group: field.group.to_string(),
            parameter: field.parameter.clone(),
            value: field.value.clone(),
            unit: field.unit.to_string(),
        })
        .collect()
}

fn fallback_telemetry_fields() -> Vec<TelemetryField> {
    [
        ("Protocol", "LAST_MSG_TYPE", ""),
        ("Protocol", "LAST_SEQ", ""),
        ("Timing", "SIM_TICK", "tick"),
        ("Timing", "SIM_TIME", "us"),
        ("Sensors", "IMU_ACCEL_X", "m/s^2"),
        ("Sensors", "IMU_ACCEL_Y", "m/s^2"),
        ("Sensors", "IMU_ACCEL_Z", "m/s^2"),
        ("Sensors", "IMU_GYRO_X", "rad/s"),
        ("Sensors", "IMU_GYRO_Y", "rad/s"),
        ("Sensors", "IMU_GYRO_Z", "rad/s"),
        ("Sensors", "MAG_FIELD_X", "uT"),
        ("Sensors", "MAG_FIELD_Y", "uT"),
        ("Sensors", "MAG_FIELD_Z", "uT"),
        ("Sensors", "BARO_PRESSURE", "Pa"),
        ("Sensors", "BARO_ALTITUDE", "m"),
        ("Sensors", "TEMPERATURE", "C"),
        ("Navigation", "GPS_LAT", "deg"),
        ("Navigation", "GPS_LON", "deg"),
        ("Navigation", "GPS_ALT_MSL", "m"),
        ("Navigation", "GPS_VEL_NED_X", "m/s"),
        ("Navigation", "GPS_VEL_NED_Y", "m/s"),
        ("Navigation", "GPS_VEL_NED_Z", "m/s"),
        ("Navigation", "POSITION_NED_X", "m"),
        ("Navigation", "POSITION_NED_Y", "m"),
        ("Navigation", "POSITION_NED_Z", "m"),
        ("Navigation", "ATTITUDE_QUAT_W", ""),
        ("Navigation", "ATTITUDE_QUAT_X", ""),
        ("Navigation", "ATTITUDE_QUAT_Y", ""),
        ("Navigation", "ATTITUDE_QUAT_Z", ""),
        ("System", "SYS_STATE", "state"),
        ("System", "RESPONSE_FLAGS", ""),
        ("System", "BAT_VOLTAGE", "V"),
        ("System", "RADIO_RSSI", "dBm"),
        ("System", "RADIO_SNR", "dB"),
        ("System", "RADIO_LOSS", "%"),
        ("Actuators", "MOTOR_CMD_1", "normalized"),
        ("Actuators", "MOTOR_CMD_2", "normalized"),
        ("Actuators", "MOTOR_CMD_3", "normalized"),
        ("Actuators", "MOTOR_CMD_4", "normalized"),
        ("Commands", "WAYPOINT_LAT", "deg"),
        ("Commands", "WAYPOINT_LON", "deg"),
        ("Commands", "WAYPOINT_ALT_MSL", "m"),
        ("Commands", "WAYPOINT_YAW", "deg"),
    ]
    .into_iter()
    .map(|(group, parameter, unit)| TelemetryField {
        group: group.to_string(),
        parameter: parameter.to_string(),
        unit: unit.to_string(),
        value: "--".to_string(),
    })
    .collect()
}
