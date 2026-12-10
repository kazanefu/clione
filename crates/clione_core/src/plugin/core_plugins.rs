use super::*;
use crate::TransformPlugin;

/// A plugin that registers the core transform propagation system.
pub struct CorePlugins;

impl Plugin for CorePlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins(TransformPlugin);
    }
}
