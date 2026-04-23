use std::time::{Duration, Instant};

use crate::backend::TimeService;

use super::AppState;
use super::gazebo_bridge_client::GazeboBridgeClient;

pub struct AppBridge {
    time_service: TimeService,
    state: AppState,
    last_refresh: Instant,
    refresh_interval: Duration,
    gazebo_client: GazeboBridgeClient,
}

impl AppBridge {
    pub fn new() -> Self {
        let time_service = TimeService::new();
        let current_time = time_service.current_time();
        let gazebo_client = GazeboBridgeClient::new("127.0.0.1:9000");

        Self {
            time_service,
            state: AppState {
                current_time,
                gazebo_bridge: gazebo_client.stats(),
            },
            last_refresh: Instant::now(),
            refresh_interval: Duration::from_millis(250),
            gazebo_client,
        }
    }

    pub fn tick(&mut self) {
        if self.last_refresh.elapsed() >= self.refresh_interval {
            self.state.current_time = self.time_service.current_time();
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
}
