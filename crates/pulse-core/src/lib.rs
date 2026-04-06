use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Copy)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

pub struct Simulation {
    pub particles: Vec<Particle>,
    width: f32,
    height: f32,
}

impl Simulation {
    pub fn new(count: usize, width: f32, height: f32) -> Self {
        let mut particles = Vec::with_capacity(count);

        for i in 0..count {
            particles.push(Particle {
                x: (i as f32 % 100.0) * (width / 100.0),
                y: (i as f32 % 100.0) * (width / 100.0),
                vx: 2.0,
                vy: 2.0,
            });
        }

        Self {
            particles,
            width,
            height,
        }
    }

    pub fn update(&mut self) {
        for p in &mut self.particles {
            p.x += p.vx;
            p.y += p.vy;

            if p.x < 0.0 || p.x > self.width {
                p.vx *= -1.0;
            }
            if p.y < 0.0 || p.y > self.height {
                p.vy *= -1.0;
            }
        }
    }
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
