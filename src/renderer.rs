use pixels::{Pixels, SurfaceTexture};
use winit::{
    dpi::LogicalSize,
    event::{Event, VirtualKeyCode},
    event_loop::{ControlFlow, EventLoop},
    window::{Window, WindowBuilder},
};
use winit_input_helper::WinitInputHelper;

use crate::particle::Particle;

pub struct Renderer {
    input: WinitInputHelper,
    window: Window,
    pixels: Pixels,
    width: usize,
    height: usize,
    scale: usize,
}

impl Renderer {
    pub fn new(width: usize, height: usize, scale: usize, event_loop: &EventLoop<()>) -> Self {
        let input = WinitInputHelper::new();

        let window = {
            let size = LogicalSize::new(width as f64, height as f64);
            let scaled_size = LogicalSize::new((width * scale) as f64, (height * scale) as f64);

            WindowBuilder::new()
                .with_title("Emulator")
                .with_inner_size(scaled_size)
                .with_min_inner_size(size)
                .build(&event_loop)
                .unwrap()
        };

        let pixels = {
            let window_size = window.inner_size();
            let surface_texture =
                SurfaceTexture::new(window_size.width, window_size.height, &window);

            Pixels::new(width as u32, height as u32, surface_texture).unwrap()
        };

        Self {
            input,
            window,
            pixels,
            width,
            height,
            scale,
        }
    }

    pub fn draw(&mut self, cells: &Vec<Option<Particle>>) -> () {
        let frame = self.pixels.frame_mut();

        for (particle, pixel) in cells.iter().zip(frame.chunks_exact_mut(4)) {
            let color = match particle {
                Some(particle) => particle.get_color(),
                None => [0x10, 0x10, 0x10, 0xff],
            };

            pixel.copy_from_slice(&color);
        }

        self.pixels.render().unwrap();
    }

    pub fn update_input(&mut self, event: &Event<'_, ()>) -> bool {
        self.input.update(&event)
    }

    pub fn update_window(&mut self, control_flow: &mut ControlFlow) -> () {
        if self.input.key_pressed(VirtualKeyCode::Escape) || self.input.close_requested() {
            *control_flow = ControlFlow::Exit;
        }

        if let Some(size) = self.input.window_resized() {
            self.pixels.resize_surface(size.width, size.height).unwrap();
        }
    }

    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }

    pub fn get_mouse_position(&self) -> Option<(usize, usize)> {
        self.input.mouse().map(|mouse| {
            self.pixels
                .window_pos_to_pixel(mouse)
                .unwrap_or_else(|pos: (isize, isize)| self.pixels.clamp_pixel_pos(pos))
        })
    }

    pub fn get_mouse_held(&self, value: usize) -> bool {
        self.input.mouse_held(value)
    }

    pub fn get_mouse_pressed(&self, value: usize) -> bool {
        self.input.mouse_pressed(value)
    }

    pub fn get_mouse_released(&self, value: usize) -> bool {
        self.input.mouse_released(value)
    }
}
