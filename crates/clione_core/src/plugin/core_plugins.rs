use super::*;
use crate::TransformPlugin;

/// A plugin that adds core plugins to the app.
pub struct CorePlugins;

impl Plugin for CorePlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins(TransformPlugin);
    }
}
