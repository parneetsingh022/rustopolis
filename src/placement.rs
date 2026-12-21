use bevy::{prelude::*, window::PrimaryWindow};

use crate::building::BuildingKind;
use crate::config::CELL_SIZE;
use crate::{camera::MainCamera, grid::Grid};

/// Tracks the building currently selected for placement.
///
/// Defaults to `None` when no building is selected. Once a building
/// is selected, a preview follows the cursor until the selection is cleared.
#[derive(Resource, Default)]
pub struct SelectedBuilding {
    kind: Option<BuildingKind>,
}

impl SelectedBuilding {
    pub fn select(&mut self, kind: BuildingKind) {
        self.kind = Some(kind);
    }

    pub fn deselect(&mut self) {
        self.kind = None
    }

    pub fn current(&self) -> Option<BuildingKind> {
        self.kind
    }
}

pub struct PlacementPlugin;

impl Plugin for PlacementPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectedBuilding>()
            .add_systems(Startup, spawn_asset_preview)
            .add_systems(
                Update,
                (toggle_asset, update_asset_preview, update_hovered_cell).chain(),
            );
    }
}

#[derive(Component)]
pub struct AssetPreview;

#[derive(Component)]
pub struct Asset;

fn spawn_asset_preview(mut commands: Commands) {
    commands.spawn((Transform::default(), Visibility::Hidden, AssetPreview));
}

fn toggle_asset(keyboard: Res<ButtonInput<KeyCode>>, mut selected: ResMut<SelectedBuilding>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        selected.deselect();
    }

    if keyboard.just_pressed(KeyCode::KeyC) {
        let next = match selected.current() {
            None => BuildingKind::Tree,
            Some(BuildingKind::Tree) => BuildingKind::Cottage,
            Some(BuildingKind::Cottage) => BuildingKind::Tree,
        };

        selected.select(next);
    }
}

fn update_asset_preview(
    mut commands: Commands,
    selected: Res<SelectedBuilding>,
    asset_server: Res<AssetServer>,
    preview: Single<Entity, With<AssetPreview>>,
) {
    // Skip updating the preview if the selected building hasn't changed.
    if !selected.is_changed() {
        return;
    }

    let Some(building) = selected.current() else {
        return;
    };

    commands
        .entity(*preview)
        .insert(WorldAssetRoot(asset_server.load(building.model())));
}

fn update_hovered_cell(
    mut commands: Commands,
    window: Single<&Window, With<PrimaryWindow>>,
    camera_query: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    selected: Res<SelectedBuilding>,
    preview: Single<(&mut Transform, &mut Visibility, &WorldAssetRoot), With<AssetPreview>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut grid: ResMut<Grid>,
    mut gizmos: Gizmos,
) {
    let (camera, camera_transform) = camera_query.into_inner();
    let (mut transform, mut visibility, model) = preview.into_inner();

    // Hide the preview until a valid placement is found.
    *visibility = Visibility::Hidden;

    let Some(building) = selected.current() else {
        return;
    };

    // Find the world position under the cursor.
    let Some(position) = cursor_world_position(&window, camera, camera_transform) else {
        return;
    };

    // Find the hovered grid cell.
    let Some((x, z)) = grid.world_to_grid(position) else {
        return;
    };

    let size = building.size();
    let center = building_center(grid.grid_to_world(x, z), size);
    let available = grid.can_place(x, z, size);

    transform.translation = center;

    draw_placement_highlight(&mut gizmos, center, size, available);

    if !available {
        return;
    }

    *visibility = Visibility::Inherited;

    // Place the building on left-click.
    if mouse.just_pressed(MouseButton::Left) {
        let entity = spawn_building(&mut commands, model, *transform, building);

        grid.occupy(x, z, size, entity);

        *visibility = Visibility::Hidden;
    }
}

/// Projects the mouse cursor onto the ground plane at Y = 0.
fn cursor_world_position(
    window: &Window,
    camera: &Camera,
    camera_transform: &GlobalTransform,
) -> Option<Vec3> {
    let cursor = window.cursor_position()?;
    let ray = camera.viewport_to_world(camera_transform, cursor).ok()?;

    ray.plane_intersection_point(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))
}

/// Calculates the center of a building's grid footprint.
fn building_center(cell_center: Vec3, size: UVec2) -> Vec3 {
    cell_center
        + Vec3::new(
            (size.x - 1) as f32 * CELL_SIZE / 2.0,
            0.0,
            (size.y - 1) as f32 * CELL_SIZE / 2.0,
        )
}

/// Draws the building footprint in green or red based on availability.
fn draw_placement_highlight(gizmos: &mut Gizmos, center: Vec3, size: UVec2, available: bool) {
    let color = if available {
        Color::srgb(0.0, 1.0, 0.0) // green
    } else {
        Color::srgb(1.0, 0.0, 0.0) // red
    };

    gizmos.rect(
        Isometry3d::new(
            center + Vec3::Y * 0.05,
            Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        ),
        size.as_vec2() * CELL_SIZE,
        color,
    );
}

/// Spawns a permanent building and returns its entity ID.
fn spawn_building(
    commands: &mut Commands,
    model: &WorldAssetRoot,
    transform: Transform,
    building: BuildingKind,
) -> Entity {
    commands
        .spawn((WorldAssetRoot(model.0.clone()), transform, building, Asset))
        .id()
}
