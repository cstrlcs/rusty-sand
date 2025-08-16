mod colors;
mod game;
mod grid;
mod particle;
mod renderer;

use crate::game::Game;
use crate::grid::Grid;
use crate::renderer::Renderer;

use winit::event::Event;
use winit::event_loop::EventLoop;

const WIDTH: usize = 320;
const HEIGHT: usize = 180;
const SCALE: usize = 3;

fn main() {
    let event_loop: EventLoop<()> = EventLoop::new();

    let mut renderer = Renderer::new(WIDTH, HEIGHT, SCALE, &event_loop);
    let mut grid = Grid::new(WIDTH, HEIGHT);
    let _game = Game::new();

    event_loop.run(move |event, _, control_flow| {
        if let Event::RedrawRequested(_) = event {
            grid.update();
            renderer.draw(&grid.particles);
        }

        if renderer.update_input(&event) {
            renderer.update_window(control_flow);

            if let Some(mouse) = renderer.get_mouse_position() {
                if renderer.get_mouse_held(0) {
                    grid.set_circle(mouse, 4, 0.1, particle::ParticleType::Sand);
                }
            }
        }

        renderer.request_redraw();
    })
}
