use crate::particle::{Particle, ParticleType};
use rand::random;

pub struct Grid {
    pub particles: Vec<Option<Particle>>,
    row_count: usize,
    width: usize,
    height: usize,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        let particles = vec![None; width * height];
        let row_count = particles.len() / width;

        Self {
            particles,
            row_count,
            width,
            height,
        }
    }

    pub fn get_index(&self, coords: (usize, usize)) -> usize {
        let (x, y) = coords;
        y * self.width + x
    }

    pub fn set_index(&mut self, index: usize, particle: Particle) {
        self.particles[index] = Some(particle);
    }

    pub fn set_particle(&mut self, coords: (usize, usize), particle: Particle) {
        let (x, y) = coords;

        if !(0..self.width).contains(&x) || !(0..self.height).contains(&y) {
            return;
        }

        let index = self.get_index(coords);
        self.set_index(index, particle)
    }

    pub fn set_circle(
        &mut self,
        coords: (usize, usize),
        radius: isize,
        spawn_probability: f64,
        particle_type: ParticleType,
    ) {
        let radius_squared = radius.pow(2);
        let (x, y) = coords;

        for delta_y in -radius..=radius {
            for delta_x in -radius..=radius {
                if delta_x.pow(2) + delta_y.pow(2) <= radius_squared {
                    if random::<f64>() < spawn_probability {
                        let x = x as isize + delta_x;
                        let y = y as isize + delta_y;

                        let coords: (usize, usize) = (x as usize, y as usize);

                        if x >= 0 && y >= 0 {
                            self.set_particle(coords, Particle::new(particle_type));
                        }
                    }
                }
            }
        }
    }

    pub fn is_within_bounds(&self, index: usize) -> bool {
        (0..self.particles.len() - 1).contains(&index)
    }

    pub fn is_empty(&self, index: usize) -> bool {
        if !self.is_within_bounds(index) {
            return true;
        }

        self.particles[index].is_none()
    }

    pub fn swap_indexes(&mut self, a: usize, b: usize) {
        if !self.is_within_bounds(b) {
            return;
        }

        self.particles.swap(a, b);
    }

    pub fn move_pixel(&mut self, index: usize) -> usize {
        let pixel_below = index + self.width;
        let pixel_below_left = pixel_below - 1;
        let pixel_below_right = pixel_below + 1;
        let column = index % self.width;

        if self.is_empty(pixel_below) {
            self.swap_indexes(index, pixel_below);
            return pixel_below;
        }

        if self.is_empty(pixel_below_left) && pixel_below_left % self.width < column {
            self.swap_indexes(index, pixel_below_left);
            return pixel_below_left;
        }

        if self.is_empty(pixel_below_right) && pixel_below_right % self.width > column {
            self.swap_indexes(index, pixel_below_right);
            return pixel_below_right;
        }

        index
    }

    pub fn update(&mut self) {
        for row in (0..self.row_count - 1).rev() {
            let row_offset = row * self.width;
            let ltr = random::<bool>();

            for column in 0..self.width {
                let column_offset = if ltr { column } else { self.width - column - 1 };
                let index = row_offset + column_offset;

                if self.is_empty(index) {
                    continue;
                }

                self.move_pixel(index);
            }
        }
    }
}
