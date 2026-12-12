use bevy::{
    input_focus::{
        FocusCause, InputFocus,
        directional_navigation::{DirectionalNavigation, DirectionalNavigationMap},
    },
    math::CompassOctant,
    prelude::*,
    ui_widgets::{Activate, Button},
};

use crate::AppState;

const TEXT_COLOR: Color = Color::srgb(0.9, 0.9, 0.9);
const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const FOCUSED_BUTTON: Color = Color::srgb(0.35, 0.75, 0.35);

pub fn menu_plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::MainMenu), spawn_main_menu)
        .add_systems(Update, (navigate_menu, highlight_focused_button))
        .add_observer(focus_on_hover)
        .add_observer(main_menu_action);
}

#[derive(Component)]
enum MainMenuAction {
    Examples,
    Quit,
}

fn spawn_main_menu(
    mut commands: Commands,
    mut nav_map: ResMut<DirectionalNavigationMap>,
    mut focus: ResMut<InputFocus>,
) {
    let column = commands
        .spawn((
            DespawnOnExit(AppState::MainMenu),
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(8),
                ..default()
            },
            children![(
                Text::new("le Bevy Platformer"),
                TextFont::from_font_size(32.),
                TextColor(TEXT_COLOR),
                Node {
                    margin: UiRect::bottom(px(24)),
                    ..default()
                },
            )],
        ))
        .id();
    let buttons = [
        ("Examples", MainMenuAction::Examples),
        ("Quit", MainMenuAction::Quit),
    ]
    .map(|(label, action)| spawn_button(&mut commands, column, label, action));
    nav_map.clear();
    nav_map.add_looping_edges(&buttons, CompassOctant::South);
    focus.set(buttons[0], FocusCause::Navigated);
}

fn spawn_button(
    commands: &mut Commands,
    parent: Entity,
    label: &str,
    action: impl Bundle,
) -> Entity {
    commands
        .spawn((
            ChildOf(parent),
            Button,
            action,
            Node {
                width: px(120),
                padding: UiRect::all(px(4)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(NORMAL_BUTTON),
            children![(
                Text::new(label),
                TextFont::from_font_size(16.),
                TextColor(TEXT_COLOR),
            )],
        ))
        .id()
}

fn navigate_menu(keys: Res<ButtonInput<KeyCode>>, mut nav: DirectionalNavigation) {
    let direction = if keys.any_just_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
        CompassOctant::North
    } else if keys.any_just_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
        CompassOctant::South
    } else {
        return;
    };
    // no focus / no neighbor (e.g. outside a menu) is fine
    let _ = nav.navigate(direction);
}

fn focus_on_hover(
    over: On<PointerOver>,
    buttons: Query<(), With<Button>>,
    mut focus: ResMut<InputFocus>,
) {
    if buttons.contains(over.entity) {
        focus.set(over.entity, FocusCause::Navigated);
    }
}

fn highlight_focused_button(
    focus: Res<InputFocus>,
    mut buttons: Query<(Entity, &mut BackgroundColor), With<Button>>,
) {
    for (entity, mut color) in &mut buttons {
        color.0 = if focus.get() == Some(entity) {
            FOCUSED_BUTTON
        } else {
            NORMAL_BUTTON
        };
    }
}

fn main_menu_action(
    activate: On<Activate>,
    actions: Query<&MainMenuAction>,
    mut app_exit: MessageWriter<AppExit>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    match actions.get(activate.entity) {
        Ok(MainMenuAction::Examples) => next_state.set(AppState::ExamplesMenu),
        Ok(MainMenuAction::Quit) => {
            app_exit.write(AppExit::Success);
        }
        Err(_) => {}
    }
}
