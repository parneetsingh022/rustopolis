use bevy::prelude::*;

use crate::{
    config::{CELL_SIZE, MAP_HEIGHT, MAP_WIDTH},
    placement::SelectedBuilding,
};

#[derive(Debug, Default, Clone)]
pub struct Cell {
    pub occupied_by: Option<Entity>,
}

#[derive(Resource)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Cell>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![Cell::default(); width * height],
        }
    }

    /// Returns an immutable reference to the cell at (x, z).
    /// Returns None if the coordinates are outside the grid.
    pub fn get(&self, x: usize, z: usize) -> Option<&Cell> {
        if x >= self.width || z >= self.height {
            return None;
        }

        self.cells.get(z * self.width + x)
    }

    /// Returns a mutable reference to the cell at (x, z).
    /// Returns None if the coordinates are outside the grid.
    pub fn get_mut(&mut self, x: usize, z: usize) -> Option<&mut Cell> {
        if x >= self.width || z >= self.height {
            return None;
        }

        self.cells.get_mut(z * self.width + x)
    }

    /// Converts a 3D world position into 2D grid coordinates.
    ///
    /// The terrain is centered at the world origin (0, 0, 0),
    /// while grid coordinates start at (0, 0) in the corner.
    ///
    /// Only the X and Z coordinates are used because Y represents height.
    ///
    /// Returns:
    /// - `Some((x, z))` if the position is inside the grid.
    /// - `None` if the position is outside the grid.
    ///
    /// Example for a 256 × 256 grid with a cell size of 1:
    /// - World (-128, 0, -128) -> Grid (0, 0)
    /// - World (0, 0, 0)       -> Grid (128, 128)
    /// - World (127, 0, 127)   -> Grid (255, 255)
    pub fn world_to_grid(&self, position: Vec3) -> Option<(usize, usize)> {
        // Calculate the distance from the world origin to the grid edges.
        let half_width = self.width as f32 * CELL_SIZE / 2.0;
        let half_height = self.height as f32 * CELL_SIZE / 2.0;

        // Shift the origin to the grid corner and convert world units to cells.
        let x = ((position.x + half_width) / CELL_SIZE).floor();
        let z = ((position.z + half_height) / CELL_SIZE).floor();

        // Reject positions outside the grid boundaries.
        if x < 0.0 || z < 0.0 || x >= self.width as f32 || z >= self.height as f32 {
            return None;
        }

        Some((x as usize, z as usize))
    }

    /// Converts grid coordinates into the world position
    /// at the center of the corresponding cell.
    pub fn grid_to_world(&self, x: usize, z: usize) -> Vec3 {
        let half_width = self.width as f32 * CELL_SIZE / 2.0;
        let half_height = self.height as f32 * CELL_SIZE / 2.0;

        // Offset by half a cell to reach its center.
        let world_x = (x as f32 + 0.5) * CELL_SIZE - half_width;
        let world_z = (z as f32 + 0.5) * CELL_SIZE - half_height;

        Vec3::new(world_x, 0.0, world_z)
    }

    pub fn can_place(&self, x: usize, z: usize, size: UVec2) -> bool {
        for dx in 0..size.x as usize {
            for dz in 0..size.y as usize {
                let Some(cell) = self.get(x + dx, z + dz) else {
                    return false;
                };

                if cell.occupied_by.is_some() {
                    return false;
                }
            }
        }

        true
    }

    pub fn occupy(&mut self, x: usize, z: usize, size: UVec2, entity: Entity) {
        for dx in 0..size.x as usize {
            for dz in 0..size.y as usize {
                if let Some(cell) = self.get_mut(x + dx, z + dz) {
                    cell.occupied_by = Some(entity);
                }
            }
        }
    }
}

pub struct GridPlugin;

impl Plugin for GridPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Grid::new(MAP_WIDTH, MAP_HEIGHT))
            .add_systems(Update, draw_grid);
    }
}

fn draw_grid(mut gizmos: Gizmos, grid: Res<Grid>, selected: Res<SelectedBuilding>) {
    // Hide the grid if nothing is selected to be placed.
    if selected.current().is_none() {
        return;
    }

    let half_width = grid.width as f32 * CELL_SIZE / 2.0;
    let half_height = grid.height as f32 * CELL_SIZE / 2.0;

    let color = Color::srgba(1.0, 1.0, 1.0, 0.2);

    // Draw lines parallel to the Z-axis.
    for x in 0..=grid.width {
        let x = x as f32 * CELL_SIZE - half_width;

        gizmos.line(
            Vec3::new(x, 0.02, -half_height),
            Vec3::new(x, 0.02, half_height),
            color,
        );
    }

    // Draw lines parallel to the X-axis.
    for z in 0..=grid.height {
        let z = z as f32 * CELL_SIZE - half_height;

        gizmos.line(
            Vec3::new(-half_width, 0.02, z),
            Vec3::new(half_width, 0.02, z),
            color,
        );
    }
}
