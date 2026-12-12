use bevy::prelude::*;

use crate::AppState;

mod hello_world;
mod platforming;
mod raycasting;

/// Registry of all examples.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum ActiveExample {
    HelloWorld,
    Raycasting,
    Platforming,
}

impl ActiveExample {
    pub const ALL: [Self; 3] = [Self::HelloWorld, Self::Raycasting, Self::Platforming];

    pub fn name(self) -> &'static str {
        match self {
            Self::HelloWorld => "hello_world",
            Self::Raycasting => "raycasting",
            Self::Platforming => "platforming",
        }
    }

    fn plugin(self) -> fn(&mut App) {
        match self {
            Self::HelloWorld => hello_world::plugin,
            Self::Raycasting => raycasting::plugin,
            Self::Platforming => platforming::plugin,
        }
    }
}

pub fn examples_plugin(app: &mut App) {
    // called directly: fn-pointer plugins share one type name, add_plugins would reject duplicates
    for example in ActiveExample::ALL {
        example.plugin()(app);
    }
}

pub fn in_example(state: Res<State<AppState>>) -> bool {
    matches!(state.get(), AppState::Example(_))
}
