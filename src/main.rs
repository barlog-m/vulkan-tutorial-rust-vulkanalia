mod assert;
mod asset_locator;
mod camera;
mod consts;
mod app;
mod logger;
mod memory_guard;
mod mesh;
mod rndr;
mod transform;
mod vertex;
mod vk_debug;
mod vk_init_core;
mod vk_init_rndr;
mod vk_models;
mod vk_utils;
mod vk_utils_texture;
mod window;
mod world;
mod scheduler;
mod utils;
mod logic;

use crate::app::App;
use crate::logger::logger_init;

fn main() {
    logger_init();

    let mut app = App::new();

    app.run();
}
