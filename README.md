# Cerberus

Minimal `egui` desktop app with a clean 3-layer structure:

- Backend: pure app logic and system services.
- Bridge: links backend outputs into frontend-ready app state.
- Frontend: all `egui` design and rendering code.

This sample displays your local system time in **12-hour AM/PM** format.

## Architecture

- `src/backend/time_service.rs`
  - Reads local time using `chrono::Local`.
  - Exposes `TimeService::current_time()`.

- `src/bridge/app_state.rs`
  - Defines `AppState` used by the UI.

- `src/bridge/app_bridge.rs`
  - Owns backend services and app state.
  - Periodically refreshes time and updates `AppState`.

- `src/frontend/clock_view.rs`
  - Renders the clock UI with `egui`.
  - Only consumes `AppState`, no system access.

- `src/app.rs`
  - App composition root.
  - Calls bridge `tick()` and frontend `render()` each frame.

- `src/main.rs`
  - Native startup only (`eframe::run_native`).

`mod.rs` files are now lightweight module wiring and re-exports only.

## Run

```bash
cargo run
```

## Why this split works

- Testability: backend logic can be tested without UI.
- Maintainability: UI redesign does not affect backend services.
- Clarity: data flow is explicit: backend -> bridge state -> frontend render.
