use bevy::{prelude::*, window::PrimaryWindow};

use crate::config::CELL_SIZE;
use crate::{camera::MainCamera, grid::Grid};

pub struct PlacementPlugin;

impl Plugin for PlacementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_tree_preview)
            .add_systems(Update, update_hovered_cell);
    }
}

fn update_hovered_cell(
    mut commands: Commands,
    window: Single<&Window, With<PrimaryWindow>>,
    camera_query: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    preview: Single<(&mut Transform, &mut Visibility, &WorldAssetRoot), With<TreePreview>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut grid: ResMut<Grid>,
    mut gizmos: Gizmos,
) {
    let (camera, camera_transform) = *camera_query;
    let (mut transform, mut visibility, model) = preview.into_inner();

    // Hide the preview if the cursor is outside the terrain.
    *visibility = Visibility::Hidden;

    let Some(cursor) = window.cursor_position() else {
        return;
    };

    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor) else {
        return;
    };

    let Some(position) = ray.plane_intersection_point(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))
    else {
        return;
    };

    let Some((x, z)) = grid.world_to_grid(position) else {
        return;
    };

    // Snap the preview to the center of the hovered cell.
    let center = grid.grid_to_world(x, z);

    transform.translation = center;

    let Some(cell) = grid.get(x, z) else {
        return;
    };

    let available = cell.occupied_by.is_none();

    // Only show the preview on available cells.
    if available {
        *visibility = Visibility::Inherited;
    }

    let color = if available {
        Color::srgb(0.0, 1.0, 0.0)
    } else {
        Color::srgb(1.0, 0.0, 0.0)
    };

    // Highlight the hovered cell.
    gizmos.rect(
        Isometry3d::new(
            center + Vec3::Y * 0.05,
            Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        ),
        Vec2::splat(CELL_SIZE),
        color,
    );

    // Place a permanent tree on left-click.
    if available && mouse.just_pressed(MouseButton::Left) {
        let tree = commands
            .spawn((WorldAssetRoot(model.0.clone()), *transform, Tree))
            .id();

        if let Some(cell) = grid.get_mut(x, z) {
            cell.occupied_by = Some(tree);
        }

        *visibility = Visibility::Hidden;

        println!("Tree placed at ({}, {})", x, z);
    }
}

#[derive(Component)]
pub struct TreePreview;

#[derive(Component)]
pub struct Tree;

fn spawn_tree_preview(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        WorldAssetRoot(asset_server.load("models/vegetation/trees/broadleaf_01.glb#Scene0")),
        Transform::from_scale(Vec3::splat(0.5)),
        Visibility::Hidden,
        TreePreview,
    ));
}
