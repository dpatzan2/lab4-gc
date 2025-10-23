use crate::{framebuffer::Framebuffer, vertex::Vertex};
use nalgebra_glm::Vec3;

fn edge_function(a: &Vec3, b: &Vec3, c: &Vec3) -> f32 {
    (c.x - a.x) * (b.y - a.y) - (c.y - a.y) * (b.x - a.x)
}

pub fn draw_triangle(framebuffer: &mut Framebuffer, v0: Vertex, v1: Vertex, v2: Vertex) {
    let a = v0.position;
    let b = v1.position;
    let c = v2.position;

    // Bounding box
    let min_x = a.x.min(b.x).min(c.x).floor() as i32;
    let min_y = a.y.min(b.y).min(c.y).floor() as i32;
    let max_x = a.x.max(b.x).max(c.x).ceil() as i32;
    let max_y = a.y.max(b.y).max(c.y).ceil() as i32;

    let area = edge_function(&a, &b, &c);
    if area.abs() < 1e-6 {
        return; // degenerate
    }

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let p = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, 0.0);
            let w0 = edge_function(&b, &c, &p) / area;
            let w1 = edge_function(&c, &a, &p) / area;
            let w2 = edge_function(&a, &b, &p) / area;

            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                // Interpolate depth
                let depth = a.z * w0 + b.z * w1 + c.z * w2;
                framebuffer.point(x, y, depth);
            }
        }
    }
}
