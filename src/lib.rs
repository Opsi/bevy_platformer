use avian2d::prelude::*;
use bevy::{
    camera::ScalingMode, input_focus::directional_navigation::DirectionalNavigationPlugin,
    prelude::*, window::WindowResolution,
};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

mod examples;
mod menu;

pub use examples::ActiveExample;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum AppState {
    #[default]
    MainMenu,
    ExamplesMenu,
    Example(ActiveExample),
}

pub fn run() {
    App::new()
        .add_plugins((
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: WindowResolution::new(1280, 720),
                        // shortcut: UiScale is fixed at 2x, allow resizing once it follows window size
                        resizable: false,
                        ..default()
                    }),
                    ..default()
                }),
            DirectionalNavigationPlugin,
            // shared by all examples, they tweak config resources on enter
            PhysicsPlugins::default(),
            EguiPlugin::default(),
            WorldInspectorPlugin::new().run_if(examples::in_example),
        ))
        // lay out UI in 640x360 units
        .insert_resource(UiScale(2.))
        .init_state::<AppState>()
        .add_plugins((menu::menu_plugin, examples::examples_plugin))
        .add_systems(Startup, spawn_camera)
        .run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: 640.,
                height: 360.,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

// used by examples/raycasting.rs until it is ported (task 0003)
#[derive(Component)]
pub struct PlayerBottomBox;

#[derive(Component)]
pub struct PlayerBottomBoxCast;

#[derive(Component)]
pub struct PlayerBodyCollider;

#[derive(Component)]
#[require(Transform)]
pub struct PlayerRoot;
