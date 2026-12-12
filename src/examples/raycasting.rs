use avian2d::prelude::*;
use bevy::{
    color::palettes::tailwind::{AMBER_300, GREEN_500},
    prelude::*,
    window::PrimaryWindow,
};

use crate::{AppState, examples::ActiveExample};

const STATE: AppState = AppState::Example(ActiveExample::Raycasting);

const CASTS_X: u32 = 8;
const RAY_DIST: f32 = 20.;
const WIDTH: f32 = 75.;
const HEIGHT: f32 = 40.;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(STATE), setup)
        .add_systems(
            Update,
            (mouse_follow_system, raycaster_color_system).run_if(in_state(STATE)),
        )
        .add_observer(on_player_root_spawned);
}

#[derive(Component)]
#[require(Transform)]
struct PlayerRoot;

#[derive(Component)]
struct MouseFollower;

fn mouse_follow_system(
    q_window: Query<&Window, With<PrimaryWindow>>,
    q_camera: Query<(&Camera, &GlobalTransform)>,
    mut q_follower: Query<&mut Transform, With<MouseFollower>>,
) {
    let window = q_window.single().unwrap();
    let (camera, camera_transform) = q_camera.single().unwrap();
    let mut follower_transform = q_follower.single_mut().unwrap();

    if let Some(cursor_pos) = window.cursor_position()
        && let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos)
    {
        follower_transform.translation.x = world_pos.x;
        follower_transform.translation.y = world_pos.y;
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        Name::new("Solid Rectangle"),
        DespawnOnExit(STATE),
        Mesh2d(meshes.add(Rectangle::new(25., 10.))),
        MeshMaterial2d(materials.add(Color::srgb(0.2, 0.7, 0.9))),
        Transform::from_xyz(250., 100., 0.0),
        Collider::rectangle(25., 10.),
    ));

    commands.spawn((
        Name::new("Solid Circle"),
        DespawnOnExit(STATE),
        Mesh2d(meshes.add(Circle::new(15.))),
        MeshMaterial2d(materials.add(Color::srgb(0.2, 0.7, 0.9))),
        Transform::from_xyz(-250., -100., 0.0),
        Collider::circle(15.),
    ));

    // the mouse-controlled, raycasted rectangle
    commands.spawn((
        Name::new("Ma-Boi"),
        DespawnOnExit(STATE),
        MouseFollower,
        PlayerRoot,
        RigidBody::Kinematic,
        Mesh2d(meshes.add(Rectangle::new(WIDTH, HEIGHT))),
        MeshMaterial2d(materials.add(Color::srgb(0.2, 0.7, 0.9))),
        Collider::rectangle(WIDTH, HEIGHT),
    ));
}

fn on_player_root_spawned(
    add: On<Add<PlayerRoot>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.entity(add.entity).with_children(|parent| {
        let step_width = WIDTH / (CASTS_X - 1) as f32;
        let query_filter = SpatialQueryFilter::default().with_excluded_entities([add.entity]);

        for i in 0..CASTS_X {
            let x = (i as f32 * step_width) - (WIDTH / 2.);
            parent.spawn((
                Transform::from_xyz(x, -(WIDTH / 2.), 0.5),
                Name::new(format!("PlayerBottomBoxRaycaster-{}", i)),
                RayCaster::new(Vec2::ZERO, Dir2::SOUTH)
                    .with_max_distance(RAY_DIST)
                    .with_query_filter(query_filter.clone()),
                Mesh2d(meshes.add(Segment2d::new(Vec2::ZERO, Dir2::SOUTH * RAY_DIST))),
                MeshMaterial2d(materials.add(Color::Srgba(AMBER_300))),
            ));
        }
    });
}

fn raycaster_color_system(
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut q_raycaster: Query<(&RayHits, &mut MeshMaterial2d<ColorMaterial>), With<RayCaster>>,
) {
    for (hits, mut material) in &mut q_raycaster {
        let color = if hits.is_empty() { GREEN_500 } else { AMBER_300 };
        material.0 = materials.add(Color::Srgba(color));
    }
}
