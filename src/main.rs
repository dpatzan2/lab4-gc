mod color;
mod framebuffer;
mod obj;
mod triangle;
mod vertex;

use color::Color;
use framebuffer::Framebuffer;
use nalgebra_glm::{rotate_vec3, Vec2, Vec3, Vec4};
use triangle::draw_triangle;
use vertex::Vertex;

use minifb::{Key, Window, WindowOptions};
use image::{ImageBuffer, Rgb};

fn viewport_transform(width: f32, height: f32) -> [[f32; 4]; 4] {
    // Map NDC [-1,1] to screen coords
    [
        [width / 2.0, 0.0, 0.0, width / 2.0],
        [0.0, -height / 2.0, 0.0, height / 2.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

fn apply_viewport(p: Vec3, vp: [[f32; 4]; 4]) -> Vec3 {
    let v = Vec4::new(p.x, p.y, p.z, 1.0);
    let m = |row: usize| -> f32 { vp[row][0] * v.x + vp[row][1] * v.y + vp[row][2] * v.z + vp[row][3] * v.w };
    let out = Vec4::new(m(0), m(1), m(2), m(3));
    Vec3::new(out.x, out.y, out.z)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let width = 800usize;
    let height = 800usize;
    let mut window = Window::new(
        "Lab4 - OBJ Triangles",
        width,
        height,
        WindowOptions::default(),
    )?;
    let mut fb = Framebuffer::new(width, height);

    let args: Vec<String> = std::env::args().collect();
    let model_path = if args.len() > 1 {
        args[1].clone()
    } else {
        "assets/models/SpaceShip.obj".to_string()
    };

    let mesh = obj::load_obj_mesh(&model_path)?;

    // Normalize model to center and reasonable size in NDC
    let (min, max) = obj::compute_bbox(&mesh.positions);
    let center = (min + max) * 0.5;
    let size = (max - min);
    let max_extent = size.x.max(size.y).max(size.z).max(1e-6);
    let target = 1.6; // fit into [-0.8,0.8]
    let scale = target / max_extent;

    // Precompute transformed vertices in NDC
    let mut ndc_positions: Vec<Vec3> = Vec::with_capacity(mesh.positions.len());
    let rotate_side = std::f32::consts::FRAC_PI_2; // 90° en Y para verla de lado
    for p in &mesh.positions {
        let centered = *p - center; // center
        let rotated = rotate_vec3(&centered, rotate_side, &Vec3::new(0.0, 1.0, 0.0));
        let scaled = rotated * scale; // scale
        // no perspective: just orthographic to NDC
        ndc_positions.push(Vec3::new(scaled.x, scaled.y, scaled.z));
    }

    let vp = viewport_transform(width as f32, height as f32);

    // Render loop
    while window.is_open() && !window.is_key_down(Key::Escape) {
    fb.clear(0x101018);
    fb.set_current_color(Color::new(170, 170, 170).to_hex());

        // Iterate faces (indices) manually in triples
        for tri in mesh.indices.chunks_exact(3) {
            let i0 = tri[0] as usize;
            let i1 = tri[1] as usize;
            let i2 = tri[2] as usize;

            let p0_ndc = ndc_positions[i0];
            let p1_ndc = ndc_positions[i1];
            let p2_ndc = ndc_positions[i2];

            // To screen
            let s0 = apply_viewport(p0_ndc, vp);
            let s1 = apply_viewport(p1_ndc, vp);
            let s2 = apply_viewport(p2_ndc, vp);

            draw_triangle(&mut fb, Vertex::new(s0), Vertex::new(s1), Vertex::new(s2));
        }

    window.update_with_buffer(&fb.buffer, width, height)?;

        // Optional: press S to save a PNG screenshot
        if window.is_key_down(Key::S) {
            let mut img = ImageBuffer::<Rgb<u8>, Vec<u8>>::new(width as u32, height as u32);
            for y in 0..height {
                for x in 0..width {
                    let px = fb.buffer[y * width + x];
                    let r = ((px >> 16) & 0xFF) as u8;
                    let g = ((px >> 8) & 0xFF) as u8;
                    let b = (px & 0xFF) as u8;
                    img.put_pixel(x as u32, y as u32, Rgb([r, g, b]));
                }
            }
            let _ = img.save("screenshot.png");
        }
    }

    Ok(())
}

