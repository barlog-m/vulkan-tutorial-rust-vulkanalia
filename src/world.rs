use glam::Vec3;

use crate::asset_locator::AssetLocator;
use crate::camera::Camera;
use crate::logic::box_update;
use crate::mesh::{Mesh, mesh_draw, meshes_draw_finish, meshes_draw_prepare};
use crate::rndr::Rndr;
use crate::scheduler::Scheduler;
use crate::transform::Transform;
use crate::window::Window;

pub struct World {
    camera: Camera,
    count: usize,
    meshes: Vec<Mesh>,
    transforms: Vec<Transform>,
    updates: Vec<fn(&mut Transform, f64)>,
    deleted: Vec<bool>,
}

impl World {
    pub fn new(rndr: &Rndr) -> Self {
        let mut camera_transform = Transform::new();
        camera_transform.set_position(Vec3::new(2.0, 2.0, 2.0));

        let camera = Camera::new(
            &rndr.device,
            &rndr.allocator,
            &rndr.descriptor_pool,
            &rndr.camera_descriptor_set_layout,
            camera_transform,
        );

        World {
            camera,
            count: 0,
            meshes: Vec::new(),
            transforms: Vec::new(),
            deleted: Vec::new(),
            updates: Vec::new(),
        }
    }

    pub fn populate(&mut self, asset_locator: &AssetLocator, rndr: &Rndr) {
        let _ = self.add_object(asset_locator, rndr);
    }

    fn add_object(&mut self, asset_locator: &AssetLocator, rndr: &Rndr) -> usize {
        let mesh = Mesh::new(
            asset_locator,
            &rndr.device,
            &rndr.allocator,
            &rndr.queue,
            &rndr.primary_command_pool,
            &rndr.descriptor_pool,
            &rndr.mesh_descriptor_set_layout,
            rndr.max_sampler_anisotropy,
        );
        self.meshes.push(mesh);

        let transform = Transform::new();
        self.transforms.push(transform);

        self.deleted.push(false);

        self.updates.push(box_update);

        self.count += 1;

        self.count
    }

    pub fn destroy(&mut self, rndr: &Rndr) {
        rndr.device_wait_idle();

        for i in 0..self.meshes.len() {
            self.meshes[i].destroy(&rndr.device, &rndr.allocator, &rndr.descriptor_pool);
        }

        self.camera
            .destroy(&rndr.device, &rndr.allocator, &rndr.descriptor_pool);
    }

    pub fn update(&mut self, scheduler: &Scheduler, rndr: &Rndr, delta_time: f64) {
        self.camera.update(rndr);

        let chunks_amount = scheduler.num_threads();
        let chunk_size = self.count.div_ceil(chunks_amount).max(1);

        let transforms_chunks_iterator = self.transforms.chunks_mut(chunk_size);
        let updates_chunks_iterator = self.updates.chunks_mut(chunk_size);

        scheduler.scope(|s| {
            for (transform_chunk, updates_chunk) in transforms_chunks_iterator.zip(updates_chunks_iterator) {
                s.spawn(move |_| {
                    for (transform, update) in transform_chunk.iter_mut().zip(updates_chunk.iter_mut()) {
                        update(transform, delta_time);
                    }
                });
            }
        });
    }

    fn draw_meshes(&mut self, scheduler: &Scheduler, rndr: &Rndr) {
        let chunk_size = self.count.div_ceil(scheduler.num_threads()).max(1);

        let allocator = &rndr.allocator;
        let frame = rndr.frame_index;

        let meshes_chunks_iterator = self.meshes.chunks_mut(chunk_size);
        let transforms_chunks_iterator = self.transforms.chunks_mut(chunk_size);

        let camera = &self.camera;

        for command_buffer in &rndr.secondary_command_buffers[frame][..rndr.secondary_command_buffer_count] {
            meshes_draw_prepare(rndr, command_buffer, camera);
        }

        let command_buffers = &rndr.secondary_command_buffers;

        scheduler.scope(|s| {
            for (chunk_id, (mesh_chunk, transform_chunk)) in
                meshes_chunks_iterator.zip(transforms_chunks_iterator).enumerate()
            {
                let command_buffer = &command_buffers[frame][chunk_id];

                s.spawn(move |_| {
                    for (mesh, transform) in mesh_chunk.iter_mut().zip(transform_chunk.iter_mut()) {
                        mesh.update_uniform_buffer(allocator, frame, transform);
                        mesh_draw(mesh, rndr, command_buffer);
                    }
                });
            }
        });

        for command_buffer in &rndr.secondary_command_buffers[frame][..rndr.secondary_command_buffer_count] {
            meshes_draw_finish(rndr, command_buffer);
        }
    }

    pub fn draw_frame(&mut self, scheduler: &Scheduler, rndr: &mut Rndr, window: &Window) {
        self.draw_meshes(scheduler, rndr);
        rndr.draw_frame(window);
    }
}
