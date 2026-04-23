#include "cerberus_bridge/protocol.hpp"
#include "cerberus_bridge/tcp_server.hpp"

#include <atomic>
#include <chrono>
#include <cmath>
#include <csignal>
#include <iostream>
#include <string_view>
#include <thread>

namespace cerberus_bridge {

namespace {
std::atomic_bool g_running{true};

void handle_signal(int) {
    g_running = false;
}

class MockGazeboAdapter {
public:
    SensorFrame sample(std::uint64_t sequence) const {
        const double t = static_cast<double>(sequence) * 0.02;

        SensorFrame frame{};
        frame.sequence = sequence;
        frame.sim_time_us = sequence * 20'000;
        frame.accel_x = static_cast<float>(0.10 * std::sin(t));
        frame.accel_y = static_cast<float>(0.10 * std::cos(t));
        frame.accel_z = 9.81f;
        frame.gyro_x = static_cast<float>(0.01 * std::sin(t * 0.5));
        frame.gyro_y = static_cast<float>(0.01 * std::cos(t * 0.5));
        frame.gyro_z = static_cast<float>(0.02 * std::sin(t * 0.25));
        frame.roll = static_cast<float>(0.05 * std::sin(t * 0.2));
        frame.pitch = static_cast<float>(0.05 * std::cos(t * 0.2));
        frame.yaw = static_cast<float>(0.10 * std::sin(t * 0.1));
        return frame;
    }

    void apply(const ActuatorCommand& command) {
        std::cout << "[bridge] actuator seq=" << command.sequence
                  << " m0=" << command.motors[0]
                  << " m1=" << command.motors[1]
                  << " m2=" << command.motors[2]
                  << " m3=" << command.motors[3]
                  << std::endl;
    }
};

class BridgeApp {
public:
    BridgeApp(std::uint16_t port, std::chrono::milliseconds tick)
        : port_(port), tick_(tick) {}

    int run() {
        std::signal(SIGINT, handle_signal);
        std::signal(SIGTERM, handle_signal);
#ifdef SIGPIPE
        std::signal(SIGPIPE, SIG_IGN);
#endif

        if (!server_.start(port_)) {
            std::cerr << "[bridge] failed to start TCP server on port " << port_ << std::endl;
            return 1;
        }

        std::cout << "[bridge] listening on 127.0.0.1:" << port_ << std::endl;
        std::cout << "[bridge] waiting for Rust backend connection" << std::endl;

        std::uint64_t sequence = 0;
        while (g_running) {
            const auto frame = adapter_.sample(sequence);

            if (server_.has_client()) {
                server_.send_line(to_sensor_line(frame));
            }

            while (auto line = server_.poll_line()) {
                if (const auto command = parse_actuator_line(*line)) {
                    adapter_.apply(*command);
                } else {
                    std::cout << "[bridge] ignored line: " << *line << std::endl;
                }
            }

            ++sequence;
            std::this_thread::sleep_for(tick_);
        }

        server_.stop();
        return 0;
    }

private:
    std::uint16_t port_;
    std::chrono::milliseconds tick_;
    TcpServer server_;
    MockGazeboAdapter adapter_;
};

} // namespace

} // namespace cerberus_bridge

int main(int argc, char** argv) {
    std::uint16_t port = 9000;
    std::chrono::milliseconds tick{20};

    for (int i = 1; i < argc; ++i) {
        const std::string_view arg = argv[i];
        if (arg == "--port" && i + 1 < argc) {
            port = static_cast<std::uint16_t>(std::stoi(argv[++i]));
            continue;
        }

        if (arg == "--tick-ms" && i + 1 < argc) {
            tick = std::chrono::milliseconds{std::stoi(argv[++i])};
            continue;
        }

        std::cout << "Usage: " << argv[0] << " [--port <port>] [--tick-ms <ms>]" << std::endl;
        return 1;
    }

    cerberus_bridge::BridgeApp app{port, tick};
    return app.run();
}
