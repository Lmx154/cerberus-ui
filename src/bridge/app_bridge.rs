use std::time::{Duration, Instant};

use crate::backend::{HilinkParserService, TimeService, UartPortInfo, UartService};

use super::AppState;
use super::gazebo_bridge_client::GazeboBridgeClient;

pub struct AppBridge {
    time_service: TimeService,
    uart_service: UartService,
    hilink_parser: HilinkParserService,
    state: AppState,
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
            state: AppState {
                current_time,
                gazebo_bridge: gazebo_client.stats(),
                uart,
                hilink,
            },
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

    fn refresh_uart_state(&mut self) {
        self.state.uart = Self::uart_state_from(&self.uart_service);
        self.state.hilink = self.hilink_parser.telemetry();
    }

    fn poll_uart_hilink(&mut self) {
        if !self.uart_service.is_open() {
            return;
        }

        match self.uart_service.read_available() {
            Ok(bytes) if !bytes.is_empty() => self.hilink_parser.push_rx_bytes(&bytes),
            Ok(_) => {}
            Err(error) => eprintln!("failed to poll UART HILink bytes: {error}"),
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
