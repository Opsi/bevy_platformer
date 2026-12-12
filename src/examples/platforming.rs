use avian2d::prelude::*;
use bevy::prelude::*;

use crate::{
    AppState,
    examples::ActiveExample,
    movement::{MovementConfig, MovementInput},
};

const STATE: AppState = AppState::Example(ActiveExample::Platforming);

const PLAYER_WIDTH: f32 = 16.;
const PLAYER_RADIUS: f32 = PLAYER_WIDTH / 2.;
/// straight part of the capsule, between its two half circles
const CAPSULE_LENGTH: f32 = 4.;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(STATE), (spawn_level, spawn_player));
}

fn spawn_level(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let material = materials.add(Color::srgb(0.4, 0.4, 0.45));
    // (name, center, size) in the 640x360 screen
    let solids = [
        ("Ground Left", vec2(-180., -150.), vec2(280., 60.)),
        ("Ground Right", vec2(180., -150.), vec2(280., 60.)),
        ("Pit Floor", vec2(0., -175.), vec2(80., 10.)),
        ("Wall Left", vec2(-315., 0.), vec2(10., 360.)),
        ("Wall Right", vec2(315., 0.), vec2(10., 360.)),
        ("Platform Low", vec2(-120., -60.), vec2(80., 10.)),
        ("Platform Mid", vec2(60., 0.), vec2(80., 10.)),
        ("Platform High", vec2(200., 70.), vec2(60., 10.)),
    ];
    for (name, center, size) in solids {
        commands.spawn((
            Name::new(name),
            DespawnOnExit(STATE),
            RigidBody::Static,
            Collider::rectangle(size.x, size.y),
            Mesh2d(meshes.add(Rectangle::from_size(size))),
            MeshMaterial2d(material.clone()),
            Transform::from_translation(center.extend(0.)),
        ));
    }
}

/// 16x24, origin at center: box covers bottom half, capsule rounds off the top.
fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let box_size = vec2(PLAYER_WIDTH, 12.);
    let box_center = vec2(0., -6.);
    // lower half circle centered on box top -> straight sides continue from the box
    let capsule_center = vec2(0., CAPSULE_LENGTH / 2.);
    let material = materials.add(Color::srgb(0.9, 0.5, 0.2));

    commands.spawn((
        Name::new("Player"),
        DespawnOnExit(STATE),
        MovementInput::default(),
        MovementConfig::default(),
        RigidBody::Kinematic,
        Collider::compound(vec![
            (
                box_center,
                Rotation::default(),
                Collider::rectangle(box_size.x, box_size.y),
            ),
            (
                capsule_center,
                Rotation::default(),
                Collider::capsule(PLAYER_RADIUS, CAPSULE_LENGTH),
            ),
        ]),
        TransformInterpolation,
        Transform::from_xyz(-200., -100., 1.),
        Visibility::default(),
        children![
            (
                Mesh2d(meshes.add(Rectangle::from_size(box_size))),
                MeshMaterial2d(material.clone()),
                Transform::from_translation(box_center.extend(0.)),
            ),
            (
                Mesh2d(meshes.add(Capsule2d::new(PLAYER_RADIUS, CAPSULE_LENGTH))),
                MeshMaterial2d(material),
                Transform::from_translation(capsule_center.extend(0.)),
            ),
        ],
    ));
}
