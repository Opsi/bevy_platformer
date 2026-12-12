use bevy::prelude::*;

use crate::{AppState, examples::ActiveExample};

const STATE: AppState = AppState::Example(ActiveExample::HelloWorld);

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(STATE), spawn_texts);
}

fn spawn_texts(mut commands: Commands) {
    let corner = |left, right, top, bottom| {
        (
            Text::new("Hello World"),
            Node {
                position_type: PositionType::Absolute,
                left,
                right,
                top,
                bottom,
                ..default()
            },
        )
    };
    let (edge, auto) = (px(4), Val::Auto);
    commands.spawn((
        DespawnOnExit(STATE),
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![
            Text::new("Hello World"),
            corner(edge, auto, edge, auto),
            corner(auto, edge, edge, auto),
            corner(edge, auto, auto, edge),
            corner(auto, edge, auto, edge),
        ],
    ));
}
