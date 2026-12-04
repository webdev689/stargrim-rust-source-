//! First person's arms and carbine (`tools/prototype/export.py`'s viewmodel), held at the hip before the eye and
//! drawn by a camera of their own over the world's, so they never sink into a wall. Holding the right mouse button
//! brings the sight to the eye.

use bevy::app::{HierarchyPropagatePlugin, Propagate};
use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::view::Tonemapping;
use bevy::world_serialization::WorldInstanceReady;

use crate::player::{self, Eye};
use crate::stage;

/// The layer only the viewmodel's camera draws.
pub const VIEWMODEL_LAYER: usize = 1;
/// The colours first person wears: one of export.py's schemes.
pub const SCHEME: &str = "navy";
/// How long the carbine takes from the hip to the sight, in seconds.
const AIM_SECONDS: f32 = 0.2;
/// The export's empty whose transform takes the viewmodel from the hip to down the sight.
const SIGHT: &str = "sight";

/// The viewmodel, as far from the hip to the sight as `aim` (0 the hip, 1 the sight), and the sight's place once
/// its model has loaded.
#[derive(Debug, Default, Component)]
pub struct Viewmodel {
    pub aim: f32,
    pub sight: Option<Transform>,
}

#[derive(Debug)]
pub struct ViewmodelPlugin;

impl Plugin for ViewmodelPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(HierarchyPropagatePlugin::<RenderLayers>::new(PostUpdate))
            .add_systems(Startup, spawn.after(player::spawn))
            .add_systems(Update, aim);
    }
}

/// The viewmodel's file under the generated folder, as export.py names it.
pub fn path(scheme: &str) -> String {
    format!("models/viewmodel-{scheme}.glb")
}

fn spawn(
    mut commands: Commands,
    eye: Single<Entity, With<Eye>>,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    let model = assets.load(GltfAssetLabel::Scene(0).from_asset(path(SCHEME)));
    commands.entity(*eye).with_children(|eye| {
        eye.spawn((
            Name::new("viewmodel camera"),
            Camera3d::default(),
            Camera { order: 1, ..default() },
            player::projection(),
            Tonemapping::AgX,
            stage::surroundings(&mut images),
            RenderLayers::layer(VIEWMODEL_LAYER),
        ));
        eye.spawn((
            Name::new("viewmodel"),
            Viewmodel::default(),
            WorldAssetRoot(model),
            Transform::default(),
            Visibility::default(),
            Propagate(RenderLayers::layer(VIEWMODEL_LAYER)),
        ))
        .observe(loaded);
    });
}

/// Once the model is in: its sight's place kept, and none of its meshes casting a shadow on the world, where they
/// are not.
fn loaded(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    named: Query<(&Name, &Transform)>,
    meshes: Query<(), With<Mesh3d>>,
    mut viewmodels: Query<&mut Viewmodel>,
) {
    let mut sight = None;
    for part in children.iter_descendants(ready.entity) {
        if meshes.contains(part) {
            commands.entity(part).insert(NotShadowCaster);
        }
        if let Ok((name, place)) = named.get(part)
            && name.as_str() == SIGHT
        {
            sight = Some(*place);
        }
    }
    match sight {
        Some(place) => debug!("the viewmodel's sight is at {place:?}"),
        None => warn!("the viewmodel has no `{SIGHT}`: make it again with tools/prototype/export.py"),
    }
    if let Ok(mut viewmodel) = viewmodels.get_mut(ready.entity) {
        viewmodel.sight = sight;
    }
}

/// `aim` after `seconds` more of the right button held (`aiming`) or let go.
pub fn eased(aim: f32, aiming: bool, seconds: f32) -> f32 {
    let step = seconds / AIM_SECONDS;
    if aiming { (aim + step).min(1.0) } else { (aim - step).max(0.0) }
}

/// The viewmodel's place before the eye at `aim`: the hip at 0, `sight` at 1, easing in and out between.
pub fn held(sight: Transform, aim: f32) -> Transform {
    let blend = aim * aim * (3.0 - 2.0 * aim);
    Transform {
        translation: Vec3::ZERO.lerp(sight.translation, blend),
        rotation: Quat::IDENTITY.slerp(sight.rotation, blend),
        scale: Vec3::ONE,
    }
}

fn aim(
    buttons: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    mut viewmodels: Query<(&mut Viewmodel, &mut Transform)>,
) {
    for (mut viewmodel, mut place) in &mut viewmodels {
        viewmodel.aim = eased(viewmodel.aim, buttons.pressed(MouseButton::Right), time.delta_secs());
        if let Some(sight) = viewmodel.sight {
            *place = held(sight, viewmodel.aim);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sight_comes_up_in_its_time_and_goes_back_down() {
        let up = (0..10).fold(0.0, |aim, _| eased(aim, true, AIM_SECONDS / 4.0));
        assert_eq!(up, 1.0, "at the eye after AIM_SECONDS, and no further");
        assert!((eased(1.0, false, AIM_SECONDS / 2.0) - 0.5).abs() < 1e-6, "half way down in half the time");
        assert_eq!(eased(0.1, false, AIM_SECONDS), 0.0, "and no lower than the hip");
    }

    #[test]
    fn the_hip_is_where_the_forge_placed_it_and_the_sight_where_its_empty_is() {
        let sight = Transform::from_xyz(-0.18, 0.02, 0.1).with_rotation(Quat::from_rotation_z(0.2));
        assert_eq!(held(sight, 0.0), Transform::IDENTITY);
        let full = held(sight, 1.0);
        assert!(full.translation.distance(sight.translation) < 1e-6);
        assert!(full.rotation.angle_between(sight.rotation) < 1e-5);
    }

    #[test]
    fn the_files_are_the_ones_the_export_writes() {
        let export = include_str!("../../../tools/prototype/export.py");
        assert!(export.contains("f'viewmodel-{scheme}.glb'"), "export.py names the viewmodel so");
        assert_eq!(path("navy"), "models/viewmodel-navy.glb");
        assert!(export.contains(&format!("'{SIGHT}'")), "export.py names the sight's empty so");
    }
}
