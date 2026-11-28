use clione_core::{Assets, Plugin};

use crate::image::ImageSource;

pub struct DefaultRenderPlugin;

impl Plugin for DefaultRenderPlugin {
    fn build(&self, app: &mut clione_core::App) {
        app.insert_resource(Assets::<&'static str, ImageSource>::new());
    }
}
