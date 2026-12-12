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
