use bevy::prelude::*;

#[derive(Component, Copy, Clone, Debug)]
pub enum BuildingKind {
    Tree,
    Cottage,
}

impl BuildingKind {
    pub fn model(&self) -> &'static str {
        match self {
            Self::Tree => "models/vegetation/trees/broadleaf_01.glb#Scene0",
            Self::Cottage => "models/buildings/cottage/cottage_red.glb#Scene0",
        }
    }

    pub fn size(&self) -> UVec2 {
        match self {
            Self::Tree => UVec2::new(1, 1),
            Self::Cottage => UVec2::new(4, 4),
        }
    }
}
