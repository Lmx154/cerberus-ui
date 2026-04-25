use crate::backend::{HilinkTelemetryState, UartPortInfo};

#[derive(Clone)]
pub struct AppState {
    pub current_time: String,
    pub gazebo_bridge: GazeboBridgeStats,
    pub uart: UartState,
    pub hilink: HilinkTelemetryState,
    pub serial_monitor: SerialMonitorState,
}

#[derive(Clone)]
pub struct GazeboBridgeStats {
    pub endpoint: String,
    pub connected: bool,
    pub connected_for_secs: Option<u64>,
    pub connection_attempts: u64,
    pub actuator_frames_sent: u64,
    pub sensor_frames_received: u64,
    pub last_sensor_sequence: Option<u64>,
    pub last_sensor_time_us: Option<u64>,
    pub last_sensor_clock_source: Option<String>,
    pub last_error: Option<String>,
}

impl Default for GazeboBridgeStats {
    fn default() -> Self {
        Self {
            endpoint: "127.0.0.1:9000".to_string(),
            connected: false,
            connected_for_secs: None,
            connection_attempts: 0,
            actuator_frames_sent: 0,
            sensor_frames_received: 0,
            last_sensor_sequence: None,
            last_sensor_time_us: None,
            last_sensor_clock_source: None,
            last_error: None,
        }
    }
}

#[derive(Clone, Default)]
pub struct UartState {
    pub available_ports: Vec<UartPortInfo>,
    pub connected: bool,
    pub selected_port: Option<String>,
    pub last_error: Option<String>,
}

#[derive(Clone, Default)]
pub struct SerialMonitorState {
    pub lines: Vec<String>,
    pub dropped_lines: u64,
    pub parse_enabled: bool,
    pub parsed_lines: Vec<String>,
    pub dropped_parsed_lines: u64,
}
