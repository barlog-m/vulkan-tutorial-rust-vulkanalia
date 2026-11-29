use glam::Vec2;
use glam::camera::rh::proj::vulkan::perspective;
use glam::camera::rh::view::look_at_mat4;
use glam::f32::{Mat4, Vec3};
use vulkanalia::prelude::v1_0::*;

use crate::consts::FRAMES_IN_FLIGHT;
use crate::memory_guard::MappedMemory;
use crate::rndr::Rndr;
use crate::transform::Transform;
use crate::vk_models::CameraUbo;
use crate::vk_utils::vk_create_buffer;

pub const MAIN_CAMERA: &str = "MainCamera";

pub struct Camera {
    pub field_of_view: f32,
    pub aspect_ratio: f32,

    pub near_plane: f32,
    pub far_plane: f32,

    pub view_matrix: Mat4,
    pub proj_matrix: Mat4,

    pub target: Vec3,
    pub up: Vec3,

    transform: Transform,

    view_matrix_dirty: bool,
    proj_matrix_dirty: bool,

    uniform_buffers: [vk::Buffer; FRAMES_IN_FLIGHT],
    uniform_buffer_alloc: [vulkanalia_vma::Allocation; FRAMES_IN_FLIGHT],

    pub descriptor_sets: [vk::DescriptorSet; FRAMES_IN_FLIGHT],
}

impl Camera {
    pub fn new(
        device: &Device,
        allocator: &vulkanalia_vma::Allocator,
        descriptor_pool: &vk::DescriptorPool,
        descriptor_set_layout: &vk::DescriptorSetLayout,
        transform: Transform,
    ) -> Self {
        let pairs: [(vk::Buffer, vulkanalia_vma::Allocation); FRAMES_IN_FLIGHT] = std::array::from_fn(|_| {
            let buffer_size = size_of::<CameraUbo>() as vk::DeviceSize;
            vk_create_buffer(
                allocator,
                buffer_size,
                vk::BufferUsageFlags::UNIFORM_BUFFER,
                vulkanalia_vma::MemoryUsage::Auto,
                vulkanalia_vma::AllocationCreateFlags::HOST_ACCESS_SEQUENTIAL_WRITE
                    | vulkanalia_vma::AllocationCreateFlags::MAPPED,
            )
        });

        let uniform_buffers: [vk::Buffer; FRAMES_IN_FLIGHT] = std::array::from_fn(|i| pairs[i].0);
        let uniform_buffer_alloc: [vulkanalia_vma::Allocation; FRAMES_IN_FLIGHT] =
            std::array::from_fn(|i| pairs[i].1);

        let descriptor_sets =
            Camera::vk_create_descriptor_sets(device, descriptor_pool, descriptor_set_layout, &uniform_buffers);

        Self {
            field_of_view: 45.0,
            aspect_ratio: 16.0 / 9.0,
            near_plane: 0.1,
            far_plane: 100.0,
            view_matrix: Mat4::IDENTITY,
            proj_matrix: Mat4::IDENTITY,
            target: Vec3::ZERO,
            up: Vec3::Z,
            transform,
            view_matrix_dirty: true,
            proj_matrix_dirty: true,
            uniform_buffers,
            uniform_buffer_alloc,
            descriptor_sets,
        }
    }

    pub fn set_field_of_view(&mut self, fov: f32) {
        self.field_of_view = fov;
        self.proj_matrix_dirty = true;
    }

    pub fn set_aspect_ratio(&mut self, ratio: f32) {
        self.aspect_ratio = ratio;
        self.proj_matrix_dirty = true;
    }

    pub fn set_clip_planes(&mut self, near_plane: f32, far_plane: f32) {
        self.near_plane = near_plane;
        self.far_plane = far_plane;
        self.proj_matrix_dirty = true;
    }

    pub fn set_target(&mut self, new_target: Vec3) {
        self.target = new_target;
        self.view_matrix_dirty = true;
    }

    pub fn set_up(&mut self, new_up: Vec3) {
        self.up = new_up;
        self.view_matrix_dirty = true;
    }

    pub fn look_at(&mut self, target_position: Vec3, up_vector: Vec3) {
        self.target = target_position;
        self.up = up_vector;
        self.view_matrix_dirty = true;
    }

    pub fn initialize(&mut self) {
        self.update_view_matrix();
        self.update_proj_matrix();
    }

    pub fn get_view_matrix(&mut self) -> &Mat4 {
        if self.view_matrix_dirty {
            self.update_view_matrix();
        }
        &self.view_matrix
    }

    pub fn get_proj_matrix(&mut self) -> &Mat4 {
        if self.proj_matrix_dirty {
            self.update_proj_matrix();
        }
        &self.proj_matrix
    }

    pub fn get_position(transform: &Transform) -> Vec3 {
        transform.position
    }

    pub fn force_view_matrix_update(&mut self) {
        self.view_matrix_dirty = true;
    }

    fn update_view_matrix(&mut self) {
        self.view_matrix = look_at_mat4(self.transform.position, self.target, self.up);

        self.view_matrix_dirty = false;
    }

    fn update_proj_matrix(&mut self) {
        self.proj_matrix = perspective(
            self.field_of_view.to_radians(),
            self.aspect_ratio,
            self.near_plane,
            self.far_plane,
        );
        self.proj_matrix_dirty = false;
    }

    pub fn vk_create_descriptor_sets(
        device: &Device,
        descriptor_pool: &vk::DescriptorPool,
        descriptor_set_layout: &vk::DescriptorSetLayout,
        uniform_buffers: &[vk::Buffer; FRAMES_IN_FLIGHT],
    ) -> [vk::DescriptorSet; FRAMES_IN_FLIGHT] {
        let layouts = [*descriptor_set_layout; FRAMES_IN_FLIGHT];

        let alloc_info = vk::DescriptorSetAllocateInfo::builder()
            .descriptor_pool(*descriptor_pool)
            .set_layouts(&layouts);

        let descriptor_sets =
            unsafe { device.allocate_descriptor_sets(&alloc_info) }.expect("Failed to allocate descriptor sets");

        let descriptor_sets: [vk::DescriptorSet; FRAMES_IN_FLIGHT] = descriptor_sets
            .try_into()
            .expect("Vulkan returned an unexpected number of descriptor sets");

        for (i, &set) in descriptor_sets.iter().enumerate() {
            let buffer_info = [vk::DescriptorBufferInfo::builder()
                .buffer(uniform_buffers[i])
                .offset(0)
                .range(size_of::<CameraUbo>() as vk::DeviceSize)];

            let descriptor_writes = [vk::WriteDescriptorSet::builder()
                .dst_set(set)
                .dst_binding(0)
                .dst_array_element(0)
                .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER)
                .buffer_info(&buffer_info)];

            unsafe { device.update_descriptor_sets(&descriptor_writes, &[] as &[vk::CopyDescriptorSet]) };
        }

        descriptor_sets
    }

    pub fn update_uniform_buffer(
        &mut self,
        allocator: &vulkanalia_vma::Allocator,
        frame_index: usize,
        render_extent: &vk::Extent2D,
    ) {
        let ubo = CameraUbo {
            view: *self.get_view_matrix(),
            proj: *self.get_proj_matrix(),
            render_extent: Vec2::new(render_extent.width as f32, render_extent.height as f32),
        };

        let mut mapped = MappedMemory::new(allocator, self.uniform_buffer_alloc[frame_index]);
        mapped.write(std::slice::from_ref(&ubo));
    }

    pub fn destroy(
        &mut self,
        device: &Device,
        allocator: &vulkanalia_vma::Allocator,
        descriptor_pool: &vk::DescriptorPool,
    ) {
        unsafe {
            device
                .free_descriptor_sets(*descriptor_pool, &self.descriptor_sets)
                .expect("Failed to free descriptor sets");

            for i in 0..FRAMES_IN_FLIGHT {
                allocator.destroy_buffer(self.uniform_buffers[i], self.uniform_buffer_alloc[i]);
            }
        }
    }

    pub fn update(&mut self, rndr: &Rndr) {
        let aspect_ratio =
            rndr.swapchain_surface_extent.width as f32 / rndr.swapchain_surface_extent.height.max(1) as f32;
        self.set_aspect_ratio(aspect_ratio);

        self.update_uniform_buffer(&rndr.allocator, rndr.frame_index, &rndr.swapchain_surface_extent);
    }
}
