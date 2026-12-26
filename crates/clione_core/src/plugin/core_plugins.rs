use super::*;
use crate::TransformPlugin;

/// The plugins that most applications need: currently only [`TransformPlugin`].
pub struct CorePlugins;

impl Plugin for CorePlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins(TransformPlugin);
    }
}
