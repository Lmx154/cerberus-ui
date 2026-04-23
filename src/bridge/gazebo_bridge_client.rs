use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use super::app_state::GazeboBridgeStats;

pub struct GazeboBridgeClient {
    endpoint: String,
    stream: Option<TcpStream>,
    read_buffer: String,
    stats: GazeboBridgeStats,
    connected_at: Option<Instant>,
    next_sequence: u64,
}

impl GazeboBridgeClient {
    pub fn new(endpoint: impl Into<String>) -> Self {
        let endpoint = endpoint.into();

        Self {
            stats: GazeboBridgeStats {
                endpoint: endpoint.clone(),
                ..GazeboBridgeStats::default()
            },
            endpoint,
            stream: None,
            read_buffer: String::new(),
            connected_at: None,
            next_sequence: 1,
        }
    }

    pub fn set_endpoint(&mut self, endpoint: impl Into<String>) {
        let endpoint = endpoint.into();
        self.endpoint = endpoint.clone();
        self.stats.endpoint = endpoint;
    }

    pub fn connect(&mut self) -> Result<(), String> {
        self.stats.connection_attempts = self.stats.connection_attempts.saturating_add(1);
        self.disconnect();

        match TcpStream::connect(&self.endpoint) {
            Ok(stream) => {
                if let Err(error) = stream.set_nonblocking(true) {
                    return Err(format!("failed to configure nonblocking socket: {error}"));
                }

                self.stream = Some(stream);
                self.connected_at = Some(Instant::now());
                self.stats.connected = true;
                self.stats.last_error = None;
                Ok(())
            }
            Err(error) => {
                self.stats.connected = false;
                self.stats.last_error = Some(error.to_string());
                Err(error.to_string())
            }
        }
    }

    pub fn disconnect(&mut self) {
        self.stream = None;
        self.connected_at = None;
        self.stats.connected = false;
        self.stats.connected_for_secs = None;
    }

    pub fn stats(&self) -> GazeboBridgeStats {
        self.stats.clone()
    }

    pub fn connected_for(&self) -> Option<Duration> {
        self.connected_at.map(|instant| instant.elapsed())
    }

    pub fn poll(&mut self) {
        let mut buffer = [0_u8; 1024];
        let mut should_disconnect = false;
        loop {
            let read_result = {
                let Some(stream) = self.stream.as_mut() else {
                    return;
                };
                stream.read(&mut buffer)
            };

            match read_result {
                Ok(0) => {
                    self.stats.last_error = Some("bridge closed the connection".to_string());
                    should_disconnect = true;
                    break;
                }
                Ok(bytes_read) => {
                    let chunk = String::from_utf8_lossy(&buffer[..bytes_read]);
                    self.read_buffer.push_str(&chunk);
                    while let Some(newline) = self.read_buffer.find('\n') {
                        let line = self.read_buffer[..newline].trim().to_string();
                        self.read_buffer.drain(..=newline);
                        self.handle_line(&line);
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    break;
                }
                Err(error) => {
                    self.stats.last_error = Some(error.to_string());
                    should_disconnect = true;
                    break;
                }
            }
        }

        if should_disconnect {
            self.disconnect();
        }
    }

    pub fn send_test_actuator_command(&mut self, motor_speed: f32) -> Result<(), String> {
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.saturating_add(1);

        let payload = format!(
            "ACTUATOR seq={} m0={:.3} m1={:.3} m2={:.3} m3={:.3}\n",
            sequence, motor_speed, motor_speed, motor_speed, motor_speed
        );

        self.write_raw(payload.as_bytes())?;
        self.stats.actuator_frames_sent = self.stats.actuator_frames_sent.saturating_add(1);
        self.stats.last_error = None;
        Ok(())
    }

    pub fn send_hil_actuator_command(
        &mut self,
        sequence: u64,
        motor_cmd: [u16; 4],
    ) -> Result<(), String> {
        let motors = motor_cmd.map(|motor| motor as f32);
        let payload = format!(
            "ACTUATOR seq={} m0={:.3} m1={:.3} m2={:.3} m3={:.3}\n",
            sequence, motors[0], motors[1], motors[2], motors[3]
        );

        self.write_raw(payload.as_bytes())?;
        self.stats.actuator_frames_sent = self.stats.actuator_frames_sent.saturating_add(1);
        self.stats.last_error = None;
        Ok(())
    }

    fn write_raw(&mut self, bytes: &[u8]) -> Result<(), String> {
        let mut should_disconnect = false;
        let result = {
            let Some(stream) = self.stream.as_mut() else {
                return Err("not connected".to_string());
            };

            match stream.write_all(bytes) {
                Ok(()) => Ok(()),
                Err(error) => {
                    self.stats.last_error = Some(error.to_string());
                    should_disconnect = true;
                    Err(error.to_string())
                }
            }
        };

        if should_disconnect {
            self.disconnect();
        }

        result
    }

    fn handle_line(&mut self, line: &str) {
        if !line.starts_with("SENSOR") {
            return;
        }

        self.stats.sensor_frames_received = self.stats.sensor_frames_received.saturating_add(1);

        for token in line.split_whitespace() {
            if let Some(value) = token.strip_prefix("seq=") {
                if let Ok(sequence) = value.parse::<u64>() {
                    self.stats.last_sensor_sequence = Some(sequence);
                }
            } else if let Some(value) = token.strip_prefix("sim_time_us=") {
                if let Ok(sim_time_us) = value.parse::<u64>() {
                    self.stats.last_sensor_time_us = Some(sim_time_us);
                }
            }
        }
    }
}
