use crate::mesh::Mesh;
use crate::transform::Transform;

pub struct Entity {
    mesh: Mesh,
    transform: Transform,
}


pub trait Object {
    fn update(&mut self, delta_time: f64);
    fn mesh(&self) -> &Mesh;
    fn transform(&self) -> &Transform;
}