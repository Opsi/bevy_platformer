---
created_at: 2026-12-12T21:50
---

# 0007 jumping

- config via `jump_height` + `time_to_apex` -> derive gravity + jump velocity (replaces raw gravity)
- `fall_gravity_multiplier` for snappier descent
- variable jump height: releasing jump early cuts upward velocity

# Depends on

- [0006 Running](./0006-running.md)

# Progress

- done, builds clean, not tested by hand
- `gravity()` / `jump_velocity()` derived on `MovementConfig`, `gravity` field gone
- jump only when grounded (prev tick)
- jump cut: while rising + not held, clamp `velocity.y` to `jump_velocity * jump_cut` (idempotent, no release edge tracking)
