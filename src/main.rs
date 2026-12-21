mod building;
mod camera;
mod config;
mod grid;
mod placement;
mod terrain;

use bevy::prelude::*;

use camera::CameraPlugin;
use grid::GridPlugin;
use placement::PlacementPlugin;
use terrain::TerrainPlugin;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, MeshPickingPlugin))
        .add_plugins((CameraPlugin, TerrainPlugin, GridPlugin, PlacementPlugin))
        .run();
}
