---
created_at: 2026-12-12T21:12
---

# 0002 Run example from CLI

- `cargo run --example hello_world` starts directly in that example
- `examples/<name>.rs` thin wrappers (see STYLEGUIDE)
- Esc still goes to examples menu

# Depends on

- [0001 Examples menu and hello world example](./0001-examples-menu-and-hello-world.md)

# Progress

- done, not tested by hand (no display in sandbox)
- `run(initial_state: AppState)`; example wrappers pass `AppState::Example(..)`, Esc handling unchanged
