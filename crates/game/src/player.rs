//! First person: the body walks the deck and turns left and right; its eye, a camera at the forge figure's eye
//! height, looks up and down. A click takes the mouse for looking, Escape gives it back.

use std::f32::consts::FRAC_PI_2;

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::render::view::Tonemapping;
use bevy::window::{CursorGrabMode, CursorOptions};

use crate::stage;

/// The forge figure's eye over its feet, in metres (`tools/prototype/export.py` prints it).
pub const EYE_HEIGHT: f32 = 1.62;
/// How far the view turns for each pixel the mouse moves, in radians.
const TURN_PER_PIXEL: f32 = 0.002;
/// How far the eye may look up or down: just short of straight, where turning left and right would spin it.
const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;
/// The walking pace, in metres a second.
const WALK_SPEED: f32 = 3.0;
/// Where first person starts: on the deck's middle, looking along -z at the crates.
const START: Vec3 = Vec3::new(0.0, 0.0, 2.0);

/// The player's body: where it stands, and which way it faces as `yaw` (radians, turning left from -z).
#[derive(Debug, Default, Component)]
pub struct Body {
    pub yaw: f32,
}

/// The player's eye, a child of the body, and how far it looks up as `pitch` (radians).
#[derive(Debug, Default, Component)]
pub struct Eye {
    pub pitch: f32,
}

#[derive(Debug)]
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn).add_systems(Update, (grab, look, walk).chain());
    }
}

/// The lens first person sees through: the forge's (22.5 mm across Blender's 36 mm film on No Shores' 320 by 200
/// screen), as a height in angle, so the arms sit on screen where the forge drew them.
pub fn projection() -> Projection {
    Projection::from(PerspectiveProjection { fov: 2.0 * (18.0_f32 / 22.5 / 1.6).atan(), near: 0.01, ..default() })
}

pub fn spawn(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.spawn((
        Name::new("player"),
        Body::default(),
        Transform::from_translation(START),
        Visibility::default(),
        children![(
            Name::new("eye"),
            Eye::default(),
            Camera3d::default(),
            projection(),
            Tonemapping::AgX,
            stage::surroundings(&mut images),
            Transform::from_xyz(0.0, EYE_HEIGHT, 0.0),
        )],
    ));
}

/// The yaw and pitch after the mouse moves `moved` pixels: right turns right, up looks up, never past straight.
pub fn turned(yaw: f32, pitch: f32, moved: Vec2) -> (f32, f32) {
    (yaw - moved.x * TURN_PER_PIXEL, (pitch - moved.y * TURN_PER_PIXEL).clamp(-PITCH_LIMIT, PITCH_LIMIT))
}

/// How far the body goes in `seconds`: `wish` is the keys' way (x right, y ahead), turned by `yaw`, at walking pace
/// whichever way it is.
pub fn step(wish: Vec2, yaw: f32, seconds: f32) -> Vec3 {
    let way = wish.normalize_or_zero();
    let facing = Quat::from_rotation_y(yaw);
    (facing * Vec3::NEG_Z * way.y + facing * Vec3::X * way.x) * WALK_SPEED * seconds
}

/// The way the keys held ask to walk: W and S ahead and back, A and D left and right.
fn wish(keys: &ButtonInput<KeyCode>) -> Vec2 {
    let axis = |plus, minus| f32::from(u8::from(keys.pressed(plus))) - f32::from(u8::from(keys.pressed(minus)));
    Vec2::new(axis(KeyCode::KeyD, KeyCode::KeyA), axis(KeyCode::KeyW, KeyCode::KeyS))
}

fn grab(mut cursor: Single<&mut CursorOptions>, mouse: Res<ButtonInput<MouseButton>>, keys: Res<ButtonInput<KeyCode>>) {
    if mouse.just_pressed(MouseButton::Left) {
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    }
    if keys.just_pressed(KeyCode::Escape) {
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
    }
}

fn look(
    cursor: Single<&CursorOptions>,
    moved: Res<AccumulatedMouseMotion>,
    body: Single<(&mut Body, &mut Transform), Without<Eye>>,
    eye: Single<(&mut Eye, &mut Transform), Without<Body>>,
) {
    if cursor.grab_mode == CursorGrabMode::None || moved.delta == Vec2::ZERO {
        return;
    }
    let (mut body, mut body_place) = body.into_inner();
    let (mut eye, mut eye_place) = eye.into_inner();
    (body.yaw, eye.pitch) = turned(body.yaw, eye.pitch, moved.delta);
    body_place.rotation = Quat::from_rotation_y(body.yaw);
    eye_place.rotation = Quat::from_rotation_x(eye.pitch);
}

fn walk(keys: Res<ButtonInput<KeyCode>>, time: Res<Time>, body: Single<(&Body, &mut Transform)>) {
    let (body, mut place) = body.into_inner();
    place.translation += step(wish(&keys), body.yaw, time.delta_secs());
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    fn near(a: Vec3, b: Vec3) -> bool {
        a.distance(b) < 1e-5
    }

    #[test]
    fn the_mouse_turns_the_body_and_tilts_the_eye() {
        let (yaw, pitch) = turned(0.0, 0.0, Vec2::new(-100.0, -50.0));
        assert!(yaw > 0.0, "the mouse to the left turns left");
        assert!(pitch > 0.0, "the mouse up looks up");
    }

    #[test]
    fn the_eye_never_looks_past_straight_up_or_down() {
        assert_eq!(turned(0.0, 0.0, Vec2::new(0.0, -1e6)).1, PITCH_LIMIT);
        assert_eq!(turned(0.0, 0.0, Vec2::new(0.0, 1e6)).1, -PITCH_LIMIT);
    }

    #[test]
    fn w_walks_ahead_and_a_diagonal_is_no_faster() {
        assert!(near(step(Vec2::Y, 0.0, 1.0), Vec3::NEG_Z * WALK_SPEED));
        assert!((step(Vec2::ONE, 0.0, 1.0).length() - WALK_SPEED).abs() < 1e-5);
        assert_eq!(step(Vec2::ZERO, 0.0, 1.0), Vec3::ZERO);
    }

    #[test]
    fn ahead_is_where_the_body_faces() {
        // a quarter turn left faces -x
        assert!(near(step(Vec2::Y, FRAC_PI_2, 1.0), Vec3::NEG_X * WALK_SPEED));
        assert!(near(step(Vec2::X, FRAC_PI_2, 1.0), Vec3::NEG_Z * WALK_SPEED), "and right is then ahead of before");
    }

    /// The systems as the game runs them, with the mouse taken, for one frame of a tenth of a second.
    fn one_frame(press: Option<KeyCode>, moved: Vec2) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .insert_resource(AccumulatedMouseMotion { delta: moved })
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Assets<Image>>()
            .add_systems(Startup, spawn)
            .add_systems(Update, (look, walk).chain());
        app.world_mut().spawn(CursorOptions { grab_mode: CursorGrabMode::Locked, ..default() });
        app.update();
        if let Some(key) = press {
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        }
        app.update();
        app
    }

    #[test]
    fn holding_w_walks_the_body_ahead() {
        let mut app = one_frame(Some(KeyCode::KeyW), Vec2::ZERO);
        let place = app.world_mut().query_filtered::<&Transform, With<Body>>().single(app.world()).unwrap();
        assert!(place.translation.z < START.z, "it went along -z");
        assert!((place.translation.y).abs() < 1e-6, "on the deck");
    }

    #[test]
    fn the_eye_rides_the_body_at_the_figures_eye_height() {
        let mut app = one_frame(None, Vec2::new(-40.0, -20.0));
        let world = app.world_mut();
        let body = *world.query_filtered::<&Transform, With<Body>>().single(world).unwrap();
        let eye = *world.query_filtered::<&Transform, With<Eye>>().single(world).unwrap();
        assert!(body.rotation.to_euler(EulerRot::YXZ).0 > 0.0, "the body turned left");
        assert!(eye.rotation.to_euler(EulerRot::YXZ).1 > 0.0, "the eye looked up");
        assert_eq!(eye.translation, Vec3::new(0.0, EYE_HEIGHT, 0.0));
    }
}
