use nalgebra_glm::Vec3;
use tobj;

pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub indices: Vec<u32>,
}

pub fn load_obj_mesh(path: &str) -> Result<Mesh, Box<dyn std::error::Error>> {
    let (models, _mats) = tobj::load_obj(
        path,
        &tobj::LoadOptions {
            single_index: true,
            triangulate: true,
            ..Default::default()
        },
    )?;

    // Merge all models into a single mesh
    let mut positions = Vec::new();
    let mut indices = Vec::new();
    for m in models {
        let mesh = m.mesh;
        let base = positions.len() as u32;
        for v in mesh.positions.chunks_exact(3) {
            positions.push(Vec3::new(v[0], v[1], v[2]));
        }
        // Adjust indices by base
        indices.extend(mesh.indices.iter().map(|i| i + base));
    }

    Ok(Mesh { positions, indices })
}

pub fn compute_bbox(positions: &[Vec3]) -> (Vec3, Vec3) {
    let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
    let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for p in positions {
        min.x = min.x.min(p.x);
        min.y = min.y.min(p.y);
        min.z = min.z.min(p.z);
        max.x = max.x.max(p.x);
        max.y = max.y.max(p.y);
        max.z = max.z.max(p.z);
    }
    (min, max)
}
