//! Common materials, contained in [`Materials::standard`].
//!
//! | Material | Behavior |
//! |---|---|
//! | [`BEDROCK`] | Solid that cannot be destroyed |
//! | [`STONE`], [`METAL`] | Solids that acid dissolves |
//! | [`WOOD`], [`COAL`] | Solids that burn |
//! | [`ICE`] | Solid that melts at fire and lava |
//! | [`SAND`], [`GRAVEL`] | Powders |
//! | [`GUNPOWDER`] | Powder that burns down very quickly |
//! | [`WATER`] | Extinguishes fire |
//! | [`OIL`] | Floats on water and burns |
//! | [`ACID`] | Dissolves most materials and is used up |
//! | [`LAVA`] | Flows slowly, ignites, and becomes stone in water |
//! | [`STEAM`] | Gas that partly condenses to water |
//! | [`SMOKE`] | Gas that vanishes |
//! | [`FLAMMABLE_GAS`] | Gas that burns quickly |
//! | [`FIRE`] | Spreads to flammable neighbors and leaves smoke |

use clione_core::Color;

use crate::{Decay, Flammability, Material, MaterialId, Materials, Reaction};

/// Nothing. The same as [`MaterialId::EMPTY`].
pub const EMPTY: MaterialId = MaterialId::EMPTY;
/// An indestructible solid.
pub const BEDROCK: MaterialId = MaterialId(1);
/// A solid that breaks into [`GRAVEL`].
pub const STONE: MaterialId = MaterialId(2);
/// A hard solid that breaks into [`GRAVEL`].
pub const METAL: MaterialId = MaterialId(3);
/// A flammable solid.
pub const WOOD: MaterialId = MaterialId(4);
/// A flammable solid that burns for a long time.
pub const COAL: MaterialId = MaterialId(5);
/// A solid that melts to [`WATER`].
pub const ICE: MaterialId = MaterialId(6);
/// A powder.
pub const SAND: MaterialId = MaterialId(7);
/// A powder, the debris of [`STONE`].
pub const GRAVEL: MaterialId = MaterialId(8);
/// A powder that burns very quickly.
pub const GUNPOWDER: MaterialId = MaterialId(9);
/// A liquid that extinguishes fire.
pub const WATER: MaterialId = MaterialId(10);
/// A flammable liquid that is lighter than water.
pub const OIL: MaterialId = MaterialId(11);
/// A liquid that dissolves most materials.
pub const ACID: MaterialId = MaterialId(12);
/// A viscous liquid that ignites its neighbors.
pub const LAVA: MaterialId = MaterialId(13);
/// A gas that partly condenses to [`WATER`].
pub const STEAM: MaterialId = MaterialId(14);
/// A gas that vanishes.
pub const SMOKE: MaterialId = MaterialId(15);
/// A flammable gas.
pub const FLAMMABLE_GAS: MaterialId = MaterialId(16);
/// Fire that leaves [`SMOKE`].
pub const FIRE: MaterialId = MaterialId(17);

const fn burns(chance: f32, burn_time: u8) -> Option<Flammability> {
    Some(Flammability {
        chance,
        burn_time,
        fire: FIRE,
    })
}

pub(crate) fn materials() -> Materials {
    let rgb = Color::rgb;
    let mut materials = Materials::new();
    // The order must match the constants above, which a test checks.
    for material in [
        Material::solid("bedrock", Material::INDESTRUCTIBLE, rgb(52, 50, 60)),
        Material {
            debris: Some(GRAVEL),
            ..Material::solid("stone", 20, rgb(112, 100, 92))
        },
        Material {
            debris: Some(GRAVEL),
            color_variation: 8,
            ..Material::solid("metal", 90, rgb(122, 132, 142))
        },
        Material {
            flammability: burns(0.035, 150),
            ..Material::solid("wood", 12, rgb(134, 92, 48))
        },
        Material {
            flammability: burns(0.02, 230),
            ..Material::solid("coal", 12, rgb(42, 40, 46))
        },
        Material::solid("ice", 14, rgb(150, 206, 232)),
        Material::powder("sand", 180, rgb(206, 176, 104)),
        Material::powder("gravel", 190, rgb(104, 92, 84)),
        Material {
            flammability: burns(0.8, 14),
            ..Material::powder("gunpowder", 170, rgb(92, 62, 88))
        },
        Material::liquid("water", 100, rgb(44, 104, 204)),
        Material {
            flammability: burns(0.35, 60),
            ..Material::liquid("oil", 80, rgb(92, 66, 36))
        },
        Material::liquid("acid", 110, rgb(168, 236, 40)),
        Material {
            viscosity: 0.55,
            flow_distance: 4,
            ignites: true,
            color_variation: 40,
            ..Material::liquid("lava", 160, rgb(250, 104, 24))
        },
        Material {
            decay: Some(Decay {
                min_steps: 160,
                max_steps: 250,
                into: WATER,
                chance: 0.6,
            }),
            ..Material::gas("steam", 2, rgb(168, 180, 196))
        },
        Material {
            decay: Some(Decay {
                min_steps: 60,
                max_steps: 140,
                into: EMPTY,
                chance: 1.0,
            }),
            ..Material::gas("smoke", 3, rgb(72, 70, 76))
        },
        Material {
            flammability: burns(1.0, 12),
            ..Material::gas("flammable gas", 1, rgb(122, 142, 70))
        },
        Material {
            decay: Some(Decay {
                min_steps: 24,
                max_steps: 48,
                into: SMOKE,
                chance: 0.3,
            }),
            ..Material::fire("fire", 24, 48, rgb(240, 140, 50))
        },
    ] {
        materials.add(material);
    }

    materials.add_reaction(
        LAVA,
        WATER,
        Reaction::new(1.0)
            .neighbor_becomes(STEAM)
            .self_becomes(STONE, 1.0),
    );
    materials.add_reaction(LAVA, ICE, Reaction::new(1.0).neighbor_becomes(WATER));
    materials.add_reaction(FIRE, ICE, Reaction::new(0.06).neighbor_becomes(WATER));
    materials.add_reaction(
        WATER,
        FIRE,
        Reaction::new(1.0)
            .neighbor_becomes(STEAM)
            .self_becomes(EMPTY, 0.25),
    );
    materials.add_reaction(ACID, WATER, Reaction::new(0.03).self_becomes(WATER, 1.0));
    for (dissolved, chance) in [
        (STONE, 0.03),
        (METAL, 0.006),
        (WOOD, 0.03),
        (COAL, 0.03),
        (ICE, 0.03),
        (SAND, 0.03),
        (GRAVEL, 0.03),
        (GUNPOWDER, 0.03),
        (OIL, 0.03),
    ] {
        materials.add_reaction(
            ACID,
            dissolved,
            Reaction::new(chance)
                .neighbor_becomes(EMPTY)
                .self_becomes(SMOKE, 0.55),
        );
    }
    materials
}
