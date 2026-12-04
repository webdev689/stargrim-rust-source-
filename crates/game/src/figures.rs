//! The Vanguard set in each of its colour schemes, as `tools/prototype/export.py` makes them: standing on the deck
//! ahead of first person at low ready, facing back.

use bevy::prelude::*;

/// export.py's colour schemes (vanguard.py's `SCHEMES`), left to right.
pub const SCHEMES: [&str; 3] = ["navy", "slate", "desert"];
/// How far ahead of the deck's middle they stand, and how far apart, in metres.
pub const AHEAD: f32 = 2.5;
const APART: f32 = 1.5;

#[derive(Debug)]
pub struct FiguresPlugin;

impl Plugin for FiguresPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn);
    }
}

/// A figure's file under the generated folder, as export.py names it.
pub fn path(scheme: &str) -> String {
    format!("models/vanguard-{scheme}.glb")
}

/// Where the `index`th scheme's figure stands: a line across the way first person looks, the middle one ahead.
pub fn standing(index: usize) -> Transform {
    let across = (index as f32 - (SCHEMES.len() - 1) as f32 / 2.0) * APART;
    Transform::from_xyz(across, 0.0, -AHEAD)
}

fn spawn(mut commands: Commands, assets: Res<AssetServer>) {
    for (index, scheme) in SCHEMES.into_iter().enumerate() {
        commands.spawn((
            Name::new(format!("vanguard {scheme}")),
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(path(scheme)))),
            standing(index),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_stand_in_a_line_ahead_the_middle_one_straight_ahead() {
        assert_eq!(standing(1).translation, Vec3::new(0.0, 0.0, -AHEAD));
        assert_eq!(standing(0).translation.x, -standing(2).translation.x);
        assert!(standing(0).translation.x < 0.0, "the first on the left");
    }

    #[test]
    fn the_schemes_and_files_are_the_ones_the_forge_makes() {
        let export = include_str!("../../../tools/prototype/export.py");
        let vanguard = include_str!("../../../tools/prototype/vanguard.py");
        assert!(export.contains("f'vanguard-{scheme}.glb'"), "export.py names a figure so");
        for scheme in SCHEMES {
            assert!(vanguard.contains(&format!("'{scheme}':")), "vanguard.py has the scheme {scheme}");
        }
        assert_eq!(path("slate"), "models/vanguard-slate.glb");
    }
}
