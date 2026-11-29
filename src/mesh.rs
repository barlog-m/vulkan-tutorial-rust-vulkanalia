use glam::f32::{Vec2, Vec3};
use std::fs;
use vulkanalia::prelude::v1_3::*;

use crate::asset_locator::AssetLocator;
use crate::camera::Camera;
use crate::consts::FRAMES_IN_FLIGHT;
use crate::memory_guard::MappedMemory;
use crate::rndr::Rndr;
use crate::transform::Transform;
use crate::vertex::Vertex;
use crate::vk_models::MeshUbo;
use crate::vk_utils::{vk_create_buffer, vk_create_index_buffer, vk_create_vertex_buffer};
use crate::vk_utils_texture::{vk_create_sampler, vk_load_texture};

pub struct Mesh {
    vertex_buffer: vk::Buffer,
    vertex_buffer_alloc: vulkanalia_vma::Allocation,
    index_buffer: vk::Buffer,
    index_buffer_alloc: vulkanalia_vma::Allocation,
    indices_count: u32,

    uniform_buffers: [vk::Buffer; FRAMES_IN_FLIGHT],
    uniform_buffer_alloc: [vulkanalia_vma::Allocation; FRAMES_IN_FLIGHT],

    descriptor_sets: [vk::DescriptorSet; FRAMES_IN_FLIGHT],

    image: vk::Image,
    image_alloc: vulkanalia_vma::Allocation,
    image_view: vk::ImageView,
    sampler: vk::Sampler,
}

impl Mesh {
    pub fn new(
        asset_locator: &AssetLocator,
        device: &Device,
        allocator: &vulkanalia_vma::Allocator,
        graphics_queue: &vk::Queue,
        command_pool: &vk::CommandPool,
        descriptor_pool: &vk::DescriptorPool,
        descriptor_set_layout: &vk::DescriptorSetLayout,
        max_sampler_anisotropy: f32,
    ) -> Self {
        let (indices, vertices) = Mesh::load_mesh(asset_locator);

        let (index_buffer, index_buffer_alloc, indices_count) =
            vk_create_index_buffer(device, allocator, graphics_queue, command_pool, &indices);

        let (vertex_buffer, vertex_buffer_alloc, _vertices_count) =
            vk_create_vertex_buffer(device, allocator, graphics_queue, command_pool, &vertices);

        let pairs: [(vk::Buffer, vulkanalia_vma::Allocation); FRAMES_IN_FLIGHT] = std::array::from_fn(|_| {
            let buffer_size = size_of::<MeshUbo>() as vk::DeviceSize;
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

        let (image, image_alloc, image_view, sampler) =
            Mesh::load_texture(asset_locator, device, allocator, max_sampler_anisotropy);

        let descriptor_sets = Mesh::vk_create_descriptor_sets(
            device,
            descriptor_pool,
            descriptor_set_layout,
            &uniform_buffers,
            &image_view,
            &sampler,
        );

        Self {
            vertex_buffer,
            vertex_buffer_alloc,
            index_buffer,
            index_buffer_alloc,
            indices_count,
            uniform_buffers,
            uniform_buffer_alloc,
            descriptor_sets,
            image,
            image_alloc,
            image_view,
            sampler,
        }
    }

    pub fn destroy(
        &mut self,
        device: &Device,
        allocator: &vulkanalia_vma::Allocator,
        descriptor_pool: &vk::DescriptorPool,
    ) {
        unsafe {
            device.destroy_sampler(self.sampler, None);
            device.destroy_image_view(self.image_view, None);
            allocator.destroy_image(self.image, self.image_alloc);

            device
                .free_descriptor_sets(*descriptor_pool, &self.descriptor_sets)
                .expect("Failed to free descriptor sets");

            for i in 0..FRAMES_IN_FLIGHT {
                allocator.destroy_buffer(self.uniform_buffers[i], self.uniform_buffer_alloc[i]);
            }
            allocator.destroy_buffer(self.index_buffer, self.index_buffer_alloc);
            allocator.destroy_buffer(self.vertex_buffer, self.vertex_buffer_alloc);
        }
    }

    fn vk_create_descriptor_sets(
        device: &Device,
        descriptor_pool: &vk::DescriptorPool,
        descriptor_set_layout: &vk::DescriptorSetLayout,
        uniform_buffers: &[vk::Buffer; FRAMES_IN_FLIGHT],
        image_view: &vk::ImageView,
        sampler: &vk::Sampler,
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
                .range(size_of::<MeshUbo>() as vk::DeviceSize)];

            let image_info = [vk::DescriptorImageInfo::builder()
                .image_layout(vk::ImageLayout::GENERAL)
                .image_view(*image_view)
                .sampler(*sampler)];

            let descriptor_writes = [
                vk::WriteDescriptorSet::builder()
                    .dst_set(set)
                    .dst_binding(0)
                    .dst_array_element(0)
                    .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER)
                    .buffer_info(&buffer_info),
                vk::WriteDescriptorSet::builder()
                    .dst_set(set)
                    .dst_binding(1)
                    .dst_array_element(0)
                    .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                    .image_info(&image_info),
            ];

            unsafe { device.update_descriptor_sets(&descriptor_writes, &[] as &[vk::CopyDescriptorSet]) };
        }

        descriptor_sets
    }

    pub fn update_uniform_buffer(
        &mut self,
        allocator: &vulkanalia_vma::Allocator,
        frame_index: usize,
        transform: &mut Transform,
    ) {
        let ubo = MeshUbo {
            model: *transform.get_model_matrix(),
        };

        let mut mapped = MappedMemory::new(allocator, self.uniform_buffer_alloc[frame_index]);
        mapped.write(std::slice::from_ref(&ubo));
    }

    fn load_texture(
        asset_locator: &AssetLocator,
        device: &Device,
        allocator: &vulkanalia_vma::Allocator,
        max_sampler_anisotropy: f32,
    ) -> (vk::Image, vulkanalia_vma::Allocation, vk::ImageView, vk::Sampler) {
        let texture_path = asset_locator.get_model_texture_albedo_path("box");
        let (image, image_alloc, image_view) = vk_load_texture(&texture_path, device, allocator);
        let sampler = vk_create_sampler(device, max_sampler_anisotropy);
        (image, image_alloc, image_view, sampler)
    }

    fn load_mesh(asset_locator: &AssetLocator) -> (Vec<u32>, Vec<Vertex>) {
        use gltf::mesh::util::ReadIndices;

        let id = "box";
        let path = asset_locator.get_model_path(id);

        let bytes = fs::read(&path).unwrap_or_else(|e| panic!("error read gltf '{}': {:?}", path.display(), e));

        let gltf =
            gltf::Gltf::from_slice(&bytes).unwrap_or_else(|e| panic!("error parse gltf '{}': {:?}", path.display(), e));

        let buffers = gltf::import_buffers(&gltf.document, path.parent(), gltf.blob)
            .unwrap_or_else(|e| panic!("error load gltf buffers '{}': {:?}", path.display(), e));

        let doc = gltf.document;

        let mut vertices: Vec<Vertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();

        for mesh in doc.meshes() {
            for primitive in mesh.primitives() {
                if primitive.mode() != gltf::mesh::Mode::Triangles {
                    continue;
                }
                let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));

                let Some(positions) = reader.read_positions() else {
                    continue;
                };
                let mut tex_coords = reader.read_tex_coords(0).map(|t| t.into_f32());

                let base = vertices.len() as u32;
                for pos in positions {
                    vertices.push(Vertex {
                        position: Vec3::new(pos[0], pos[1], pos[2]),
                        color: Vec3::ONE,
                        tex_coord: tex_coords
                            .as_mut()
                            .and_then(|t| t.next())
                            .map(|uv| Vec2::new(uv[0], uv[1]))
                            .unwrap_or(Vec2::ZERO),
                    });
                }

                match reader.read_indices() {
                    Some(ReadIndices::U8(it)) => indices.extend(it.map(|i| base + i as u32)),
                    Some(ReadIndices::U16(it)) => indices.extend(it.map(|i| base + i as u32)),
                    Some(ReadIndices::U32(it)) => indices.extend(it.map(|i| base + i)),
                    None => indices
                        .extend(base..base + primitive.attributes().next().map(|(_, a)| a.count()).unwrap_or(0) as u32),
                }
            }
        }

        (indices, vertices)
    }
}

pub fn meshes_draw_prepare(rndr: &Rndr, command_buffer: &vk::CommandBuffer, camera: &Camera) {
    let device = &rndr.device;

    let color_attachment_formats = [rndr.color_format];
    let mut rendering_info = vk::CommandBufferInheritanceRenderingInfo::builder()
        .color_attachment_formats(&color_attachment_formats)
        .depth_attachment_format(rndr.depth_format)
        .rasterization_samples(rndr.msaa_samples);

    let inheritance_info = vk::CommandBufferInheritanceInfo::builder()
        .push_next(&mut rendering_info)
        .pipeline_statistics(vk::QueryPipelineStatisticFlags::INPUT_ASSEMBLY_PRIMITIVES);

    let begin_info = vk::CommandBufferBeginInfo::builder()
        .flags(vk::CommandBufferUsageFlags::RENDER_PASS_CONTINUE)
        .inheritance_info(&inheritance_info);

    let viewport = vk::Viewport {
        x: 0.0,
        y: 0.0,
        width: rndr.swapchain_surface_extent.width as f32,
        height: rndr.swapchain_surface_extent.height as f32,
        min_depth: 0.0,
        max_depth: 1.0,
    };
    let scissor = vk::Rect2D {
        offset: vk::Offset2D { x: 0, y: 0 },
        extent: rndr.swapchain_surface_extent,
    };

    unsafe {
        device
            .reset_command_buffer(*command_buffer, vk::CommandBufferResetFlags::empty())
            .expect("reset_command_buffer in meshes_draw_prepare");

        device
            .begin_command_buffer(*command_buffer, &begin_info)
            .expect("begin_command_buffer in meshes_draw_prepare");

        device.cmd_bind_pipeline(*command_buffer, vk::PipelineBindPoint::GRAPHICS, rndr.graphic_pipeline);

        // Secondary command buffers do not inherit descriptor set state from the
        // primary, so bind the camera (set 0) here; set 1 is bound per mesh.
        device.cmd_bind_descriptor_sets(
            *command_buffer,
            vk::PipelineBindPoint::GRAPHICS,
            rndr.pipeline_layout,
            0,
            &[camera.descriptor_sets[rndr.frame_index]],
            &[],
        );

        device.cmd_set_viewport(*command_buffer, 0, std::slice::from_ref(&viewport));
        device.cmd_set_scissor(*command_buffer, 0, std::slice::from_ref(&scissor));
    };
}

pub fn mesh_draw(mesh: &Mesh, rndr: &Rndr, command_buffer: &vk::CommandBuffer) {
    let device = &rndr.device;
    let frame = rndr.frame_index;

    unsafe {
        device.cmd_bind_vertex_buffers(*command_buffer, 0, &[mesh.vertex_buffer], &[0]);
        device.cmd_bind_index_buffer(*command_buffer, mesh.index_buffer, 0, vk::IndexType::UINT32);
        device.cmd_bind_descriptor_sets(
            *command_buffer,
            vk::PipelineBindPoint::GRAPHICS,
            rndr.pipeline_layout,
            1,
            &[mesh.descriptor_sets[frame]],
            &[],
        );
        device.cmd_draw_indexed(*command_buffer, mesh.indices_count, 1, 0, 0, 0);
    }
}

pub fn meshes_draw_finish(rndr: &Rndr, command_buffer: &vk::CommandBuffer) {
    let device = &rndr.device;

    unsafe { device.end_command_buffer(*command_buffer) }.expect("end_command_buffer in meshes_draw_prepare");
}
