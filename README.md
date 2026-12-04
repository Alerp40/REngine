# REngine

A minimal, low-boilerplate 3D rendering engine in Rust built on top of `wgpu` and `winit`.
REngine hides repetitive graphics and windowing boilerplate behind a small, flat API while leaving control of the game loop and architecture completely up to the user.

## Philosophy

- You own the loop. Instead of forcing trait callbacks, REngine pumps window events internally and drives frames through `while let Some(dt) = engine.next_frame()`, so it's easy to plug in a fixed-timestep accumulator without tying your game to the framerate.
- Immediate draw submission. You upload meshes and textures once, get back opaque handles, and pass `&[(&Mesh, &Texture)]` to `engine.render(...)` each frame.
- Small surface area, deep enough for real projects. Everything you need is `Engine`, `Camera`, `Input`, `Mesh`, `Texture`, `Vertex`, and `KeyCode`. You trade away some low-level rendering control, and there isn't a bunch of extra tooling or math bolted on. The whole point is to get graphics and controls up and running quickly with a low learning curve, without having to jump into a massive rendering library or a 10+ year old convoluted game engine.

## Features (v0.1)

- `wgpu` 3D forward renderer with depth testing (`Depth32Float`) and back-face culling (CCW)
- `Mesh` uploading from raw `&[Vertex]` + `&[u32]` index buffers
- `Texture` loading from PNG/JPEG bytes (`sRGB`, nearest-neighbor sampling)
- Built-in first-person perspective `Camera` (yaw/pitch with clamping, local translation, configurable FOV, automatic resize handling)
- Polling `Input` for held keys (`KeyCode`) and raw mouse delta, with automatic cursor grab/hide (`Esc` exits)

## Getting Started

Add `r_engine` to your `Cargo.toml` (via path or Git):

```toml
[dependencies]
r_engine = { git = "https://github.com/Alerp40/REngine" }
```

> Requires a Rust toolchain supporting **edition 2024** and a GPU backend supported by `wgpu` (Vulkan, Metal, or DX12).

### Minimal Example

```rust
use r_engine::*;
use std::time::Duration;

fn main() -> anyhow::Result<()> {
    let mut engine = Engine::start()?;

    let mesh = engine.upload_mesh(VERTICES, INDICES);
    let texture = engine.upload_texture(include_bytes!("stone.png"))?;

    let mut accumulator = Duration::ZERO;
    let tick_dt = Duration::from_millis(50);

    while let Some(dt) = engine.next_frame() {
        let (dx, dy) = engine.input().mouse_delta();
        engine.camera().rotate(dx as f32 * 0.1, dy as f32 * -0.1);

        let mut forward = 0.0;
        let mut right = 0.0;
        let mut up = 0.0;

        if engine.input().is_key_down(KeyCode::KeyW) { forward += 0.01; }
        if engine.input().is_key_down(KeyCode::KeyS) { forward -= 0.01; }
        if engine.input().is_key_down(KeyCode::KeyD) { right += 0.01; }
        if engine.input().is_key_down(KeyCode::KeyA) { right -= 0.01; }
        if engine.input().is_key_down(KeyCode::Space) { up += 0.01; }
        if engine.input().is_key_down(KeyCode::ShiftLeft) { up -= 0.01; }

        engine.camera().translate_local(forward, right, up);

        // Fixed-timestep update hook
        accumulator += dt.min(Duration::from_secs(1));
        while accumulator >= tick_dt {
            accumulator -= tick_dt;
        }

        engine.render(&[(&mesh, &texture)])?;
    }

    Ok(())
}
```

### Running the Included Example

A full runnable textured-cube demo with free-fly camera controls (`WASD` to move, `Space`/`Left Shift` for up/down, mouse to look, `Esc` to quit) lives in [`examples/cube.rs`](examples/cube.rs):

```bash
cargo run --example cube
```
## API Overview

| Type | Key Methods / Fields | Description |
| --- | --- | --- |
| `Engine` | `start()`, `next_frame()`, `upload_mesh(...)`, `upload_texture(...)`, `input()`, `camera()`, `render(...)` | Owns the window, event loop, renderer, input, and camera. |
| `Camera` | `position()`, `set_position(...)`, `translate_local(fwd, right, up)`, `rotate(yaw, pitch)`, `set_fov(deg)` | Right-handed 3D perspective camera (angles in degrees). |
| `Input` | `is_key_down(key)`, `keys_down()`, `mouse_delta()` | Per-frame keyboard and raw mouse motion state. |
| `Vertex` | `position: [f32; 3]`, `tex_coords: [f32; 2]` | `#[repr(C)]` vertex format passed to `upload_mesh`. |
| `Mesh` | — | Opaque GPU vertex + index buffer handle. |
| `Texture` | — | Opaque GPU 2D texture + sampler bind group handle. |
| `KeyCode` | — | Re-export of `winit::keyboard::KeyCode`. |

## Project Structure

```text
src/
├── lib.rs                # Public API re-exports
├── engine.rs             # Window/event pumping, main loop, and Input state
├── camera.rs             # 3D perspective camera math
├── renderer.rs           # wgpu setup, mesh/texture upload, draw pass
├── renderer/texture.rs   # Image decoding, GPU texture & depth buffer helpers
└── shader.wgsl           # Vertex + fragment WGSL shader
examples/
├── cube.rs               # Textured cube + free-fly camera example
└── stone.png             # Example texture
```

## Status

Very early (`v0.1.0`). I'm building this alongside a voxel game and adding features as I actually need them (transforms, lighting, etc.), so things will change.
