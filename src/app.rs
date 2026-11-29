use sdl3_sys::events::{SDL_EVENT_KEY_DOWN, SDL_EVENT_QUIT, SDL_EVENT_WINDOW_RESIZED, SDL_Event, SDL_PollEvent};
use sdl3_sys::init::SDL_Quit;
use sdl3_sys::keycode::SDLK_ESCAPE;
use sdl3_sys::timer::SDL_GetTicksNS;

use crate::asset_locator::AssetLocator;
use crate::rndr::Rndr;
use crate::scheduler::Scheduler;
use crate::window::Window;
use crate::world::World;

pub struct App {
    asset_locator: AssetLocator,
    window: Window,
    rndr: Rndr,
    scheduler: Scheduler,
    world: World,
    is_running: bool,
}

impl App {
    pub fn new() -> Self {
        let asset_locator = AssetLocator::new();

        let window = Window::new();

        let scheduler = Scheduler::new();

        let rndr = Rndr::new(&window, scheduler.num_threads());

        let mut world = World::new(&rndr);
        world.populate(&asset_locator, &rndr);

        Self {
            asset_locator,
            window,
            rndr,
            scheduler,
            world,
            is_running: true,
        }
    }

    pub fn run(&mut self) {
        let mut now = unsafe { SDL_GetTicksNS() as u64 };
        let mut last: u64;
        let mut delta_time: f64;

        let mut ev = SDL_Event::default();

        while self.is_running {
            last = now;
            now = unsafe { SDL_GetTicksNS() as u64 };
            delta_time = (now - last) as f64 / 1e9;
            delta_time = delta_time.min(0.1);

            while unsafe { SDL_PollEvent(&mut ev) } {
                match ev.event_type() {
                    SDL_EVENT_QUIT => self.is_running = false,
                    SDL_EVENT_KEY_DOWN => {
                        if unsafe { ev.key.key } == SDLK_ESCAPE {
                            self.is_running = false;
                        }
                    }
                    SDL_EVENT_WINDOW_RESIZED => self.window.update_size(),
                    _ => {}
                }
            }

            if self.window.is_zero_size() {
                std::thread::sleep(std::time::Duration::from_millis(16));
                continue;
            }
            
            self.rndr.wait_for_frame();

            self.world.update(&self.scheduler, &self.rndr, delta_time);
            self.world.draw_frame(&self.scheduler, &mut self.rndr, &self.window);
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.world.destroy(&self.rndr);
        self.rndr.destroy();
        self.window.destroy();
        unsafe {
            SDL_Quit();
        }
    }
}
