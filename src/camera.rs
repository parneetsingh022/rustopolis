use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::{CursorIcon, PrimaryWindow, SystemCursorIcon};

#[derive(Component)]
pub struct MainCamera;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_camera, initialize_cursor))
            .add_systems(Update, (mouse_drag, mouse_scroll));
    }
}

fn initialize_cursor(mut commands: Commands, window: Single<Entity, With<PrimaryWindow>>) {
    commands
        .entity(*window)
        .insert(CursorIcon::System(SystemCursorIcon::Grab));
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 100.0, 100.0).looking_at(Vec3::ZERO, Vec3::Y),
        MainCamera,
    ));
}

fn mouse_drag(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut camera: Single<&mut Transform, With<MainCamera>>,
    window: Single<Entity, With<PrimaryWindow>>,
) {
    if mouse.pressed(MouseButton::Left) {
        // Set the cursor to grabbing cursor on mouse press.
        commands
            .entity(*window)
            .insert(CursorIcon::System(SystemCursorIcon::Grabbing));

        let sensitivity = 0.2;

        let delta = motion.delta;

        if delta != Vec2::ZERO {
            camera.translation.x -= delta.x * sensitivity;
            camera.translation.z -= delta.y * sensitivity;
        }
    }

    if mouse.just_released(MouseButton::Left) {
        // Set the cursor to grab cursor on mouse release.
        commands
            .entity(*window)
            .insert(CursorIcon::System(SystemCursorIcon::Grab));
    }
}

fn mouse_scroll(
    scroll: Res<AccumulatedMouseScroll>,
    mut camera: Single<&mut Transform, With<MainCamera>>,
) {
    // Use lower sensitivity for pixel-based scrolling (trackpads)
    // because it typically produces larger delta values than mouse wheels.
    let sensitivity = match scroll.unit {
        MouseScrollUnit::Line => 0.05,
        MouseScrollUnit::Pixel => 0.002,
    };

    let delta = scroll.delta.y;
    let zoom_factor = (-delta * sensitivity).exp();

    let old_height = camera.translation.y;
    camera.translation.y *= zoom_factor;
    camera.translation.y = camera.translation.y.clamp(5.0, 200.0);

    camera.translation.z += camera.translation.y - old_height;
}
