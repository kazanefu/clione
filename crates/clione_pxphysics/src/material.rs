use clione_core::Color;

/// Identifies a material of a [`Materials`] collection.
///
/// Identifiers of the predefined materials are in [`standard`](crate::standard). An
/// identifier that is unknown to a world behaves like [`MaterialId::EMPTY`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct MaterialId(pub(crate) u8);

impl MaterialId {
    /// The absence of matter, which exists in every collection.
    pub const EMPTY: Self = Self(0);

    /// Returns the position in the collection, in the order of the
    /// [`Materials::add`] calls.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// How a material moves.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MaterialKind {
    /// Nothing. Everything can move into it.
    #[default]
    Empty,
    /// Never moves.
    Solid,
    /// Falls and forms piles.
    Powder,
    /// Falls and spreads sideways.
    Liquid,
    /// Rises.
    Gas,
    /// Stays at its fuel and sends short flames upwards.
    ///
    /// It also gives way to everything, like a gas. It needs a [`Decay`], or it burns
    /// forever.
    Fire,
}

/// How a material catches fire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flammability {
    /// The probability per step of catching fire from each burning neighbor.
    pub chance: f32,
    /// The number of steps the fire lasts.
    pub burn_time: u8,
    /// The material that replaces the burning pixel, usually of
    /// [`MaterialKind::Fire`].
    ///
    /// Its [`Decay`] decides what remains; the burn time replaces its lifetime.
    pub fire: MaterialId,
}

/// How a material changes after some time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decay {
    /// The shortest lifetime in steps.
    pub min_steps: u8,
    /// The longest lifetime in steps.
    pub max_steps: u8,
    /// The material it turns into.
    pub into: MaterialId,
    /// The probability of turning into [`into`](Self::into) instead of vanishing.
    pub chance: f32,
}

/// A change that happens where two materials touch.
///
/// ```
/// use clione_pxphysics::{Materials, Reaction, standard::*};
///
/// let mut materials = Materials::standard();
/// // Water slowly washes sand away and becomes unusable itself half of the time.
/// materials.add_reaction(
///     WATER,
///     SAND,
///     Reaction::new(0.01)
///         .neighbor_becomes(MaterialId::EMPTY)
///         .self_becomes(MaterialId::EMPTY, 0.5),
/// );
/// # use clione_pxphysics::MaterialId;
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reaction {
    /// The probability per step and neighbor.
    pub chance: f32,
    /// What the neighbor turns into, or `None` to keep it.
    pub neighbor: Option<MaterialId>,
    /// What the reacting pixel turns into and the probability of that when the
    /// reaction happens, or `None` to keep it.
    pub this: Option<(MaterialId, f32)>,
}

impl Reaction {
    /// Creates a reaction without results.
    pub const fn new(chance: f32) -> Self {
        Self {
            chance,
            neighbor: None,
            this: None,
        }
    }

    /// Sets what the neighbor turns into.
    pub const fn neighbor_becomes(mut self, material: MaterialId) -> Self {
        self.neighbor = Some(material);
        self
    }

    /// Sets what the reacting pixel turns into, and how probable that is when the
    /// reaction happens.
    pub const fn self_becomes(mut self, material: MaterialId, chance: f32) -> Self {
        self.this = Some((material, chance));
        self
    }
}

/// The properties of a material.
///
/// Start with a constructor and change the fields as needed:
///
/// ```
/// use clione_core::Color;
/// use clione_pxphysics::{Material, Materials};
///
/// let mut materials = Materials::standard();
/// let honey = materials.add(Material {
///     viscosity: 0.9,
///     flow_distance: 2,
///     ..Material::liquid("honey", 140, Color::rgb(230, 160, 30))
/// });
/// assert_eq!(materials.get(honey).unwrap().name, "honey");
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    /// The name, for display and [`Materials::find`].
    pub name: String,
    /// How it moves.
    pub kind: MaterialKind,
    /// Powders and liquids sink through lighter liquids, and gases rise through
    /// heavier gases.
    pub density: u8,
    /// The color.
    pub color: Color,
    /// The largest random difference of each pixel from the color, per channel. Only
    /// used with [`Color::Rgb`].
    pub color_variation: u8,
    /// The probability per step that a powder or liquid does not move.
    pub viscosity: f32,
    /// How far a liquid looks for a lower place, in pixels.
    ///
    /// The surface may keep a slope of one pixel in this distance. Large values level it
    /// better but take longer while the liquid moves.
    pub flow_distance: u8,
    /// Resistance against explosions. [`Material::INDESTRUCTIBLE`] also holds
    /// everything attached to it in place.
    pub hardness: u8,
    /// What explosions throw through the air and fragments turn into.
    ///
    /// With `None`, powders and liquids are thrown as they are, and solids vanish.
    pub debris: Option<MaterialId>,
    /// Whether it sets flammable neighbors on fire. Always the case for
    /// [`MaterialKind::Fire`].
    pub ignites: bool,
    /// How it catches fire, or `None` if it does not burn.
    pub flammability: Option<Flammability>,
    /// How it changes with time, or `None` if it lasts forever.
    pub decay: Option<Decay>,
}

impl Material {
    /// The [`hardness`](Self::hardness) of materials that no explosion destroys.
    pub const INDESTRUCTIBLE: u8 = u8::MAX;

    fn new(name: impl Into<String>, kind: MaterialKind, density: u8, color: Color) -> Self {
        Self {
            name: name.into(),
            kind,
            density,
            color,
            color_variation: 12,
            viscosity: 0.0,
            flow_distance: 14,
            hardness: 1,
            debris: None,
            ignites: false,
            flammability: None,
            decay: None,
        }
    }

    /// Creates a solid with the given [`hardness`](Self::hardness).
    pub fn solid(name: impl Into<String>, hardness: u8, color: Color) -> Self {
        Self {
            hardness,
            ..Self::new(name, MaterialKind::Solid, u8::MAX, color)
        }
    }

    /// Creates a powder.
    pub fn powder(name: impl Into<String>, density: u8, color: Color) -> Self {
        Self::new(name, MaterialKind::Powder, density, color)
    }

    /// Creates a liquid.
    pub fn liquid(name: impl Into<String>, density: u8, color: Color) -> Self {
        Self::new(name, MaterialKind::Liquid, density, color)
    }

    /// Creates a gas.
    pub fn gas(name: impl Into<String>, density: u8, color: Color) -> Self {
        Self::new(name, MaterialKind::Gas, density, color)
    }

    /// Creates a fire with a lifetime between the given numbers of steps.
    ///
    /// The lifetime does not apply to fires started by burning materials.
    pub fn fire(name: impl Into<String>, min_steps: u8, max_steps: u8, color: Color) -> Self {
        Self {
            color_variation: 60,
            decay: Some(Decay {
                min_steps,
                max_steps,
                into: MaterialId::EMPTY,
                chance: 1.0,
            }),
            ..Self::new(name, MaterialKind::Fire, 0, color)
        }
    }
}

/// The materials of a [`PixelWorld`](crate::PixelWorld) and their reactions.
#[derive(Clone, Debug)]
pub struct Materials {
    materials: Vec<Material>,
    reactions: Vec<Reaction>,
    /// For every pair, the index in `reactions` plus one, or zero. The reacting
    /// material selects the row.
    reaction_table: Vec<u16>,
}

const TABLE_WIDTH: usize = 256;

impl Default for Materials {
    fn default() -> Self {
        Self::new()
    }
}

impl Materials {
    /// Creates a collection that only contains [`MaterialId::EMPTY`].
    pub fn new() -> Self {
        let empty = Material {
            color_variation: 0,
            ..Material::new("empty", MaterialKind::Empty, 0, Color::Transparent)
        };
        Self {
            materials: vec![empty],
            reactions: Vec::new(),
            reaction_table: vec![0; TABLE_WIDTH],
        }
    }

    /// Creates a collection with the materials in [`standard`](crate::standard).
    pub fn standard() -> Self {
        crate::standard::materials()
    }

    /// Adds a material and returns its identifier.
    ///
    /// # Panics
    ///
    /// Panics if there are already 256 materials.
    pub fn add(&mut self, material: Material) -> MaterialId {
        let id = u8::try_from(self.materials.len()).expect("a world can have 256 materials");
        self.materials.push(material);
        self.reaction_table
            .resize(self.materials.len() * TABLE_WIDTH, 0);
        MaterialId(id)
    }

    /// Defines what happens where a pixel of `material` touches a `neighbor`.
    ///
    /// Replaces an earlier reaction of the same pair. The opposite pair is
    /// independent; defining one of them is enough.
    ///
    /// # Panics
    ///
    /// Panics if `material` is not part of this collection.
    pub fn add_reaction(&mut self, material: MaterialId, neighbor: MaterialId, reaction: Reaction) {
        assert!(
            material.index() < self.materials.len(),
            "the material must be added before its reactions"
        );
        let slot = &mut self.reaction_table[material.index() * TABLE_WIDTH + neighbor.index()];
        if *slot == 0 {
            self.reactions.push(reaction);
            *slot = u16::try_from(self.reactions.len()).expect("too many reactions");
        } else {
            self.reactions[usize::from(*slot) - 1] = reaction;
        }
    }

    /// Returns the reaction of `material` when it touches `neighbor`.
    #[inline]
    pub fn reaction(&self, material: MaterialId, neighbor: MaterialId) -> Option<Reaction> {
        let index = material.index() * TABLE_WIDTH + neighbor.index();
        match self.reaction_table.get(index) {
            None | Some(0) => None,
            Some(&slot) => Some(self.reactions[usize::from(slot) - 1]),
        }
    }

    /// Returns whether a material reacts with any neighbor.
    pub(crate) fn has_reactions(&self, material: MaterialId) -> bool {
        let start = material.index() * TABLE_WIDTH;
        self.reaction_table[start..start + TABLE_WIDTH]
            .iter()
            .any(|&slot| slot != 0)
    }

    /// Returns a material, or `None` if the identifier is unknown.
    pub fn get(&self, id: MaterialId) -> Option<&Material> {
        self.materials.get(id.index())
    }

    /// Changes a material, or returns `None` if the identifier is unknown.
    pub fn get_mut(&mut self, id: MaterialId) -> Option<&mut Material> {
        self.materials.get_mut(id.index())
    }

    /// Returns the first material with a name.
    pub fn find(&self, name: &str) -> Option<MaterialId> {
        self.iter()
            .find(|(_, material)| material.name == name)
            .map(|(id, _)| id)
    }

    /// Iterates over all materials, including [`MaterialId::EMPTY`].
    pub fn iter(&self) -> impl Iterator<Item = (MaterialId, &Material)> {
        self.materials
            .iter()
            .enumerate()
            .map(|(index, material)| (MaterialId(index as u8), material))
    }
}
