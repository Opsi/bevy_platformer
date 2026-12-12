use bevy::{
    input_focus::{
        FocusCause, InputFocus,
        directional_navigation::{DirectionalNavigation, DirectionalNavigationMap},
    },
    math::CompassOctant,
    prelude::*,
    ui_widgets::{Activate, Button},
};

use crate::{ActiveExample, AppState};

const TEXT_COLOR: Color = Color::srgb(0.9, 0.9, 0.9);
const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const FOCUSED_BUTTON: Color = Color::srgb(0.35, 0.75, 0.35);

pub fn menu_plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::MainMenu), spawn_main_menu)
        .add_systems(OnEnter(AppState::ExamplesMenu), spawn_examples_menu)
        .add_systems(
            Update,
            (navigate_menu, highlight_focused_button, back_on_esc),
        )
        .add_observer(focus_on_hover)
        .add_observer(main_menu_action)
        .add_observer(examples_menu_action);
}

#[derive(Component)]
enum MainMenuAction {
    Examples,
    Quit,
}

#[derive(Component)]
enum ExamplesMenuAction {
    Start(ActiveExample),
    Back,
}

fn spawn_main_menu(
    commands: Commands,
    nav_map: ResMut<DirectionalNavigationMap>,
    focus: ResMut<InputFocus>,
) {
    spawn_menu(
        commands,
        nav_map,
        focus,
        AppState::MainMenu,
        "le Bevy Platformer",
        [
            ("Examples", MainMenuAction::Examples),
            ("Quit", MainMenuAction::Quit),
        ],
    );
}

fn spawn_examples_menu(
    commands: Commands,
    nav_map: ResMut<DirectionalNavigationMap>,
    focus: ResMut<InputFocus>,
) {
    let buttons = ActiveExample::ALL
        .map(|example| (example.name(), ExamplesMenuAction::Start(example)))
        .into_iter()
        .chain([("Back", ExamplesMenuAction::Back)]);
    spawn_menu(
        commands,
        nav_map,
        focus,
        AppState::ExamplesMenu,
        "Examples",
        buttons,
    );
}

/// Title + column of buttons with looping keyboard nav, first button focused.
fn spawn_menu<'a>(
    mut commands: Commands,
    mut nav_map: ResMut<DirectionalNavigationMap>,
    mut focus: ResMut<InputFocus>,
    state: AppState,
    title: &str,
    buttons: impl IntoIterator<Item = (&'a str, impl Component)>,
) {
    let column = commands
        .spawn((
            DespawnOnExit(state),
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
                Text::new(title),
                TextFont::from_font_size(32.),
                TextColor(TEXT_COLOR),
                Node {
                    margin: UiRect::bottom(px(24)),
                    ..default()
                },
            )],
        ))
        .id();
    let buttons: Vec<_> = buttons
        .into_iter()
        .map(|(label, action)| spawn_button(&mut commands, column, label, action))
        .collect();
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

fn examples_menu_action(
    activate: On<Activate>,
    actions: Query<&ExamplesMenuAction>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    match actions.get(activate.entity) {
        Ok(ExamplesMenuAction::Start(example)) => next_state.set(AppState::Example(*example)),
        Ok(ExamplesMenuAction::Back) => next_state.set(AppState::MainMenu),
        Err(_) => {}
    }
}

fn back_on_esc(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    match state.get() {
        AppState::MainMenu => {}
        AppState::ExamplesMenu => next_state.set(AppState::MainMenu),
        AppState::Example(_) => next_state.set(AppState::ExamplesMenu),
    }
}
