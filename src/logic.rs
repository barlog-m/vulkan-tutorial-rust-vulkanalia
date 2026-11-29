use glam::Vec3;
use crate::transform::Transform;

pub fn box_update(transform: &mut Transform, delta_time: f64) {
    transform.rotate(Vec3::new(0.0, 0.0, delta_time as f32));
}
