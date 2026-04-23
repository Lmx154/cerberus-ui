# Cerberus

Cerberus is a native Rust desktop app built with `eframe/egui` using a 3-layer architecture:

- Backend: system and domain logic.
- Bridge: maps backend data into UI state.
- Frontend: tabbed `egui` rendering.

## Current UI State

- Top-level tab system:
  - Settings
  - Debug
  - Mission
  - HIL
  - Data
- Landing tab on startup: **Mission**.
- Settings currently controls the global theme (Dark/Light).
- Debug currently shows a live local time feed from app state.
- Mission, HIL, and Data are placeholder panes for now.

## Project Structure

- `src/main.rs`
  - Native entrypoint (`eframe::run_native`).

- `src/app.rs`
  - App lifecycle root.
  - Runs bridge updates and frontend render each frame.

- `src/backend/time_service.rs`
  - Time service (`chrono::Local`) in 12-hour AM/PM format.

- `src/bridge/app_state.rs`
  - Shared UI state model.

- `src/bridge/app_bridge.rs`
  - Periodically refreshes backend outputs into `AppState`.

- `src/frontend/frontend_view.rs`
  - Top-level frontend container.
  - Owns active tab and global theme state.
  - Routes rendering to per-tab modules.

- `src/frontend/tabs/settings_tab.rs`
  - Settings tab UI and global theme controls.

- `src/frontend/tabs/debug_tab.rs`
  - Debug tab UI (currently shows live time feed).

- `src/frontend/tabs/mission_tab.rs`
  - Mission tab placeholder.

- `src/frontend/tabs/hil_tab.rs`
  - HIL tab placeholder.

- `src/frontend/tabs/data_tab.rs`
  - Data tab placeholder.

## Run In Dev Mode

```bash
cargo run
```

## Build Executable

```bash
cargo build --release
```

On Linux, the executable will be generated at:

```bash
target/release/cerberus
```

From project root, run:
```bash
./target/release/cerberus
```

## Notes

- `mod.rs` files are used only for module wiring and re-exports.
- Data flow is explicit: backend -> bridge -> frontend.
