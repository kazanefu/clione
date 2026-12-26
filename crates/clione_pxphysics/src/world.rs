use clione_core::{Color, Vec2i};
use clione_render::PixelCanvas;

use crate::{MaterialId, MaterialKind, Materials, Particle, random::Random};

/// The width and height of the regions that sleep independently.
const CHUNK: i32 = 32;
/// Flames that live longer than this burn at their fuel. Shorter ones rise.
const RISING_FLAME: u8 = 36;
/// The lifetime of the flames that a long-lived fire sends upwards.
const SMALL_FLAME: u8 = 16;

pub(crate) const NEIGHBORS: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pixel {
    pub(crate) material: MaterialId,
    /// Selects the variation of the color.
    shade: u8,
    /// Remaining steps of materials that decay.
    life: u8,
    /// The step in which the pixel was last changed, to move it only once per step.
    step: u8,
}

/// The properties needed for every simulated pixel, in a compact form.
#[derive(Clone, Copy, Debug, Default)]
struct Traits {
    kind: MaterialKind,
    density: u8,
    flow_distance: u8,
    viscosity: f32,
    reacts: bool,
    ignites: bool,
    decays: bool,
}

/// The pixels of a chunk that have to be simulated, with inclusive bounds.
#[derive(Clone, Copy, Debug)]
struct ActiveArea {
    min_x: i32,
    min_y: i32,
    max_x: i32,
    max_y: i32,
}

impl ActiveArea {
    const EMPTY: Self = Self {
        min_x: i32::MAX,
        min_y: i32::MAX,
        max_x: i32::MIN,
        max_y: i32::MIN,
    };

    const fn is_empty(&self) -> bool {
        self.min_x > self.max_x
    }
}

/// A world made of pixels that move and react.
///
/// Positions are pixels, with `(0, 0)` at the top left. The world is surrounded by
/// indestructible solid matter.
///
/// It can be used as a component with [`PixelPhysicsPlugin`](crate::PixelPhysicsPlugin),
/// as a resource, or on its own by calling [`step`](Self::step).
///
/// The same seed and the same calls always produce the same result.
#[derive(Clone, Debug)]
pub struct PixelWorld {
    pub(crate) width: i32,
    pub(crate) height: i32,
    materials: Materials,
    /// Indexed by [`MaterialId`]. Unknown materials are empty.
    traits: Box<[Traits; 256]>,
    /// The longest flow distance of all liquids, but at least 1.
    reach: i32,
    pixels: Vec<Pixel>,
    chunks_x: i32,
    chunks_y: i32,
    /// The areas simulated in the current step.
    active: Vec<ActiveArea>,
    /// The areas to simulate in the next step.
    next_active: Vec<ActiveArea>,
    step: u8,
    pub(crate) random: Random,
    pub(crate) particles: Vec<Particle>,
    /// The downward acceleration of particles, in pixels per step squared.
    pub particle_gravity: f32,
    /// Whether [`PixelPhysicsPlugin`](crate::PixelPhysicsPlugin) skips this world.
    pub paused: bool,
    pub(crate) visited: Vec<u32>,
}

impl PixelWorld {
    /// Creates an empty world with a size in pixels.
    ///
    /// The seed determines all random behavior.
    ///
    /// # Panics
    ///
    /// Panics if the width or height is zero or larger than 32768.
    pub fn new(width: u32, height: u32, materials: Materials, seed: u64) -> Self {
        const MAX: u32 = 1 << 15;
        assert!(
            (1..=MAX).contains(&width) && (1..=MAX).contains(&height),
            "the width and height of a pixel world must be between 1 and {MAX}"
        );
        let mut traits = Box::new([Traits::default(); 256]);
        for (id, material) in materials.iter() {
            traits[id.index()] = Traits {
                kind: material.kind,
                density: material.density,
                flow_distance: material.flow_distance,
                viscosity: material.viscosity,
                reacts: materials.has_reactions(id),
                ignites: material.ignites || material.kind == MaterialKind::Fire,
                decays: material.decay.is_some(),
            };
        }
        let reach = traits
            .iter()
            .filter(|traits| traits.kind == MaterialKind::Liquid)
            .map(|traits| i32::from(traits.flow_distance))
            .fold(1, i32::max);
        let empty = Pixel {
            material: MaterialId::EMPTY,
            shade: 128,
            life: 0,
            step: 0,
        };
        let (width, height) = (width as i32, height as i32);
        let chunks_x = (width + CHUNK - 1) / CHUNK;
        let chunks_y = (height + CHUNK - 1) / CHUNK;
        let chunks = (chunks_x * chunks_y) as usize;
        Self {
            width,
            height,
            materials,
            traits,
            reach,
            pixels: vec![empty; width as usize * height as usize],
            chunks_x,
            chunks_y,
            active: vec![ActiveArea::EMPTY; chunks],
            next_active: vec![ActiveArea::EMPTY; chunks],
            step: 0,
            random: Random::new(seed),
            particles: Vec::new(),
            particle_gravity: 0.08,
            paused: false,
            visited: Vec::new(),
        }
    }

    /// Returns the width in pixels.
    pub const fn width(&self) -> u32 {
        self.width as u32
    }

    /// Returns the height in pixels.
    pub const fn height(&self) -> u32 {
        self.height as u32
    }

    /// Returns the materials.
    pub const fn materials(&self) -> &Materials {
        &self.materials
    }

    /// Returns whether a position is inside the world.
    pub const fn contains(&self, point: Vec2i) -> bool {
        self.inside(point.x, point.y)
    }

    #[inline]
    pub(crate) const fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }

    #[inline]
    pub(crate) fn index(&self, x: i32, y: i32) -> usize {
        y as usize * self.width as usize + x as usize
    }

    #[inline]
    pub(crate) fn material_at(&self, x: i32, y: i32) -> Option<MaterialId> {
        self.inside(x, y)
            .then(|| self.pixels[self.index(x, y)].material)
    }

    /// Returns the kind of a pixel. Everything outside the world is solid.
    #[inline]
    pub(crate) fn kind_at(&self, x: i32, y: i32) -> MaterialKind {
        self.material_at(x, y)
            .map_or(MaterialKind::Solid, |material| self.kind_of(material))
    }

    #[inline]
    pub(crate) fn kind_of(&self, material: MaterialId) -> MaterialKind {
        self.traits[material.index()].kind
    }

    /// Returns whether matter can move here without displacing anything heavy.
    #[inline]
    pub(crate) fn is_open(&self, x: i32, y: i32) -> bool {
        matches!(
            self.kind_at(x, y),
            MaterialKind::Empty | MaterialKind::Gas | MaterialKind::Fire
        )
    }

    /// Returns the material at a position, or `None` outside the world.
    pub fn get(&self, point: Vec2i) -> Option<MaterialId> {
        self.material_at(point.x, point.y)
    }

    /// Returns whether characters collide with the pixel, which is the case for solids
    /// and powders.
    ///
    /// Everything outside the world is solid.
    pub fn is_solid(&self, point: Vec2i) -> bool {
        self.blocks(point.x, point.y)
    }

    #[inline]
    pub(crate) fn blocks(&self, x: i32, y: i32) -> bool {
        matches!(
            self.kind_at(x, y),
            MaterialKind::Solid | MaterialKind::Powder
        )
    }

    /// Replaces a pixel, returning whether the position is inside the world.
    pub fn set(&mut self, point: Vec2i, material: MaterialId) -> bool {
        self.put(point.x, point.y, material)
    }

    pub(crate) fn put(&mut self, x: i32, y: i32, material: MaterialId) -> bool {
        let decay = self.materials.get(material).and_then(|m| m.decay);
        let life = decay.map_or(0, |decay| {
            self.random.between(decay.min_steps, decay.max_steps).max(1)
        });
        self.put_with_life(x, y, material, life)
    }

    fn put_with_life(&mut self, x: i32, y: i32, material: MaterialId, life: u8) -> bool {
        if !self.inside(x, y) {
            return false;
        }
        let index = self.index(x, y);
        self.pixels[index] = Pixel {
            material,
            shade: self.random.next() as u8,
            life,
            step: self.step,
        };
        self.wake_opened(x, y);
        true
    }

    /// Fills a rectangle from `min` to `max`, both inclusive.
    ///
    /// Parts outside the world are ignored.
    pub fn fill_rect(&mut self, min: Vec2i, max: Vec2i, material: MaterialId) {
        for y in min.y.max(0)..=max.y.min(self.height - 1) {
            for x in min.x.max(0)..=max.x.min(self.width - 1) {
                self.put(x, y, material);
            }
        }
    }

    /// Fills a circle. A radius of zero fills one pixel.
    ///
    /// Parts outside the world are ignored.
    pub fn fill_circle(&mut self, center: Vec2i, radius: u32, material: MaterialId) {
        self.for_each_in_circle(center, radius, |world, x, y, _| {
            world.put(x, y, material);
        });
    }

    /// Calls a function with the position and squared distance of all pixels of a
    /// circle that are inside the world.
    pub(crate) fn for_each_in_circle(
        &mut self,
        center: Vec2i,
        radius: u32,
        mut action: impl FnMut(&mut Self, i32, i32, i64),
    ) {
        let radius = i64::from(radius);
        let range = |center: i32, size: i32| {
            let center = i64::from(center);
            let start = (center - radius).clamp(0, i64::from(size)) as i32;
            let end = (center + radius + 1).clamp(0, i64::from(size)) as i32;
            start..end
        };
        for y in range(center.y, self.height) {
            for x in range(center.x, self.width) {
                let dx = i64::from(x) - i64::from(center.x);
                let dy = i64::from(y) - i64::from(center.y);
                let distance_squared = dx * dx + dy * dy;
                if distance_squared <= radius * radius {
                    action(self, x, y, distance_squared);
                }
            }
        }
    }

    /// Returns the number of pixels of a material.
    ///
    /// This looks at the whole world.
    pub fn count(&self, material: MaterialId) -> usize {
        self.pixels
            .iter()
            .filter(|pixel| pixel.material == material)
            .count()
    }

    /// Returns whether nothing will move or change in the next step.
    pub fn is_at_rest(&self) -> bool {
        self.particles.is_empty() && self.next_active.iter().all(ActiveArea::is_empty)
    }

    /// Returns the color of a pixel. Empty pixels and positions outside the world are
    /// [`Color::Transparent`], unless [`MaterialId::EMPTY`] has a color.
    pub fn color(&self, point: Vec2i) -> Color {
        if !self.contains(point) {
            return Color::Transparent;
        }
        let pixel = self.pixels[self.index(point.x, point.y)];
        self.shaded_color(pixel.material, pixel.shade)
    }

    pub(crate) fn shaded_color(&self, material: MaterialId, shade: u8) -> Color {
        let Some(material) = self.materials.get(material) else {
            return Color::Transparent;
        };
        let Color::Rgb { r, g, b } = material.color else {
            return material.color;
        };
        let offset = (i32::from(shade) - 128) * i32::from(material.color_variation) / 128;
        let shift = |channel: u8| (i32::from(channel) + offset).clamp(0, 255) as u8;
        Color::rgb(shift(r), shift(g), shift(b))
    }

    /// Draws the world and its particles into a canvas.
    ///
    /// `view` is the world position shown at the top left of the canvas. All canvas
    /// pixels are overwritten. Afterwards, draw characters into the same canvas.
    pub fn draw(&self, canvas: &mut PixelCanvas, view: Vec2i) {
        let size = canvas.pixel_size();
        for y in 0..i32::from(size.height) {
            for x in 0..i32::from(size.width) {
                let color = self.color(Vec2i::new(
                    view.x.saturating_add(x),
                    view.y.saturating_add(y),
                ));
                canvas.set(Vec2i::new(x, y), color);
            }
        }
        for particle in &self.particles {
            let position = Vec2i::new(
                (particle.position.x.floor() as i32).saturating_sub(view.x),
                (particle.position.y.floor() as i32).saturating_sub(view.y),
            );
            canvas.set(position, self.shaded_color(particle.material, 128));
        }
    }

    /// Schedules a pixel and its neighbors for the next step.
    #[inline]
    fn wake(&mut self, x: i32, y: i32) {
        self.wake_around(x, y, 1);
    }

    /// Schedules everything that may react to a pixel that possibly became free.
    ///
    /// Liquids flow towards lower places that are not next to them.
    #[inline]
    fn wake_opened(&mut self, x: i32, y: i32) {
        self.wake_around(x, y, self.reach);
    }

    #[inline]
    fn wake_around(&mut self, x: i32, y: i32, distance_x: i32) {
        let min_x = (x - distance_x).max(0);
        let max_x = (x + distance_x).min(self.width - 1);
        let (min_y, max_y) = ((y - 1).max(0), (y + 1).min(self.height - 1));
        for chunk_y in min_y / CHUNK..=max_y / CHUNK {
            for chunk_x in min_x / CHUNK..=max_x / CHUNK {
                let area = &mut self.next_active[(chunk_y * self.chunks_x + chunk_x) as usize];
                let (left, top) = (chunk_x * CHUNK, chunk_y * CHUNK);
                area.min_x = area.min_x.min(min_x.max(left));
                area.max_x = area.max_x.max(max_x.min(left + CHUNK - 1));
                area.min_y = area.min_y.min(min_y.max(top));
                area.max_y = area.max_y.max(max_y.min(top + CHUNK - 1));
            }
        }
    }

    #[inline]
    fn swap(&mut self, x: i32, y: i32, to_x: i32, to_y: i32) {
        let (from, to) = (self.index(x, y), self.index(to_x, to_y));
        self.pixels.swap(from, to);
        self.pixels[from].step = self.step;
        self.pixels[to].step = self.step;
        self.wake_opened(x, y);
        self.wake(to_x, to_y);
    }

    /// Advances the world by one step.
    ///
    /// Only pixels that recently changed, and their neighbors, are simulated.
    pub fn step(&mut self) {
        self.step = self.step.wrapping_add(1);
        std::mem::swap(&mut self.active, &mut self.next_active);
        self.next_active.fill(ActiveArea::EMPTY);

        // From bottom to top, so that a falling column moves as a whole.
        for chunk_y in (0..self.chunks_y).rev() {
            let first = (chunk_y * self.chunks_x) as usize;
            let row = first..first + self.chunks_x as usize;
            let Some((min_y, max_y)) = self.active[row]
                .iter()
                .filter(|area| !area.is_empty())
                .map(|area| (area.min_y, area.max_y))
                .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
            else {
                continue;
            };
            for y in (min_y..=max_y).rev() {
                // A fixed direction would make matter drift sideways.
                let left_to_right = self.random.next() & 1 == 0;
                for offset in 0..self.chunks_x {
                    let chunk_x = if left_to_right {
                        offset
                    } else {
                        self.chunks_x - 1 - offset
                    };
                    let area = self.active[first + chunk_x as usize];
                    if y < area.min_y || y > area.max_y {
                        continue;
                    }
                    if left_to_right {
                        for x in area.min_x..=area.max_x {
                            self.step_pixel(x, y);
                        }
                    } else {
                        for x in (area.min_x..=area.max_x).rev() {
                            self.step_pixel(x, y);
                        }
                    }
                }
            }
        }

        self.step_particles();
    }

    #[inline]
    fn step_pixel(&mut self, x: i32, y: i32) {
        let pixel = self.pixels[self.index(x, y)];
        let traits = self.traits[pixel.material.index()];
        if traits.kind == MaterialKind::Empty {
            return;
        }
        if pixel.step == self.step {
            // Moved already, or changed exactly 256 steps ago. Look at it next time.
            self.wake(x, y);
            return;
        }

        if traits.reacts && self.react(x, y, pixel.material) {
            return;
        }
        if traits.ignites {
            self.ignite_neighbors(x, y);
        }
        if traits.decays && self.decay(x, y, pixel) {
            return;
        }
        match traits.kind {
            MaterialKind::Empty | MaterialKind::Solid => {}
            MaterialKind::Powder => self.step_powder(x, y, traits),
            MaterialKind::Liquid => self.step_liquid(x, y, pixel.material, traits),
            MaterialKind::Gas => self.step_gas(x, y, traits),
            MaterialKind::Fire => self.step_fire(x, y, pixel),
        }
    }

    /// Performs reactions with the neighbors, returning whether the pixel itself was
    /// replaced.
    fn react(&mut self, x: i32, y: i32, material: MaterialId) -> bool {
        for (dx, dy) in NEIGHBORS {
            let (neighbor_x, neighbor_y) = (x + dx, y + dy);
            let Some(reaction) = self
                .material_at(neighbor_x, neighbor_y)
                .and_then(|neighbor| self.materials.reaction(material, neighbor))
            else {
                continue;
            };
            self.wake(x, y);
            if !self.random.chance(reaction.chance) {
                continue;
            }
            if let Some(product) = reaction.neighbor {
                self.put(neighbor_x, neighbor_y, product);
            }
            if let Some((product, chance)) = reaction.this
                && self.random.chance(chance)
            {
                self.put(x, y, product);
                return true;
            }
        }
        false
    }

    fn ignite_neighbors(&mut self, x: i32, y: i32) {
        for (dx, dy) in NEIGHBORS {
            let (neighbor_x, neighbor_y) = (x + dx, y + dy);
            let Some(flammability) = self
                .material_at(neighbor_x, neighbor_y)
                .and_then(|neighbor| self.materials.get(neighbor)?.flammability)
            else {
                continue;
            };
            self.wake(x, y);
            if self.random.chance(flammability.chance) {
                self.burn(neighbor_x, neighbor_y);
            }
        }
    }

    /// Sets a pixel on fire, returning whether it is flammable.
    pub fn ignite(&mut self, point: Vec2i) -> bool {
        self.burn(point.x, point.y)
    }

    pub(crate) fn burn(&mut self, x: i32, y: i32) -> bool {
        let flammability = self
            .material_at(x, y)
            .and_then(|material| self.materials.get(material)?.flammability);
        flammability
            .is_some_and(|burning| self.put_with_life(x, y, burning.fire, burning.burn_time.max(1)))
    }

    /// Ages a pixel, returning whether it was replaced.
    fn decay(&mut self, x: i32, y: i32, pixel: Pixel) -> bool {
        let life = pixel.life.saturating_sub(1);
        if life > 0 {
            let index = self.index(x, y);
            self.pixels[index].life = life;
            self.wake(x, y);
            return false;
        }
        let decay = self.materials.get(pixel.material).and_then(|m| m.decay);
        let product = match decay {
            Some(decay) if self.random.chance(decay.chance) => decay.into,
            _ => MaterialId::EMPTY,
        };
        self.put(x, y, product);
        true
    }

    /// Returns whether a powder or liquid can move into the pixel.
    #[inline]
    fn yields(&self, x: i32, y: i32, density: u8) -> bool {
        let Some(material) = self.material_at(x, y) else {
            return false;
        };
        let traits = &self.traits[material.index()];
        match traits.kind {
            MaterialKind::Empty | MaterialKind::Gas | MaterialKind::Fire => true,
            MaterialKind::Liquid => traits.density < density,
            MaterialKind::Solid | MaterialKind::Powder => false,
        }
    }

    /// Returns where a powder or liquid falls to, if it can.
    fn fall_target(&mut self, x: i32, y: i32, density: u8) -> Option<(i32, i32)> {
        if self.yields(x, y + 1, density) {
            // Falls faster where nothing slows it down.
            let is_free = self.is_open(x, y + 1) && self.is_open(x, y + 2);
            return Some((x, if is_free { y + 2 } else { y + 1 }));
        }
        let side = self.random.sign();
        [side, -side]
            .into_iter()
            .map(|dx| x + dx)
            .find(|&x| self.yields(x, y + 1, density) && self.yields(x, y, density))
            .map(|x| (x, y + 1))
    }

    /// Returns where a liquid that cannot fall flows to, if it can.
    fn flow_target(
        &mut self,
        x: i32,
        y: i32,
        material: MaterialId,
        traits: Traits,
    ) -> Option<(i32, i32)> {
        // Flow towards the nearest lower place. Liquids that spread without one would
        // never come to rest.
        let side = self.random.sign();
        for dx in [side, -side] {
            for distance in 1..=i32::from(traits.flow_distance) {
                let target = x + dx * distance;
                if !self.yields(target, y, traits.density) {
                    break;
                }
                if self.yields(target, y + 1, traits.density) {
                    return Some((x + dx * distance.min(4), y));
                }
            }
        }
        // Liquid pressed down from above moves aside, which levels the surface.
        if self.material_at(x, y - 1) != Some(material) {
            return None;
        }
        [side, -side]
            .into_iter()
            .map(|dx| (x + dx, y))
            .find(|&(x, y)| self.yields(x, y, traits.density))
    }

    /// Moves a pixel unless its viscosity holds it back this time.
    fn move_viscous(&mut self, x: i32, y: i32, target: Option<(i32, i32)>, viscosity: f32) {
        let Some((to_x, to_y)) = target else {
            return;
        };
        if viscosity > 0.0 && self.random.chance(viscosity) {
            // It can move later, so it must not fall asleep.
            self.wake(x, y);
        } else {
            self.swap(x, y, to_x, to_y);
        }
    }

    fn step_powder(&mut self, x: i32, y: i32, traits: Traits) {
        // Sinks slowly through liquids.
        if self.kind_at(x, y + 1) == MaterialKind::Liquid
            && self.yields(x, y + 1, traits.density)
            && self.random.chance(0.5)
        {
            self.wake(x, y);
            return;
        }
        let target = self.fall_target(x, y, traits.density);
        self.move_viscous(x, y, target, traits.viscosity);
    }

    fn step_liquid(&mut self, x: i32, y: i32, material: MaterialId, traits: Traits) {
        let target = self
            .fall_target(x, y, traits.density)
            .or_else(|| self.flow_target(x, y, material, traits));
        self.move_viscous(x, y, target, traits.viscosity);
    }

    /// Returns whether a gas can rise into the pixel.
    fn gas_can_enter(&self, x: i32, y: i32, density: u8) -> bool {
        let Some(material) = self.material_at(x, y) else {
            return false;
        };
        let traits = &self.traits[material.index()];
        match traits.kind {
            MaterialKind::Empty | MaterialKind::Liquid => true,
            MaterialKind::Gas => traits.density > density,
            _ => false,
        }
    }

    fn step_gas(&mut self, x: i32, y: i32, traits: Traits) {
        let can_rise = (-1..=1).any(|dx| self.gas_can_enter(x + dx, y - 1, traits.density));
        if can_rise {
            // It only tries one direction at a time, so it must stay awake.
            self.wake(x, y);
        }
        if self.random.chance(0.4) {
            return;
        }
        let dx = (self.random.next() % 3) as i32 - 1;
        if can_rise && self.gas_can_enter(x + dx, y - 1, traits.density) {
            self.swap(x, y, x + dx, y - 1);
        } else if dx != 0
            && self.kind_at(x + dx, y) == MaterialKind::Empty
            && self.random.chance(0.5)
        {
            self.swap(x, y, x + dx, y);
        }
    }

    fn step_fire(&mut self, x: i32, y: i32, pixel: Pixel) {
        // Flicker.
        let index = self.index(x, y);
        self.pixels[index].shade = self.random.next() as u8;
        self.wake(x, y);

        if pixel.life < RISING_FLAME {
            let dx = (self.random.next() % 3) as i32 - 1;
            if self.kind_at(x + dx, y - 1) == MaterialKind::Empty && self.random.chance(0.45) {
                self.swap(x, y, x + dx, y - 1);
            }
        } else if self.kind_at(x, y - 1) == MaterialKind::Empty && self.random.chance(0.08) {
            self.put_with_life(x, y - 1, pixel.material, SMALL_FLAME);
        }
    }
}
