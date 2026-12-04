//! Stargrim, first person on Bevy. For now one stage: the forge's prototype in the engine, walked and looked
//! around in first person, the arms and carbine before the eye.

mod figures;
mod player;
mod stage;
mod viewmodel;

use bevy::prelude::*;

/// Where the forge writes the models the game loads (`tools/prototype/export.py`), from this crate's folder: they are
/// generated, so they live outside git.
const GENERATED: &str = "../../generated";

/// The game, ready to run.
pub fn app() -> App {
    let mut app = App::new();
    let window = Window { title: "Stargrim".to_owned(), ..default() };
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin { primary_window: Some(window), ..default() })
            .set(AssetPlugin { file_path: GENERATED.to_owned(), ..default() }),
    )
    .add_plugins((stage::StagePlugin, player::PlayerPlugin, viewmodel::ViewmodelPlugin, figures::FiguresPlugin));
    app
}
