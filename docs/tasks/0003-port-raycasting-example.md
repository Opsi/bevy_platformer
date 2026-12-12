---
created_at: 2026-12-12T21:12
---

# 0003 Port raycasting example

- move old `examples/raycasting.rs` logic into `src/examples/raycasting.rs` as a registered example
- `examples/raycasting.rs` becomes thin wrapper
- drop player components from `lib.rs` if only raycasting uses them -> move into the example

# Depends on

- [0002 Run example from CLI](./0002-run-example-from-cli.md)
