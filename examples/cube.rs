use r_engine::*;
use std::time::Duration;

pub const CUBE_VERTICES: &[Vertex] = &[
    // Front face (+Z)
    Vertex {
        position: [-0.5, -0.5, 0.5],
        tex_coords: [0.0, 0.0],
    },
    Vertex {
        position: [0.5, -0.5, 0.5],
        tex_coords: [1.0, 0.0],
    },
    Vertex {
        position: [0.5, 0.5, 0.5],
        tex_coords: [1.0, 1.0],
    },
    Vertex {
        position: [-0.5, 0.5, 0.5],
        tex_coords: [0.0, 1.0],
    },
    // Back face (-Z)
    Vertex {
        position: [0.5, -0.5, -0.5],
        tex_coords: [0.0, 0.0],
    },
    Vertex {
        position: [-0.5, -0.5, -0.5],
        tex_coords: [1.0, 0.0],
    },
    Vertex {
        position: [-0.5, 0.5, -0.5],
        tex_coords: [1.0, 1.0],
    },
    Vertex {
        position: [0.5, 0.5, -0.5],
        tex_coords: [0.0, 1.0],
    },
    // Right face (+X)
    Vertex {
        position: [0.5, -0.5, 0.5],
        tex_coords: [0.0, 0.0],
    },
    Vertex {
        position: [0.5, -0.5, -0.5],
        tex_coords: [1.0, 0.0],
    },
    Vertex {
        position: [0.5, 0.5, -0.5],
        tex_coords: [1.0, 1.0],
    },
    Vertex {
        position: [0.5, 0.5, 0.5],
        tex_coords: [0.0, 1.0],
    },
    // Left face (-X)
    Vertex {
        position: [-0.5, -0.5, -0.5],
        tex_coords: [0.0, 0.0],
    },
    Vertex {
        position: [-0.5, -0.5, 0.5],
        tex_coords: [1.0, 0.0],
    },
    Vertex {
        position: [-0.5, 0.5, 0.5],
        tex_coords: [1.0, 1.0],
    },
    Vertex {
        position: [-0.5, 0.5, -0.5],
        tex_coords: [0.0, 1.0],
    },
    // Top face (+Y)
    Vertex {
        position: [-0.5, 0.5, 0.5],
        tex_coords: [0.0, 0.0],
    },
    Vertex {
        position: [0.5, 0.5, 0.5],
        tex_coords: [1.0, 0.0],
    },
    Vertex {
        position: [0.5, 0.5, -0.5],
        tex_coords: [1.0, 1.0],
    },
    Vertex {
        position: [-0.5, 0.5, -0.5],
        tex_coords: [0.0, 1.0],
    },
    // Bottom face (-Y)
    Vertex {
        position: [-0.5, -0.5, -0.5],
        tex_coords: [0.0, 0.0],
    },
    Vertex {
        position: [0.5, -0.5, -0.5],
        tex_coords: [1.0, 0.0],
    },
    Vertex {
        position: [0.5, -0.5, 0.5],
        tex_coords: [1.0, 1.0],
    },
    Vertex {
        position: [-0.5, -0.5, 0.5],
        tex_coords: [0.0, 1.0],
    },
];

pub const CUBE_INDICES: &[u32] = &[
    0, 1, 2, 2, 3, 0, // Front
    4, 5, 6, 6, 7, 4, // Back
    8, 9, 10, 10, 11, 8, // Right
    12, 13, 14, 14, 15, 12, // Left
    16, 17, 18, 18, 19, 16, // Top
    20, 21, 22, 22, 23, 20, // Bottom
];

fn main() {
    let mut engine = Engine::start().unwrap();
    let mut accumulator = Duration::ZERO;
    let tick_dt = Duration::from_millis(50);
    let mesh = engine.upload_mesh(CUBE_VERTICES, CUBE_INDICES);
    let texture = engine.upload_texture(include_bytes!("stone.png")).unwrap();
    while let Some(dt) = engine.next_frame() {
        let mouse_rotation = engine.input().mouse_delta();
        engine.camera().rotate(
            mouse_rotation.0 as f32 * 0.1,
            mouse_rotation.1 as f32 * -0.1,
        );
        let mut camera_movement = (0.0, 0.0, 0.0);
        for &key in engine.input().keys_down() {
            match key {
                KeyCode::KeyW => camera_movement.0 += 0.01,
                KeyCode::KeyA => camera_movement.1 -= 0.01,
                KeyCode::KeyD => camera_movement.1 += 0.01,
                KeyCode::KeyS => camera_movement.0 -= 0.01,
                KeyCode::Space => camera_movement.2 += 0.01,
                KeyCode::ShiftLeft => camera_movement.2 -= 0.01,
                _ => {}
            }
        }
        engine
            .camera()
            .translate_local(camera_movement.0, camera_movement.1, camera_movement.2);
        accumulator += dt.min(Duration::new(1, 0));
        while accumulator >= tick_dt {
            accumulator -= tick_dt;
        }
        engine.render(&[(&mesh, &texture)]).unwrap();
    }
}
