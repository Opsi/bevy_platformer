use bevy::{app::RunFixedMainLoopSystems, prelude::*};

pub fn plugin(app: &mut App) {
    app.add_systems(
        RunFixedMainLoop,
        // before the fixed loop so presses land in this frame's fixed ticks
        read_input.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
    )
    .add_systems(FixedPostUpdate, consume_jump_pressed);
}

/// Intent of a character, independent of the input device.
#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct MovementInput {
    /// -1 (left) to 1 (right)
    pub x_axis: f32,
    /// latched until the next fixed tick consumed it
    pub jump_pressed: bool,
    pub jump_held: bool,
}

/// Tuning values for character movement, tweak live in the inspector.
#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct MovementConfig {}

// shortcut: writes to every MovementInput, add a player marker once something else (AI, replay) drives one
fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut inputs: Query<&mut MovementInput>,
) {
    let key_axis = |neg: [KeyCode; 2], pos: [KeyCode; 2]| {
        keys.any_pressed(pos) as i8 as f32 - keys.any_pressed(neg) as i8 as f32
    };
    let mut x_axis = key_axis(
        [KeyCode::KeyA, KeyCode::ArrowLeft],
        [KeyCode::KeyD, KeyCode::ArrowRight],
    );
    let jump_keys = [KeyCode::Space, KeyCode::KeyK];
    let mut jump_just_pressed = keys.any_just_pressed(jump_keys);
    let mut jump_held = keys.any_pressed(jump_keys);

    for gamepad in &gamepads {
        x_axis += gamepad.left_stick().x + gamepad.dpad().x;
        jump_just_pressed |= gamepad.just_pressed(GamepadButton::South);
        jump_held |= gamepad.pressed(GamepadButton::South);
    }

    for mut input in &mut inputs {
        input.x_axis = x_axis.clamp(-1., 1.);
        input.jump_pressed |= jump_just_pressed;
        input.jump_held = jump_held;
    }
}

fn consume_jump_pressed(mut inputs: Query<&mut MovementInput>) {
    for mut input in &mut inputs {
        input.jump_pressed = false;
    }
}
