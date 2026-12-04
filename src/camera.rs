use cgmath::*;
use std::f32::consts::FRAC_PI_2;

#[rustfmt::skip]
const OPENGL_TO_WGPU_MATRIX: cgmath::Matrix4<f32> = cgmath::Matrix4::from_cols(
    cgmath::Vector4::new(1.0, 0.0, 0.0, 0.0),
    cgmath::Vector4::new(0.0, 1.0, 0.0, 0.0),
    cgmath::Vector4::new(0.0, 0.0, 0.5, 0.0),
    cgmath::Vector4::new(0.0, 0.0, 0.5, 1.0),
);

const SAFE_FRAC_PI_2: f32 = FRAC_PI_2 - 0.0001;

pub struct Camera {
    pub(crate) position: Point3<f32>,
    yaw: Rad<f32>,
    pitch: Rad<f32>,
    aspect: f32,
    fovy: Rad<f32>,
    znear: f32,
    zfar: f32,
}

impl Camera {
    pub(crate) fn new<V: Into<Point3<f32>>, Y: Into<Rad<f32>>, P: Into<Rad<f32>>>(
        position: V,
        yaw: Y,
        pitch: P,
    ) -> Self {
        Self {
            position: position.into(),
            yaw: yaw.into(),
            pitch: pitch.into(),
            aspect: 16.0 / 9.0,
            fovy: Deg(45.0).into(),
            znear: 0.1,
            zfar: 100.0,
        }
    }

    pub fn forward(&self) -> [f32; 3] {
        let row = self.calc_matrix().row(2);
        [-row.x, -row.y, -row.z]
    }
    pub fn position(&self) -> [f32; 3] {
        return self.position.into();
    }
    pub fn set_position(&mut self, position: [f32; 3]) {
        self.position = point3(position[0], position[1], position[2]);
    }
    pub fn translate_local(&mut self, forward: f32, right: f32, up: f32) {
        let (yaw_sin, yaw_cos) = self.yaw.sin_cos();
        let forward_vec = Vector3::new(yaw_cos, 0.0, yaw_sin);
        let right_vec = Vector3::new(-yaw_sin, 0.0, yaw_cos);
        let forward_am = forward * forward_vec;
        let right_am = right * right_vec;
        self.position.y += up;
        let translation = forward_am + right_am;
        self.position += translation;
    }
    pub fn rotate(&mut self, yaw: f32, pitch: f32) {
        self.yaw += Deg(yaw).into();
        self.pitch += Deg(pitch).into();
        self.pitch.0 = self.pitch.0.clamp(-SAFE_FRAC_PI_2, SAFE_FRAC_PI_2);
    }

    pub fn set_fov(&mut self, fov: f32) {
        self.fovy = Deg(fov).into();
    }
    pub(crate) fn resize_proj(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.aspect = width as f32 / height as f32;
    }
    pub(crate) fn calc_proj_matrix(&self) -> Matrix4<f32> {
        OPENGL_TO_WGPU_MATRIX * perspective(self.fovy, self.aspect, self.znear, self.zfar)
    }
    pub(crate) fn calc_matrix(&self) -> Matrix4<f32> {
        let (sin_pitch, cos_pitch) = self.pitch.0.sin_cos();
        let (sin_yaw, cos_yaw) = self.yaw.0.sin_cos();

        Matrix4::look_to_rh(
            self.position,
            Vector3::new(cos_pitch * cos_yaw, sin_pitch, cos_pitch * sin_yaw).normalize(),
            Vector3::unit_y(),
        )
    }
}
