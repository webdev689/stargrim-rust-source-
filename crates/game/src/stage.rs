//! The stage the prototype was shot on (`tools/prototype/scene.py`), in the engine: a dark deck, four crates ahead
//! with a glowing band each, and the key, rim and fill lights, in Blender's units turned into Bevy's.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

use crate::figures::AHEAD;
use crate::viewmodel::VIEWMODEL_LAYER;

/// Blender's sun strength (W/m²) to lux, and a lamp's watts to lumens, as Blender's glTF export and Bevy's import
/// carry them, at the exposure Bevy calibrated to Blender's (`Exposure::BLENDER`, its camera's default).
const LUX_PER_SUN_WATT: f32 = 683.0;
const LUMENS_PER_LAMP_WATT: f32 = 683.0;
/// Bevy's emission is in nits: Blender's strength 1 is white at that exposure (as `export.py`'s NITS_PER_STRENGTH).
const NITS_PER_STRENGTH: f32 = 998.0;

/// The deck's side, in metres.
const DECK: f32 = 60.0;

/// One crate ahead: its middle on the deck (x, z: ahead is -z), its side, and its turn about the vertical in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crate {
    pub x: f32,
    pub z: f32,
    pub side: f32,
    pub turn: f32,
}

/// The prototype's crates, as scene.py lays them along the aim.
pub const CRATES: [Crate; 4] = [
    Crate { x: 1.6, z: -6.0, side: 0.9, turn: 20.0 },
    Crate { x: -2.2, z: -9.0, side: 1.2, turn: -10.0 },
    Crate { x: 3.5, z: -12.0, side: 1.4, turn: 35.0 },
    Crate { x: -0.6, z: -15.0, side: 1.0, turn: 5.0 },
];

#[derive(Debug)]
pub struct StagePlugin;

impl Plugin for StagePlugin {
    fn build(&self, app: &mut App) {
        // the sky's colour at the horizon, where first person looks; the sky's light comes from `surroundings`
        app.insert_resource(ClearColor(Color::srgb_u8(70, 62, 60)))
            .insert_resource(GlobalAmbientLight::NONE)
            .add_systems(Startup, (deck, crates, lights));
    }
}

/// The light of scene.py's sky, for a camera: brown at the horizon and below, dark blue above, at the sky's strength
/// (0.6, Blender's W/m² per steradian, in nits). Metal reflects it, as it reflects Blender's world.
pub fn surroundings(images: &mut Assets<Image>) -> EnvironmentMapLight {
    let horizon = Color::srgb_u8(128, 110, 100);
    EnvironmentMapLight::hemispherical_gradient(images, Color::srgb_u8(22, 26, 36), horizon, horizon)
        .with_intensity(0.6 * LUX_PER_SUN_WATT)
}

fn deck(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.spawn((
        Name::new("deck"),
        Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(DECK / 2.0)))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb_u8(48, 50, 54),
            metallic: 0.4,
            perceptual_roughness: 0.5,
            ..default()
        })),
    ));
}

/// The place of a crate's body, standing on the deck.
pub fn crate_place(each: Crate) -> Transform {
    Transform::from_xyz(each.x, each.side / 2.0, each.z).with_rotation(Quat::from_rotation_y(each.turn.to_radians()))
}

/// The place of its glowing band: a hair wider than the crate, three quarters up.
pub fn band_place(each: Crate) -> Transform {
    Transform::from_xyz(each.x, each.side * 0.75, each.z)
        .with_rotation(Quat::from_rotation_y(each.turn.to_radians()))
        .with_scale(Vec3::new(each.side * 1.01, 0.03, each.side * 1.01))
}

fn crates(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let body = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(70, 72, 66),
        metallic: 0.3,
        perceptual_roughness: 0.6,
        ..default()
    });
    let band = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(255, 150, 60),
        emissive: LinearRgba::from(Color::srgb_u8(255, 150, 60)) * 4.0 * NITS_PER_STRENGTH,
        perceptual_roughness: 0.3,
        ..default()
    });
    let unit = meshes.add(Cuboid::from_length(1.0));
    for each in CRATES {
        commands.spawn((
            Name::new("crate"),
            Mesh3d(meshes.add(Cuboid::from_length(each.side))),
            MeshMaterial3d(body.clone()),
            crate_place(each),
        ));
        commands.spawn((Name::new("crate band"), Mesh3d(unit.clone()), MeshMaterial3d(band.clone()), band_place(each)));
    }
}

/// A light at `at` facing `to`; it lights the world and first person's arms alike. Blender's area lights are soft,
/// so each lamp here has a radius, half its area light's size.
fn aimed(at: Vec3, to: Vec3) -> (Transform, RenderLayers) {
    (Transform::from_translation(at).looking_at(to, Vec3::Y), RenderLayers::from_layers(&[0, VIEWMODEL_LAYER]))
}

fn lights(mut commands: Commands) {
    // scene.py's key sun, rim and fill, from Blender's axes (x, y, z up) to Bevy's (x, z up, -y), as the figures
    // come: they face +z, back at first person, so the key and fill light their fronts and the rim their backs
    let middle = Vec3::new(0.0, 1.2, -AHEAD);
    commands.spawn((
        Name::new("key"),
        DirectionalLight {
            illuminance: 3.2 * LUX_PER_SUN_WATT,
            color: Color::srgb(1.0, 0.93, 0.85),
            shadow_maps_enabled: true,
            ..default()
        },
        aimed(Vec3::new(3.0, 6.0, 4.0 - AHEAD), middle),
    ));
    commands.spawn((
        Name::new("rim"),
        PointLight {
            intensity: 600.0 * LUMENS_PER_LAMP_WATT,
            color: Color::srgb(0.55, 0.75, 1.0),
            range: 30.0,
            radius: 1.0,
            ..default()
        },
        aimed(Vec3::new(-2.5, 2.6, -3.0 - AHEAD), middle),
    ));
    commands.spawn((
        Name::new("fill"),
        PointLight {
            intensity: 120.0 * LUMENS_PER_LAMP_WATT,
            color: Color::srgb(0.8, 0.85, 1.0),
            range: 30.0,
            radius: 1.5,
            ..default()
        },
        aimed(Vec3::new(-3.0, 1.5, 2.0 - AHEAD), middle),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crates_stand_on_the_deck_ahead() {
        for each in CRATES {
            let place = crate_place(each);
            assert!((place.translation.y - each.side / 2.0).abs() < 1e-6, "its foot on the deck");
            assert!(place.translation.z < 0.0, "ahead of first person, who looks along -z");
        }
    }

    #[test]
    fn a_band_rings_its_crate_three_quarters_up() {
        let each = CRATES[1];
        let band = band_place(each);
        assert_eq!(band.rotation, crate_place(each).rotation);
        assert!((band.translation.y - each.side * 0.75).abs() < 1e-6);
        assert!(band.scale.x > each.side && band.scale.z > each.side, "a hair wider than the crate");
    }

    #[test]
    fn a_blender_lamp_watt_is_the_lumens_its_gltf_export_carries_into_bevy() {
        // Blender's glTF export writes a lamp's watts as candela, W / 4π · 683; Bevy's import reads candela as
        // lumens, · 4π
        let candela = 683.0 / (4.0 * std::f32::consts::PI);
        assert!((candela * 4.0 * std::f32::consts::PI - LUMENS_PER_LAMP_WATT).abs() < 1e-3);
    }

    #[test]
    fn blenders_white_emission_is_a_thousand_nits() {
        assert!((NITS_PER_STRENGTH - 1.2 * 2.0_f32.powf(9.7)).abs() < 1.0);
    }
}
