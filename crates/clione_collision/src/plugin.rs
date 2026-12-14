use std::collections::HashSet;

use clione_core::{Plugin, SystemSet};

use crate::CollisionPair;

pub struct CollisionPlugin;
pub struct CollisionSet;

impl SystemSet for CollisionSet {}

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut clione_core::App) {
        app.insert_resource(CollisionState {
            previous: HashSet::new(),
            current: HashSet::new(),
        });
    }
}

struct CollisionState {
    previous: HashSet<CollisionPair>,
    current: HashSet<CollisionPair>,
}
