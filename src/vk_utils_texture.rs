use std::path::Path;

use vulkanalia::{vk, Device};
use vulkanalia::vk::{DeviceV1_0, DeviceV1_4, HasBuilder};

pub fn vk_create_sampler(
    device: &Device,
    max_sampler_anisotrophy: f32,
) -> vk::Sampler {
    let sampler_info = vk::SamplerCreateInfo::builder()
        .mag_filter(vk::Filter::LINEAR)
        .min_filter(vk::Filter::LINEAR)
        .address_mode_u(vk::SamplerAddressMode::REPEAT)
        .address_mode_v(vk::SamplerAddressMode::REPEAT)
        .address_mode_w(vk::SamplerAddressMode::REPEAT)
        .anisotropy_enable(true)
        .max_anisotropy(max_sampler_anisotrophy)
        .border_color(vk::BorderColor::INT_OPAQUE_BLACK)
        .unnormalized_coordinates(false)
        .compare_enable(false)
        .compare_op(vk::CompareOp::ALWAYS)
        .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
        .mip_lod_bias(0.0)
        .min_lod(0.0)
        .max_lod(f32::MAX);

    unsafe { device.create_sampler(&sampler_info, None) }.expect("Failed to create sampler")
}

pub fn vk_load_texture(
    file_path: &Path,
    device: &Device,
    allocator: &vulkanalia_vma::Allocator,
) -> (vk::Image, vulkanalia_vma::Allocation, vk::ImageView) {
    let file_bytes = std::fs::read(file_path)
        .unwrap_or_else(|e| panic!("Failed to read texture file '{}': {e}", file_path.display()));

    let reader = ktx2::Reader::new(file_bytes)
        .unwrap_or_else(|e| panic!("Failed to parse KTX2 texture '{}': {e}", file_path.display()));
    let header = reader.header();

    assert!(
        header.supercompression_scheme.is_none(),
        "Supercompressed (e.g. BasisLZ) KTX2 textures are not supported: '{}'",
        file_path.display()
    );

    let tex_format = vk::Format::from_raw(header.format.expect("KTX2 texture has no VkFormat").value() as i32);
    let tex_width = header.pixel_width;
    let tex_height = header.pixel_height;
    let mip_levels = header.level_count.max(1);

    let (texture_image, texture_image_alloc) = crate::vk_utils::vk_create_image(
        allocator,
        tex_width,
        tex_height,
        tex_format,
        vk::ImageTiling::OPTIMAL,
        vk::ImageUsageFlags::HOST_TRANSFER | vk::ImageUsageFlags::SAMPLED,
        vk::SampleCountFlags::_1,
        mip_levels,
    );

    let transition = vk::HostImageLayoutTransitionInfo::builder()
        .image(texture_image)
        .old_layout(vk::ImageLayout::UNDEFINED)
        .new_layout(vk::ImageLayout::GENERAL)
        .subresource_range(
            vk::ImageSubresourceRange::builder()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .base_mip_level(0)
                .level_count(mip_levels)
                .base_array_layer(0)
                .layer_count(1),
        );

    unsafe { device.transition_image_layout(&[transition]) }
        .expect("Failed to transition texture image layout");

    let regions: Vec<vk::MemoryToImageCopy> = reader
        .levels()
        .enumerate()
        .map(|(level, level_data)| {
            let level = level as u32;
            vk::MemoryToImageCopy::builder()
                .host_pointer(&level_data.data[0])
                .memory_row_length(0)
                .memory_image_height(0)
                .image_subresource(
                    vk::ImageSubresourceLayers::builder()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .mip_level(level)
                        .base_array_layer(0)
                        .layer_count(1),
                )
                .image_offset(vk::Offset3D { x: 0, y: 0, z: 0 })
                .image_extent(vk::Extent3D {
                    width: (tex_width >> level).max(1),
                    height: (tex_height >> level).max(1),
                    depth: 1,
                })
                .build()
        })
        .collect();

    let copy_info = vk::CopyMemoryToImageInfo::builder()
        .dst_image(texture_image)
        .dst_image_layout(vk::ImageLayout::GENERAL)
        .regions(&regions);

    unsafe { device.copy_memory_to_image(&copy_info) }.expect("Failed to copy texture data to image");

    let image_view = crate::vk_utils::vk_create_image_view(
        device,
        &texture_image,
        &tex_format,
        vk::ImageAspectFlags::COLOR,
        mip_levels,
    );

    (texture_image, texture_image_alloc, image_view)
}
