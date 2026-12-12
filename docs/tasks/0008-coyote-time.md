---
created_at: 2026-12-12T21:50
---

# 0008 Coyote time

- jump still allowed shortly after walking off a ledge (default 0.1s, configurable)
- only after walking off, never after a jump (no free double jump)

# Depends on

- [0007 Jumping](./0007-jumping.md)

# Progress

- done, builds clean, not tested by hand
- `AirTime` component (s since grounded), updated in `detect_ground`; jump allowed while `<= coyote_time`
- jump sets `AirTime` to infinity -> no coyote after jump; also starts at infinity so no jump when spawned mid-air
