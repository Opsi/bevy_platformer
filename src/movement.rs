use avian2d::prelude::*;
use bevy::{app::RunFixedMainLoopSystems, prelude::*};

pub fn plugin(app: &mut App) {
    app.add_systems(
        RunFixedMainLoop,
        // before the fixed loop so presses land in this frame's fixed ticks
        read_input.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
    )
    .add_systems(FixedUpdate, (run, jump, apply_gravity, move_and_slide, detect_ground).chain())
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
#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(Velocity, Grounded, AirTime(f32::INFINITY))]
pub struct MovementConfig {
    /// px, full jump (held to apex)
    pub jump_height: f32,
    /// s, full jump
    pub time_to_apex: f32,
    /// gravity multiplier while falling
    pub fall_gravity_multiplier: f32,
    /// fraction of jump velocity kept when jump is released while rising
    pub jump_cut: f32,
    /// max fall speed in px/s
    pub terminal_velocity: f32,
    /// px/s
    pub max_run_speed: f32,
    /// px/s², while input is held
    pub ground_accel: f32,
    /// px/s², while input is released
    pub ground_decel: f32,
    pub air_accel: f32,
    pub air_decel: f32,
    /// s after walking off a ledge in which a jump is still allowed
    pub coyote_time: f32,
}

impl Default for MovementConfig {
    fn default() -> Self {
        Self {
            jump_height: 48.,
            time_to_apex: 0.4,
            fall_gravity_multiplier: 2.,
            jump_cut: 0.5,
            coyote_time: 0.1,
            terminal_velocity: 400.,
            max_run_speed: 150.,
            ground_accel: 1500.,
            ground_decel: 2000.,
            air_accel: 800.,
            air_decel: 400.,
        }
    }
}

impl MovementConfig {
    /// px/s², from h = g·t²/2
    pub fn gravity(&self) -> f32 {
        2. * self.jump_height / self.time_to_apex.powi(2)
    }

    /// px/s, from v = g·t
    pub fn jump_velocity(&self) -> f32 {
        2. * self.jump_height / self.time_to_apex
    }
}

/// px/s, integrated by us (not avian) since the body is kinematic.
#[derive(Component, Reflect, Default, Deref, DerefMut)]
#[reflect(Component)]
pub struct Velocity(pub Vec2);

/// Standing on a surface, updated every fixed tick.
#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct Grounded(pub bool);

/// s since last grounded, 0 while grounded. Set to infinity on jump -> no coyote jump after a jump.
#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct AirTime(pub f32);

/// Surfaces steeper than this (normal.y below) don't count as ground.
const MIN_GROUND_NORMAL_Y: f32 = 0.7;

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

fn run(
    time: Res<Time>,
    mut q: Query<(&mut Velocity, &MovementInput, &MovementConfig, &Grounded)>,
) {
    for (mut velocity, input, config, grounded) in &mut q {
        let (accel, decel) = if grounded.0 {
            (config.ground_accel, config.ground_decel)
        } else {
            (config.air_accel, config.air_decel)
        };
        let rate = if input.x_axis != 0. { accel } else { decel };
        let step = rate * time.delta_secs();
        let target = input.x_axis * config.max_run_speed;
        velocity.x += (target - velocity.x).clamp(-step, step);
    }
}

fn jump(mut q: Query<(&mut Velocity, &mut AirTime, &MovementInput, &MovementConfig)>) {
    for (mut velocity, mut air_time, input, config) in &mut q {
        if input.jump_pressed && air_time.0 <= config.coyote_time {
            velocity.y = config.jump_velocity();
            air_time.0 = f32::INFINITY;
        } else if !input.jump_held && velocity.y > 0. {
            // clamp instead of one-time multiply: idempotent, no release edge tracking needed
            velocity.y = velocity.y.min(config.jump_velocity() * config.jump_cut);
        }
    }
}

fn apply_gravity(time: Res<Time>, mut q: Query<(&mut Velocity, &MovementConfig)>) {
    for (mut velocity, config) in &mut q {
        let multiplier = if velocity.y < 0. {
            config.fall_gravity_multiplier
        } else {
            1.
        };
        let gravity = config.gravity() * multiplier;
        velocity.y = (velocity.y - gravity * time.delta_secs()).max(-config.terminal_velocity);
    }
}

fn move_and_slide(
    time: Res<Time>,
    move_and_slide: MoveAndSlide,
    mut q: Query<(Entity, &Collider, &mut Transform, &mut Velocity)>,
) {
    for (entity, collider, mut transform, mut velocity) in &mut q {
        let out = move_and_slide.move_and_slide(
            collider,
            transform.translation.xy(),
            0.,
            velocity.0,
            time.delta(),
            &MoveAndSlideConfig::default(),
            &SpatialQueryFilter::from_excluded_entities([entity]),
            |_| MoveAndSlideHitResponse::Accept,
        );
        transform.translation = out.position.extend(transform.translation.z);
        // velocity into hit surfaces is removed -> covers landing and ceiling hits
        velocity.0 = out.projected_velocity;
    }
}

fn detect_ground(
    time: Res<Time>,
    spatial_query: SpatialQuery,
    mut q: Query<(Entity, &Collider, &Transform, &mut Grounded, &mut AirTime)>,
) {
    for (entity, collider, transform, mut grounded, mut air_time) in &mut q {
        // not MoveAndSlide::cast_move: it ignores shapes touching at the origin, which ground always is
        let hit = spatial_query.cast_shape(
            collider,
            transform.translation.xy(),
            0.,
            Dir2::NEG_Y,
            &ShapeCastConfig::from_max_distance(1.),
            &SpatialQueryFilter::from_excluded_entities([entity]),
        );
        // normal1 is the hit surface's normal
        grounded.0 = hit.is_some_and(|hit| hit.normal1.y > MIN_GROUND_NORMAL_Y);
        air_time.0 = if grounded.0 {
            0.
        } else {
            air_time.0 + time.delta_secs()
        };
    }
}

