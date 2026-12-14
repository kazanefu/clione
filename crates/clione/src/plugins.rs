use crate::prelude::*;

/// A default plugin that adds core, rendering, collision, input, and terminal I/O plugins.
pub struct DefaultPlugin {
    /// The output frame size for the default plugin.
    pub output_frame_size: Size,
}

impl Plugin for DefaultPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(clione_core::CorePlugins)
            .add_plugins(clione_render::DefaultRenderPlugin {
                output_frame_size: self.output_frame_size,
            })
            .add_plugins(clione_collision::CollisionPlugin)
            .add_plugins(clione_input::InputPlugin)
            .add_plugins(clione_terminal::TerminalInputPlugin)
            .add_plugins(clione_terminal::TerminalRenderPlugin);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_plugin_installs_collision_detection() {
        let mut app = App::new();
        app.add_plugins(DefaultPlugin {
            output_frame_size: Size::new(80, 24),
        });

        assert!(
            app.world()
                .resource::<clione_collision::CollisionState>()
                .is_some()
        );
    }
}
