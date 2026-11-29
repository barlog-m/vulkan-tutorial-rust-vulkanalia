use glam::f32::{Mat4, Vec2};
use vulkanalia::vk;

#[derive(Debug, Default)]
pub struct VkQueueFamilyIndices {
    pub graphics_family: Option<u32>,
    pub compute_family: Option<u32>,
    pub transfer_family: Option<u32>,
}

#[derive(Debug)]
pub struct VkSwapchainSupportDetails {
    pub surface_formats: Vec<vk::SurfaceFormatKHR>,
    pub surface_capabilities: vk::SurfaceCapabilitiesKHR,
    pub present_modes: Vec<vk::PresentModeKHR>,
    pub present_mode: vk::PresentModeKHR,
}

#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct MeshUbo
{
    pub model: Mat4,
}

#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct CameraUbo {
    pub view: Mat4,
    pub proj: Mat4,
    pub render_extent: Vec2,
}
