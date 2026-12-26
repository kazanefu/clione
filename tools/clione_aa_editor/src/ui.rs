//! The editor as a Clione plugin.

mod commands;
mod input;
mod render;
mod state;

#[cfg(test)]
mod tests;

pub(crate) use render::EditorPlugin;
pub(crate) use state::EditorState;
