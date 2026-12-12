---
created_at: 2026-12-12T21:50
---

# 0004 Platforming example skeleton

- new `platforming` example (registered + cargo wrapper)
- test level from hand-spawned rects: floor, few platforms, wall, gap (for coyote testing)
- player: compound collider, 16x12 box bottom + capsule r=8 top (24px total), basic shape visual
- movement plugin in `src/movement.rs`
- `MovementInput` (x axis, jump pressed, jump held), filled in `Update` from keyboard + gamepad, latched for `FixedUpdate`
- `MovementConfig` reflected component on player, tweakable in inspector
- movement logic runs in `FixedUpdate` 60Hz, transform interpolation on

# Progress

- done, builds clean, not tested by hand (no display in sandbox)
- input read in `RunFixedMainLoop` before fixed loop instead of `Update` (Update runs after FixedUpdate -> 1 frame lag); `jump_pressed` cleared in `FixedPostUpdate`
- fixed timestep set globally to 60Hz (bevy default 64Hz)
- `MovementConfig` still empty, fields come with 0005+
- player has no movement yet, just floats at spawn
