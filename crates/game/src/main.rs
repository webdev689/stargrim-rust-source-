//! Stargrim's window: the game as `game::app` builds it.

fn main() -> bevy::app::AppExit {
    game::app().run()
}
