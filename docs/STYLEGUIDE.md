# Styleguide

## Examples
- one module per Example in `src/examples/<name>.rs`, registered in `ActiveExample`
- `examples/<name>.rs` only calls `bevy_platformer::run(...)`, no logic

## Dependencies
- no extra crates for trivial things (e.g. arg parsing)

## Tests
- no tests by default; add one only to prevent a bug we hit from coming back
