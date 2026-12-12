---
created_at: 2026-12-12T21:50
---

# 0005 Kinematic body and falling

- kinematic body, own velocity integration, collision via avian `MoveAndSlide`
- gravity + terminal velocity cap
- ground detection: 1px downward shape cast with player collider -> grounded state
- ceiling hit zeroes upward velocity

# Depends on

- [0004 Platforming example skeleton](./0004-platforming-example-skeleton.md)

# Progress

- done, builds clean, not tested by hand
- own `Velocity` component (avian's `LinearVelocity` would be integrated by avian too)
- ceiling hit + landing: no extra code, `MoveAndSlide` projects velocity onto hit surfaces -> into-surface part removed
- `Grounded(bool)` instead of marker: no insert/remove churn every tick
- `Velocity` + `Grounded` required by `MovementConfig`
- ground check via plain `SpatialQuery::cast_shape`: `MoveAndSlide::cast_move` ignores already-touching shapes -> never grounded; also avian's `normal1` = hit surface (not cast shape)
