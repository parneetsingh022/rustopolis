mod camera;
mod terrain;

use bevy::prelude::*;
use bevy_mod_outline::OutlinePlugin;

use camera::CameraPlugin;
use terrain::TerrainPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(OutlinePlugin::JUMP_FLOOD)
        .add_plugins((CameraPlugin, TerrainPlugin))
        .add_plugins(MeshPickingPlugin)
        .run();
}
