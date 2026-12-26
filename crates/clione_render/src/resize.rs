use clione_core::{
    App, InputEvent, OutputFrame, Plugin, ScheduleStage, Size, SystemContext, Vec2i,
};

use crate::Camera;

/// Makes the output frame follow the size of the terminal.
///
/// Cameras that draw into the whole output frame are resized with it. Other cameras
/// are not changed.
///
/// Add it after [`DefaultRenderPlugin`](crate::DefaultRenderPlugin). The initial size
/// is still chosen by that plugin; use `clione_terminal::terminal_size` to fill the
/// terminal from the start.
#[derive(Clone, Copy, Debug)]
pub struct FrameResizePlugin {
    /// The largest size of the output frame. Limit it if drawing very large terminals
    /// takes too long.
    pub max_size: Size,
}

impl Default for FrameResizePlugin {
    fn default() -> Self {
        Self {
            max_size: Size::new(u16::MAX, u16::MAX),
        }
    }
}

impl Plugin for FrameResizePlugin {
    fn build(&self, app: &mut App) {
        let max_size = self.max_size;
        app.add_message::<InputEvent>();
        app.add_systems(ScheduleStage::Input, move |context: &mut SystemContext| {
            resize_frame(context, max_size);
        });
    }
}

fn resize_frame(context: &mut SystemContext, max_size: Size) {
    let Some(mut reader) = context.message_reader::<InputEvent>() else {
        return;
    };
    let terminal_size = reader
        .read()
        .filter_map(|event| match event {
            InputEvent::Resize(size) => Some(*size),
            _ => None,
        })
        .last();
    let Some(terminal_size) = terminal_size else {
        return;
    };
    let new_size = Size::new(
        terminal_size.width.min(max_size.width),
        terminal_size.height.min(max_size.height),
    );

    let output_frame = context
        .resource_mut::<OutputFrame>()
        .expect("OutputFrame not found");
    let old_size = output_frame.frame.size();
    if new_size == old_size {
        return;
    }
    output_frame.resize(new_size);
    let mut cameras = context.query_mut::<&mut Camera>();
    for (_, camera) in cameras.iter_mut() {
        if camera.target_rect.min == Vec2i::new(0, 0) && camera.target_rect.size == old_size {
            camera.target_rect.size = new_size;
        }
    }
}
