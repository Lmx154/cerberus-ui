use std::time::{Duration, Instant};

use crate::backend::{
    CvWaypointCommand, GlobalWaypointCommand, HilSensorFrameCommand, HilinkCommand,
    HilinkParserService, TimeService, TofWaypointCommand, UartPortInfo, UartService,
    encode_hilink_command,
};

use super::AppState;
use super::gazebo_bridge_client::GazeboBridgeClient;

pub struct AppBridge {
    time_service: TimeService,
    uart_service: UartService,
    hilink_parser: HilinkParserService,
    hilink_tx_seq: u16,
    state: AppState,
    app_started_at: Instant,
    last_refresh: Instant,
    refresh_interval: Duration,
    gazebo_client: GazeboBridgeClient,
}

impl AppBridge {
    pub fn new() -> Self {
        let time_service = TimeService::new();
        let uart_service = UartService::new();
        let hilink_parser = HilinkParserService::new();
        let current_time = time_service.current_time();
        let gazebo_client = GazeboBridgeClient::new("127.0.0.1:9000");
        let uart = Self::uart_state_from(&uart_service);
        let hilink = hilink_parser.telemetry();

        Self {
            time_service,
            uart_service,
            hilink_parser,
            hilink_tx_seq: 0,
            state: AppState {
                current_time,
                gazebo_bridge: gazebo_client.stats(),
                uart,
                hilink,
            },
            app_started_at: Instant::now(),
            last_refresh: Instant::now(),
            refresh_interval: Duration::from_millis(250),
            gazebo_client,
        }
    }

    pub fn tick(&mut self) {
        if self.last_refresh.elapsed() >= self.refresh_interval {
            self.state.current_time = self.time_service.current_time();
            self.uart_service.poll_connection();
            self.poll_uart_hilink();
            self.refresh_uart_state();
            self.gazebo_client.poll();
            self.state.gazebo_bridge = self.gazebo_client.stats();
            self.state.gazebo_bridge.connected_for_secs = self
                .gazebo_client
                .connected_for()
                .map(|duration| duration.as_secs());
            self.last_refresh = Instant::now();
        }
    }

    pub fn snapshot(&self) -> AppState {
        self.state.clone()
    }

    pub fn open_uart(&mut self, port_name: &str) -> Result<(), String> {
        let result = self.uart_service.open(port_name);
        self.refresh_uart_state();
        result
    }

    pub fn close_uart(&mut self) {
        self.uart_service.close();
        self.refresh_uart_state();
    }

    pub fn list_uart_ports(&mut self) -> Vec<UartPortInfo> {
        let ports = self.uart_service.list_ports();
        self.refresh_uart_state();
        ports
    }

    pub fn connect_gazebo_bridge(&mut self, endpoint: &str) -> Result<(), String> {
        self.gazebo_client.set_endpoint(endpoint.to_string());
        let result = self.gazebo_client.connect();
        self.state.gazebo_bridge = self.gazebo_client.stats();
        self.state.gazebo_bridge.connected_for_secs = self
            .gazebo_client
            .connected_for()
            .map(|duration| duration.as_secs());
        result
    }

    pub fn disconnect_gazebo_bridge(&mut self) {
        self.gazebo_client.disconnect();
        self.state.gazebo_bridge = self.gazebo_client.stats();
    }

    pub fn send_test_actuator_command(&mut self, motor_speed: f32) -> Result<(), String> {
        let result = self.gazebo_client.send_test_actuator_command(motor_speed);
        self.state.gazebo_bridge = self.gazebo_client.stats();
        self.state.gazebo_bridge.connected_for_secs = self
            .gazebo_client
            .connected_for()
            .map(|duration| duration.as_secs());
        result
    }

    pub fn send_hilink_command(&mut self, command: HilinkCommand) -> Result<(), String> {
        let seq = self.hilink_tx_seq;
        self.hilink_tx_seq = self.hilink_tx_seq.wrapping_add(1);
        let send_time_ms = self.app_started_at.elapsed().as_millis() as u32;
        let encoded = encode_hilink_command(&command, seq, send_time_ms)?;
        let result = self.uart_service.write_all(&encoded);

        if result.is_ok() {
            self.hilink_parser.push_tx_bytes(&encoded);
        }

        self.refresh_uart_state();
        result
    }

    pub fn send_hilink_ping(&mut self) -> Result<(), String> {
        self.send_hilink_command(HilinkCommand::Ping)
    }

    pub fn send_hilink_arm(&mut self) -> Result<(), String> {
        self.send_hilink_command(HilinkCommand::Arm)
    }

    pub fn send_hilink_disarm(&mut self) -> Result<(), String> {
        self.send_hilink_command(HilinkCommand::Disarm)
    }

    pub fn send_hilink_rtl(&mut self) -> Result<(), String> {
        self.send_hilink_command(HilinkCommand::Rtl)
    }

    pub fn send_hilink_control_waypoint(
        &mut self,
        ref_sim_tick: u64,
        ref_sim_time_us: u64,
        lat_deg: f64,
        lon_deg: f64,
        alt_msl_m: f32,
        yaw_deg: f32,
    ) -> Result<(), String> {
        self.send_hilink_command(HilinkCommand::ControlWaypoint(GlobalWaypointCommand {
            ref_sim_tick,
            ref_sim_time_us,
            lat_deg,
            lon_deg,
            alt_msl_m,
            yaw_deg,
        }))
    }

    pub fn send_hilink_mission_waypoint(
        &mut self,
        ref_sim_tick: u64,
        ref_sim_time_us: u64,
        lat_deg: f64,
        lon_deg: f64,
        alt_msl_m: f32,
        yaw_deg: f32,
    ) -> Result<(), String> {
        self.send_hilink_command(HilinkCommand::MissionWaypoint(GlobalWaypointCommand {
            ref_sim_tick,
            ref_sim_time_us,
            lat_deg,
            lon_deg,
            alt_msl_m,
            yaw_deg,
        }))
    }

    pub fn send_hilink_cv_waypoint(
        &mut self,
        ref_sim_tick: u64,
        ref_sim_time_us: u64,
        dir_body: [f32; 3],
        confidence: f32,
    ) -> Result<(), String> {
        self.send_hilink_command(HilinkCommand::CvWaypoint(CvWaypointCommand {
            ref_sim_tick,
            ref_sim_time_us,
            dir_body,
            confidence,
        }))
    }

    pub fn send_hilink_tof_waypoint(
        &mut self,
        ref_sim_tick: u64,
        ref_sim_time_us: u64,
        distance_m: f32,
        bearing_deg: f32,
        elevation_deg: f32,
    ) -> Result<(), String> {
        self.send_hilink_command(HilinkCommand::TofWaypoint(TofWaypointCommand {
            ref_sim_tick,
            ref_sim_time_us,
            distance_m,
            bearing_deg,
            elevation_deg,
        }))
    }

    pub fn send_hilink_sensor_frame(&mut self, frame: HilSensorFrameCommand) -> Result<(), String> {
        self.send_hilink_command(HilinkCommand::HilSensorFrame(frame))
    }

    pub fn send_hilink_sensor_frame_values(
        &mut self,
        sim_tick: u64,
        sim_time_us: u64,
        valid_flags: u32,
        accel_mps2: [f32; 3],
        gyro_rps: [f32; 3],
        mag_ut: [f32; 3],
        pressure_pa: f32,
        baro_altitude_m: f32,
        temperature_c: f32,
        lat_deg: f64,
        lon_deg: f64,
        alt_msl_m: f32,
        vel_ned_mps: [f32; 3],
        sats: u8,
        fix_type: u8,
        battery_voltage_v: f32,
        rssi_dbm: i16,
        snr_db_x100: i16,
        loss_pct_x100: u16,
    ) -> Result<(), String> {
        self.send_hilink_sensor_frame(HilSensorFrameCommand {
            sim_tick,
            sim_time_us,
            valid_flags,
            accel_mps2,
            gyro_rps,
            mag_ut,
            pressure_pa,
            baro_altitude_m,
            temperature_c,
            lat_deg,
            lon_deg,
            alt_msl_m,
            vel_ned_mps,
            sats,
            fix_type,
            battery_voltage_v,
            rssi_dbm,
            snr_db_x100,
            loss_pct_x100,
        })
    }

    fn refresh_uart_state(&mut self) {
        self.state.uart = Self::uart_state_from(&self.uart_service);
        self.state.hilink = self.hilink_parser.telemetry();
    }

    fn poll_uart_hilink(&mut self) {
        if !self.uart_service.is_open() {
            return;
        }

        match self.uart_service.read_available() {
            Ok(bytes) if !bytes.is_empty() => {
                self.hilink_parser.push_rx_bytes(&bytes);
                self.forward_hilink_actuators_to_gazebo();
            }
            Ok(_) => {}
            Err(error) => eprintln!("failed to poll UART HILink bytes: {error}"),
        }
    }

    fn forward_hilink_actuators_to_gazebo(&mut self) {
        for command in self.hilink_parser.drain_actuator_commands() {
            if let Err(error) = self
                .gazebo_client
                .send_hil_actuator_command(command.sim_tick, command.motor_cmd)
            {
                eprintln!("failed to forward HIL actuator command to Gazebo: {error}");
            }
        }
    }

    fn uart_state_from(uart_service: &UartService) -> super::app_state::UartState {
        super::app_state::UartState {
            available_ports: uart_service.available_ports().to_vec(),
            connected: uart_service.is_open(),
            selected_port: uart_service.port_name().map(ToString::to_string),
            last_error: uart_service.last_error().map(ToString::to_string),
        }
    }
}
