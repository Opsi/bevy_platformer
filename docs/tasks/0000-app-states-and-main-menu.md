---
created_at: 2026-12-12T21:12
---

# 0000 App states and main menu

- delete `src/game.rs`, `src/game/`, `src/menu.rs`; start fresh
- move app setup into `lib.rs` (`pub fn run(...)`), `main.rs` just calls it
- `AppState { MainMenu, ExamplesMenu, Example }`
- main menu with two buttons: "Examples" (-> `ExamplesMenu`), "Quit" (exits)
- keyboard nav via `bevy_input_focus` directional navigation
  - W/S + Up/Down move focus, wraps around
  - Enter/Space activate
  - mouse hover moves focus
- target resolution 640x360 (see `docs/notes.md`): window 1280x720, UI + 2D camera scaled so we lay out in 640x360 units

# Progress

- done, not tested by hand (no display in sandbox)
- `run()` takes no args yet, 0002 adds them
- nav: manual `DirectionalNavigationMap` looping edges, cleared on each menu spawn; Enter/Space come free from `ui_widgets::Button` on focused entity
- nav + hover-focus + highlight systems in `menu.rs` work on any `Button`, reusable for examples menu
- camera `ScalingMode::Fixed` 640x360, UI via `UiScale(2.)`; window not resizable (UiScale fixed)
- player components kept in `lib.rs` for `examples/raycasting.rs` until 0003
