use crate::prelude::*;

/// Installs everything a game needs: transforms, rendering, collision detection,
/// input, and terminal I/O.
///
/// The game runs at up to 60 ticks per second. Insert another [`FrameRateLimit`] after
/// this plugin to change that.
///
/// Adding it immediately switches the terminal to the alternate screen. Tests should
/// add only the plugins they need instead.
pub struct DefaultPlugin {
    /// The size of the rendered frame in cells. It only follows the terminal size if
    /// [`FrameResizePlugin`] is added.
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
            .add_plugins(clione_terminal::TerminalRenderPlugin)
            .insert_resource(FrameRateLimit::fps(60.0));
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
