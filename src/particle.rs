use crate::colors::Color;
use rand::random;

static PARTICLE_TYPES: [ParticleType; 1] = [ParticleType::Sand];

static PARTICLE_PROPERTIES: [ParticleProperties; 1] = [ParticleProperties {
    name: "Sand",
    base_color: (40, 0.65, 0.61, 1.0), // hsl(40, 65%, 61%, 1);
    max_speed: 8.0,
    acceleration: 0.4,
}];

#[derive(Clone, Copy)]
pub enum ParticleType {
    Sand,
}

pub struct ParticleProperties {
    name: &'static str,
    base_color: (i32, f32, f32, f32),
    max_speed: f32,
    acceleration: f32,
}

#[derive(Clone)]
pub struct Particle {
    particle_type: ParticleType,
    velocity: f32,
    color: Color,
}

impl Particle {
    pub fn new(particle_type: ParticleType) -> Self {
        let properties = &PARTICLE_PROPERTIES[particle_type as usize];
        let mut color = Color::new(properties.base_color);
        let velocity = 0.0;

        color.modify();

        Self {
            particle_type,
            color,
            velocity,
        }
    }

    pub fn get_color(&self) -> [u8; 4] {
        self.color.get_color()
    }

    pub fn get_particle_properties(&self) -> &ParticleProperties {
        &PARTICLE_PROPERTIES[self.particle_type as usize]
    }

    pub fn reset_velocity(&mut self) -> () {
        self.velocity = 0.0;
    }

    pub fn update_velocity(&mut self) -> () {
        let properties = self.get_particle_properties();
        let mut velocity = self.velocity + properties.acceleration;

        if velocity.abs() > properties.max_speed {
            velocity = properties.max_speed * velocity.signum();
        }

        self.velocity = velocity;
    }

    pub fn get_frame_multiplier(&self) -> f32 {
        let abs_velocity = self.velocity.abs();
        let floored = abs_velocity.floor();
        let mod_remainder = abs_velocity - floored;
        let rand = random::<f32>();

        floored + if rand < mod_remainder { 1.0 } else { 0.0 }
    }

    pub fn update(&mut self) -> () {
        self.update_velocity();
        println!("Velocity: {}", self.velocity);
    }
}
