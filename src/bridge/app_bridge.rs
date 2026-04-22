use std::time::{Duration, Instant};

use crate::backend::TimeService;

use super::AppState;

pub struct AppBridge {
    time_service: TimeService,
    state: AppState,
    last_refresh: Instant,
    refresh_interval: Duration,
}

impl AppBridge {
    pub fn new() -> Self {
        let time_service = TimeService::new();
        let current_time = time_service.current_time();

        Self {
            time_service,
            state: AppState { current_time },
            last_refresh: Instant::now(),
            refresh_interval: Duration::from_millis(250),
        }
    }

    pub fn tick(&mut self) {
        if self.last_refresh.elapsed() >= self.refresh_interval {
            self.state.current_time = self.time_service.current_time();
            self.last_refresh = Instant::now();
        }
    }

    pub fn state(&self) -> &AppState {
        &self.state
    }
}