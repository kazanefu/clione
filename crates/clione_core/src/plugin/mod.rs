use crate::App;

/// A reusable unit of application setup.
///
/// ```
/// use clione_core::{App, Plugin, ScheduleStage, World};
///
/// struct ScorePlugin;
///
/// impl Plugin for ScorePlugin {
///     fn build(&self, app: &mut App) {
///         app.insert_resource(0_u32);
///         app.add_systems(ScheduleStage::Update, |world: &mut World| {
///             *world.resource_mut::<u32>().unwrap() += 1;
///         });
///     }
/// }
///
/// let mut app = App::new();
/// app.add_plugins(ScorePlugin);
/// app.update();
/// assert_eq!(app.world().resource::<u32>(), Some(&1));
/// ```
pub trait Plugin {
    /// Registers the plugin's resources and systems on the application.
    fn build(&self, app: &mut App);
}

mod core_plugins;

pub use core_plugins::CorePlugins;
