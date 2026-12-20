use bevy::prelude::*;

use crate::config::{CELL_SIZE, MAP_HEIGHT, MAP_WIDTH};

pub struct TerrainPlugin;

#[derive(Component)]
pub(crate) struct Terrain;

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_terrain);
    }
}

fn spawn_terrain(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(
            meshes.add(
                Plane3d::default()
                    .mesh()
                    .size(MAP_WIDTH as f32 * CELL_SIZE, MAP_HEIGHT as f32 * CELL_SIZE),
            ),
        ),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.36, 0.58, 0.24),
            perceptual_roughness: 1.0,
            ..default()
        })),
        Terrain,
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 10_000.0,
            ..default()
        },
        Transform::from_xyz(50.0, 100.0, 50.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
