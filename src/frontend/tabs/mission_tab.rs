use eframe::egui;

const DISPLAY_SELECTOR_COUNT: usize = 3;
const SELECTOR_COLUMN_WIDTH: f32 = 240.0;
const CENTER_FRAME_WIDTH: f32 = 560.0;
const CENTER_FRAME_HEIGHT: f32 = 320.0;
const DISPLAY_GAP: f32 = 12.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum TelemetryGroup {
    Sensors,
    System,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CenterFrameMode {
    TelemetryList,
    Visual3d,
}

struct TelemetryField {
    group: TelemetryGroup,
    parameter: &'static str,
    unit: &'static str,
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
            telemetry_fields: vec![
                TelemetryField::new(TelemetryGroup::Sensors, "IMU_GYRO_X", "deg/s"),
                TelemetryField::new(TelemetryGroup::Sensors, "IMU_GYRO_Y", "deg/s"),
                TelemetryField::new(TelemetryGroup::Sensors, "IMU_GYRO_Z", "deg/s"),
                TelemetryField::new(TelemetryGroup::Sensors, "IMU_ACCEL_X", "m/s^2"),
                TelemetryField::new(TelemetryGroup::Sensors, "IMU_ACCEL_Y", "m/s^2"),
                TelemetryField::new(TelemetryGroup::Sensors, "IMU_ACCEL_Z", "m/s^2"),
                TelemetryField::new(TelemetryGroup::Sensors, "MAG_FIELD_X", "uT"),
                TelemetryField::new(TelemetryGroup::Sensors, "MAG_FIELD_Y", "uT"),
                TelemetryField::new(TelemetryGroup::Sensors, "MAG_FIELD_Z", "uT"),
                TelemetryField::new(TelemetryGroup::Sensors, "BARO_PRESSURE", "Pa"),
                TelemetryField::new(TelemetryGroup::Sensors, "BARO_ALTITUDE", "m"),
                TelemetryField::new(TelemetryGroup::Sensors, "GPS_LAT", "deg"),
                TelemetryField::new(TelemetryGroup::Sensors, "GPS_LON", "deg"),
                TelemetryField::new(TelemetryGroup::Sensors, "GPS_ALT", "m"),
                TelemetryField::new(TelemetryGroup::Sensors, "GPS_GROUND_SPEED", "m/s"),
                TelemetryField::new(TelemetryGroup::Sensors, "GPS_SAT_COUNT", "count"),
                TelemetryField::new(TelemetryGroup::System, "SYS_STATE", "state"),
                TelemetryField::new(TelemetryGroup::System, "FLIGHT_MODE", "mode"),
                TelemetryField::new(TelemetryGroup::System, "BAT_VOLTAGE", "V"),
                TelemetryField::new(TelemetryGroup::System, "BAT_CURRENT", "A"),
                TelemetryField::new(TelemetryGroup::System, "BAT_REMAINING", "%"),
                TelemetryField::new(TelemetryGroup::System, "SYS_CPU_LOAD", "%"),
                TelemetryField::new(TelemetryGroup::System, "LINK_QUALITY", "%"),
            ],
            selector_indices: [[0, 1, 2], [3, 4, 5]],
            center_frame_mode: CenterFrameMode::TelemetryList,
        }
    }

    pub fn render(&mut self, ui: &mut egui::Ui) {
        ui.heading("Mission");
        ui.label("Live telemetry workspace.");
        ui.add_space(8.0);

        self.render_primary_display(ui);
        ui.add_space(10.0);

        egui::CollapsingHeader::new("Telemetry Fields")
            .id_salt("mission_telemetry_fields")
            .default_open(false)
            .show(ui, |ui| {
                self.render_group(ui, TelemetryGroup::Sensors, "Sensors");
                ui.add_space(8.0);
                self.render_group(ui, TelemetryGroup::System, "System");
            });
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
                            egui::Label::new(egui::RichText::new(field.parameter).monospace()),
                        );
                        ui.add_sized(
                            [90.0, 0.0],
                            egui::Label::new(egui::RichText::new(&field.value).monospace().weak()),
                        );
                        ui.add_sized(
                            [80.0, 0.0],
                            egui::Label::new(egui::RichText::new(field.unit).monospace()),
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

    fn render_group(&self, ui: &mut egui::Ui, group: TelemetryGroup, title: &str) {
        ui.label(egui::RichText::new(title).strong());

        egui::Grid::new(format!("mission_telemetry_grid_{title}"))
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
                    ui.monospace(field.parameter);
                    ui.label(egui::RichText::new(&field.value).monospace().weak());
                    ui.monospace(field.unit);
                    ui.end_row();
                }
            });
    }
}

impl TelemetryField {
    fn new(group: TelemetryGroup, parameter: &'static str, unit: &'static str) -> Self {
        Self {
            group,
            parameter,
            unit,
            value: "--".to_string(),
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
