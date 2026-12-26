use clione_core::Vec2;

use crate::{MaterialId, PixelWorld};

/// The fastest movement of a particle in one step, in pixels.
const MAX_SPEED: f32 = 64.0;
/// How far a blocked particle looks for a free pixel.
const SETTLE_DISTANCE: i32 = 8;

/// A pixel that flies through the world and becomes part of it where it lands.
///
/// Create it with [`PixelWorld::spawn_particle`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    /// The position in pixels.
    pub position: Vec2,
    /// The velocity in pixels per step.
    pub velocity: Vec2,
    /// What it consists of.
    pub material: MaterialId,
}

impl PixelWorld {
    /// Throws a pixel through the air, for example the splash of a liquid.
    ///
    /// It follows a ballistic curve and is placed in front of the first solid, powder,
    /// or liquid it hits. If there is no free pixel nearby, it
    /// moves up to the next one, and is lost if there is none.
    pub fn spawn_particle(&mut self, particle: Particle) {
        self.particles.push(particle);
    }

    /// Returns the particles in flight.
    pub fn particles(&self) -> &[Particle] {
        &self.particles
    }

    pub(crate) fn step_particles(&mut self) {
        let mut index = 0;
        while index < self.particles.len() {
            let mut particle = self.particles[index];
            if self.fly(&mut particle) {
                self.particles[index] = particle;
                index += 1;
            } else {
                self.particles.swap_remove(index);
                self.settle(particle);
            }
        }
    }

    /// Moves a particle, returning whether it is still flying.
    fn fly(&self, particle: &mut Particle) -> bool {
        particle.velocity.y += self.particle_gravity;
        let limit = Vec2::new(MAX_SPEED, MAX_SPEED);
        let velocity = particle.velocity.clamp(-limit, limit);
        if !velocity.is_finite() || !particle.position.is_finite() {
            return false;
        }
        let steps = velocity.x.abs().max(velocity.y.abs()).ceil().max(1.0);
        for _ in 0..steps as i32 {
            let next = particle.position + velocity / steps;
            if !self.is_open(next.x.floor() as i32, next.y.floor() as i32) {
                return false;
            }
            particle.position = next;
        }
        true
    }

    /// Places the matter of a particle at the nearest free pixel.
    fn settle(&mut self, particle: Particle) {
        let x = particle.position.x.floor() as i32;
        let y = particle.position.y.floor() as i32;
        for distance in 0..=SETTLE_DISTANCE {
            for dy in -distance..=distance {
                // Only the border of the square; the inside was checked before.
                let stride = if dy.abs() == distance {
                    1
                } else {
                    (2 * distance).max(1)
                };
                for dx in (-distance..=distance).step_by(stride as usize) {
                    let (x, y) = (x.saturating_add(dx), y.saturating_add(dy));
                    if self.is_open(x, y) {
                        self.put(x, y, particle.material);
                        return;
                    }
                }
            }
        }
        // Deep inside other matter, for example under water: go to its surface.
        if let Some(y) = (0..y.min(self.height)).rev().find(|&y| self.is_open(x, y)) {
            self.put(x, y, particle.material);
        }
    }
}
