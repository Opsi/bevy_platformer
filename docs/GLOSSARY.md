# Glossary

## Example
Small self-contained scenario to test our systems and their interactions (like bevy/cargo examples). Reachable via Examples menu or `cargo run --example <name>`. Code in `src/examples/<name>.rs`, thin cargo wrapper in `examples/<name>.rs`.

## Grounded
Player stands on solid ground (detected by short downward cast). Required for a normal jump.

## Coyote time
Short window after walking off a ledge in which a jump is still allowed. Not granted after jumping.

## Jump buffer
Jump press remembered for a short window; fires as soon as a jump becomes possible (e.g. on landing).

## Variable jump height
Releasing jump early cuts upward velocity -> short hop vs full jump.

## Apex
Highest point of a jump, where vertical velocity crosses zero.

## Corner correction
Nudging the player sideways around a ceiling/ledge corner they barely clip, instead of stopping them.
