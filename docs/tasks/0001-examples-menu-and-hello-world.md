---
created_at: 2026-12-12T21:12
---

# 0001 Examples menu and hello world example

- `ActiveExample` enum = registry of all examples (name, plugin)
- shared plugins (physics, egui inspector) added once globally, examples tweak config resources on enter
- examples menu: one button per example + "Back", same keyboard nav as main menu
- Esc in an example -> examples menu; Esc in examples menu -> main menu
- `hello_world` example: "Hello World" text centered + in all four corners

# Depends on

- [0000 App states and main menu](./0000-app-states-and-main-menu.md)

# Progress

- done, not tested by hand (no display in sandbox)
- `AppState::Example(ActiveExample)` instead of separate state; examples gate on `OnEnter(AppState::Example(..))` / `DespawnOnExit`
- register new example: variant + `ALL` + `name()` + `plugin()` in `src/examples.rs`
- shared `spawn_menu` helper for main + examples menu
- inspector only shown while in an example; physics runs globally (also in menus)
