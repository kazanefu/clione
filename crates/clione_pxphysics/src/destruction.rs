use clione_core::{Vec2, Vec2i};

use crate::{Material, MaterialId, MaterialKind, Particle, PixelWorld, world::NEIGHBORS};

/// The largest fragment that can fall down, in pixels.
const MAX_FRAGMENT: usize = 512;
/// The probability that a destroyed solid is thrown instead of vanishing.
const DEBRIS_CHANCE: f32 = 0.3;

/// An explosion for [`PixelWorld::explode`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Explosion {
    /// The center in pixels.
    pub center: Vec2i,
    /// The radius in pixels.
    pub radius: u32,
    /// The highest [`hardness`](Material::hardness) destroyed at the center. It falls
    /// to about a quarter at the edge.
    pub power: f32,
    /// The speed of the thrown matter in pixels per step.
    pub throw_speed: f32,
    /// The fire left in the hole, or `None` for a cold explosion.
    ///
    /// A hot explosion also ignites flammable materials.
    pub fire: Option<MaterialId>,
}

impl Explosion {
    /// Creates a cold explosion.
    pub const fn new(center: Vec2i, radius: u32, power: f32) -> Self {
        Self {
            center,
            radius,
            power,
            throw_speed: 1.5,
            fire: None,
        }
    }

    /// Makes the explosion hot.
    pub const fn with_fire(mut self, fire: MaterialId) -> Self {
        self.fire = Some(fire);
        self
    }

    /// Sets the speed of the thrown matter.
    pub const fn with_throw_speed(mut self, speed: f32) -> Self {
        self.throw_speed = speed;
        self
    }
}

impl PixelWorld {
    /// Destroys matter in a circle and throws a part of it away.
    ///
    /// Powders and liquids are thrown completely, and solids partly as their
    /// [`debris`](Material::debris). Afterwards, fragments around the hole that lost
    /// their support fall down, see [`collapse_fragments`](Self::collapse_fragments).
    ///
    /// ```
    /// use clione_core::Vec2i;
    /// use clione_pxphysics::{Explosion, Materials, PixelWorld, standard::*};
    ///
    /// let mut world = PixelWorld::new(64, 64, Materials::standard(), 1);
    /// world.fill_rect(Vec2i::new(0, 30), Vec2i::new(63, 63), STONE);
    /// world.explode(Explosion::new(Vec2i::new(32, 30), 8, 60.0).with_fire(FIRE));
    /// assert_ne!(world.get(Vec2i::new(32, 32)), Some(STONE));
    /// ```
    pub fn explode(&mut self, explosion: Explosion) {
        let Explosion {
            center,
            radius,
            power,
            ..
        } = explosion;
        self.for_each_in_circle(center, radius, |world, x, y, distance_squared| {
            let distance = (distance_squared as f32).sqrt();
            let strength = 0.25 + 0.75 * (1.0 - distance / (radius as f32 + 1.0));
            world.blast_pixel(&explosion, x, y, power * strength);
        });
        self.collapse_fragments(center, radius.saturating_add(2));
    }

    fn blast_pixel(&mut self, explosion: &Explosion, x: i32, y: i32, power: f32) {
        let Some(id) = self.material_at(x, y) else {
            return;
        };
        let Some(material) = self.materials().get(id) else {
            return;
        };
        let (kind, hardness, debris) = (material.kind, material.hardness, material.debris);
        if hardness == Material::INDESTRUCTIBLE || f32::from(hardness) > power {
            return;
        }
        if explosion.fire.is_some() && self.burn(x, y) {
            return;
        }
        let thrown = match kind {
            // Nothing to destroy.
            MaterialKind::Empty => None,
            MaterialKind::Gas | MaterialKind::Fire => return,
            MaterialKind::Powder | MaterialKind::Liquid => Some(debris.unwrap_or(id)),
            MaterialKind::Solid => debris.filter(|_| self.random.chance(DEBRIS_CHANCE)),
        };
        if kind != MaterialKind::Empty {
            self.put(x, y, MaterialId::EMPTY);
        }
        if let Some(material) = thrown {
            let position = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let center = Vec2::from(explosion.center) + Vec2::new(0.5, 0.5);
            let scatter = Vec2::new(self.random.unit() - 0.5, self.random.unit() - 0.5);
            // Matter mostly escapes upwards, because the ground is in the way below.
            let direction = (position - center).normalize_or_zero() + scatter - Vec2::Y * 0.5;
            let speed = explosion.throw_speed * (0.5 + self.random.unit());
            self.spawn_particle(Particle {
                position,
                velocity: direction * speed,
                material,
            });
        } else if let Some(fire) = explosion.fire
            && self.random.chance(0.16)
        {
            self.put(x, y, fire);
        }
    }

    /// Turns small solid fragments that hang in the air into their
    /// [`debris`](Material::debris).
    ///
    /// Only fragments that reach into the given circle are examined. A fragment stays
    /// if it has more than 512 pixels or touches the border of the world or an
    /// [indestructible](Material::INDESTRUCTIBLE) material. Pixels without debris stay
    /// as well.
    ///
    /// Call it after removing terrain with [`set`](Self::set) or the fill methods.
    pub fn collapse_fragments(&mut self, center: Vec2i, radius: u32) {
        // Kept to avoid allocating it again. Zero means that a pixel was not visited.
        let mut visited = std::mem::take(&mut self.visited);
        visited.clear();
        visited.resize(self.width as usize * self.height as usize, 0);
        let mut fragment = Vec::new();
        let mut number = 0;

        self.for_each_in_circle(center, radius, |world, x, y, _| {
            if world.kind_at(x, y) != MaterialKind::Solid || visited[world.index(x, y)] != 0 {
                return;
            }
            number += 1;
            if world.find_loose_fragment(x, y, number, &mut visited, &mut fragment) {
                for &(x, y) in &fragment {
                    let material = world.material_at(x, y);
                    let debris =
                        material.and_then(|id| world.materials().get(id).and_then(|m| m.debris));
                    if let Some(debris) = debris {
                        world.put(x, y, debris);
                    }
                }
            }
        });
        self.visited = visited;
    }

    /// Collects the fragment around a pixel, returning whether nothing holds it.
    fn find_loose_fragment(
        &self,
        x: i32,
        y: i32,
        number: u32,
        visited: &mut [u32],
        fragment: &mut Vec<(i32, i32)>,
    ) -> bool {
        fragment.clear();
        fragment.push((x, y));
        visited[self.index(x, y)] = number;
        let mut next = 0;
        while let Some(&(x, y)) = fragment.get(next) {
            next += 1;
            let hardness = self
                .material_at(x, y)
                .and_then(|id| self.materials().get(id))
                .map_or(0, |material| material.hardness);
            if fragment.len() > MAX_FRAGMENT || hardness == Material::INDESTRUCTIBLE {
                return false;
            }
            for (dx, dy) in NEIGHBORS {
                let (x, y) = (x + dx, y + dy);
                if self.kind_at(x, y) != MaterialKind::Solid {
                    continue;
                }
                if !self.inside(x, y) {
                    return false;
                }
                let mark = &mut visited[self.index(x, y)];
                if *mark == 0 {
                    *mark = number;
                    fragment.push((x, y));
                } else if *mark != number {
                    // An earlier search stopped here because the fragment is held.
                    return false;
                }
            }
        }
        true
    }
}
