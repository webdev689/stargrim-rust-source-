//! Stargrim's window: the game as `game::app` builds it.
// a released build opens its window alone, without a console beside it
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> bevy::app::AppExit {
    game::app().run()
}
