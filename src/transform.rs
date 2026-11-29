use glam::f32::{Mat4, Quat, Vec3};

pub struct Transform {
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,
    model_matrix: Mat4,
    is_matrix_dirty: bool,
}

impl Default for Transform {
    fn default() -> Self {
        Self::new()
    }
}

impl Transform {
    pub fn new() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::ONE,
            model_matrix: Mat4::IDENTITY,
            is_matrix_dirty: true,
        }
    }

    pub fn set_position(&mut self, new_position: Vec3) {
        self.position = new_position;
        self.is_matrix_dirty = true;
    }

    pub fn set_rotation(&mut self, new_rotation: Vec3) {
        self.rotation = new_rotation;
        self.is_matrix_dirty = true;
    }

    pub fn set_scale(&mut self, new_scale: Vec3) {
        self.scale = new_scale;
        self.is_matrix_dirty = true;
    }

    pub fn set_uniform_scale(&mut self, uniform_scale: f32) {
        self.scale = Vec3::splat(uniform_scale);
        self.is_matrix_dirty = true;
    }

    pub fn translate(&mut self, translation: Vec3) {
        self.position += translation;
        self.is_matrix_dirty = true;
    }

    pub fn rotate(&mut self, euler_angles: Vec3) {
        self.rotation += euler_angles;
        self.is_matrix_dirty = true;
    }

    pub fn scale(&mut self, scale_factors: Vec3) {
        self.scale *= scale_factors;
        self.is_matrix_dirty = true;
    }

    pub fn get_model_matrix(&mut self) -> &Mat4 {
        if self.is_matrix_dirty {
            self.update_model_matrix();
        }
        &self.model_matrix
    }

    fn update_model_matrix(&mut self) {
        let t = Mat4::from_translation(self.position);
        let qx = Quat::from_axis_angle(Vec3::X, self.rotation.x);
        let qy = Quat::from_axis_angle(Vec3::Y, self.rotation.y);
        let qz = Quat::from_axis_angle(Vec3::Z, self.rotation.z);
        let q = qz * qy * qx;
        let r = Mat4::from_quat(q);
        let s = Mat4::from_scale(self.scale);
        self.model_matrix = t * r * s;
        self.is_matrix_dirty = false;
    }
}
