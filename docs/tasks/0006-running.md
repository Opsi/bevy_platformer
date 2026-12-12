---
created_at: 2026-12-12T21:50
---

# 0006 running

- left/right with accel/decel, separate ground + air values, max speed
- all values in `MovementConfig`

# Depends on

- [0005 Kinematic body and falling](./0005-kinematic-body-and-falling.md)

# Progress

- done, builds clean, not tested by hand
- `run` system: velocity.x moves toward `x_axis * max_run_speed` at accel (input held) or decel (released); ground vs air via `Grounded` from previous tick
- turning uses accel, no separate turn value
