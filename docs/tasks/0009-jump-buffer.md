---
created_at: 2026-12-12T21:50
---

# 0009 Jump buffer

- jump press remembered for a short time (default 0.1s, configurable), fires as soon as jump possible (landing or coyote)
- jump released before buffered jump fires -> short hop
- pressing again while buffered refreshes timer

# Depends on

- [0007 Jumping](./0007-jumping.md)
