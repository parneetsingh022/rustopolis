mod camera;
mod terrain;

use bevy::prelude::*;

use camera::CameraPlugin;
use terrain::TerrainPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins((CameraPlugin, TerrainPlugin))
        .add_plugins(MeshPickingPlugin)
        .run();
}
