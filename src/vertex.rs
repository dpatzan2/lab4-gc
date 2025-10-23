use nalgebra_glm::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct Vertex {
    pub position: Vec3, // in screen space when rasterizing
}

impl Vertex {
    pub fn new(position: Vec3) -> Self {
        Self { position }
    }
}
