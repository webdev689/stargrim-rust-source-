//! Stargrim, first person on Bevy. For now one stage: the forge's prototype in the engine, walked and looked
//! around in first person, the arms and carbine before the eye.

mod figures;
mod player;
mod stage;
mod viewmodel;

use std::time::Duration;

use bevy::diagnostic::{FrameTimeDiagnosticsPlugin, LogDiagnosticsPlugin};
use bevy::prelude::*;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;

/// Where the forge's models are (`tools/prototype/export.py`), from the folder Bevy loads from. Under `cargo run`
/// that is this crate's, and the models are the checkout's `generated/`, outside git; an installed build runs
/// without cargo, from its own folder, and carries them beside it.
fn generated() -> &'static str {
    if std::env::var_os("CARGO_MANIFEST_DIR").is_some() { "../../generated" } else { "generated" }
}
/// Set in the environment, the game logs its frame time each second, and each render pass's time on the GPU where the
/// driver offers timestamps.
pub const PERF: &str = "STARGRIM_PERF";
/// The longest a frame counts for, so a stall carries nothing further than a tenth of a second would.
pub const LONGEST_FRAME: Duration = Duration::from_millis(100);

/// The game, ready to run.
pub fn app() -> App {
    let mut app = App::new();
    let window = Window { title: "Stargrim".to_owned(), ..default() };
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin { primary_window: Some(window), ..default() })
            .set(AssetPlugin { file_path: generated().to_owned(), ..default() }),
    )
    .add_plugins((stage::StagePlugin, player::PlayerPlugin, viewmodel::ViewmodelPlugin, figures::FiguresPlugin));
    steady(&mut app);
    if std::env::var_os(PERF).is_some() {
        app.add_plugins((
            FrameTimeDiagnosticsPlugin::default(),
            LogDiagnosticsPlugin::default(),
            RenderDiagnosticsPlugin,
        ));
    }
    app
}

/// No frame counts for longer than `LONGEST_FRAME`.
fn steady(app: &mut App) {
    app.insert_resource(Time::<Virtual>::from_max_delta(LONGEST_FRAME));
}

#[cfg(test)]
mod tests {
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    #[test]
    fn a_two_second_stall_counts_as_a_tenth_of_a_second() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(2)));
        steady(&mut app);
        app.update();
        app.update();
        assert_eq!(app.world().resource::<Time>().delta(), LONGEST_FRAME);
    }
}
