use clione_core::{App, InputEvent, Plugin, ScheduleStage, SystemContext, SystemSet};

use crate::{keyboard::KeyboardInput, settings::InputSettings, text::TextInput};

/// Systems that clear per-frame input state.
pub struct InputResetSet;

impl SystemSet for InputResetSet {}

/// Systems that translate input events into input state.
pub struct InputProcessingSet;

impl SystemSet for InputProcessingSet {}

/// A plugin that adds input handling to the application.
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(InputSettings::default());
        app.insert_resource(KeyboardInput::default());
        app.insert_resource(TextInput::default());

        // Register the input message queue.
        app.world_mut().add_messages::<InputEvent>();

        // Clear transient states at the beginning of each frame.
        app.add_systems_in_set(
            ScheduleStage::PreInput,
            InputResetSet,
            |ctx: &mut SystemContext<'_>| {
                if let Some(input) = ctx.resource_mut::<KeyboardInput>() {
                    input.clear_frame();
                }
            },
        )
        .expect("keyboard input reset system must be registered once");
        app.add_systems_in_set(
            ScheduleStage::PreInput,
            InputResetSet,
            |ctx: &mut SystemContext<'_>| {
                if let Some(input) = ctx.resource_mut::<TextInput>() {
                    input.clear_frame();
                }
            },
        )
        .expect("text input reset system must be registered once");

        // Apply input events to KeyboardInput.
        app.add_systems_in_set(
            ScheduleStage::Input,
            InputProcessingSet,
            |ctx: &mut SystemContext<'_>| {
                let Some(mut reader) = ctx.message_reader::<InputEvent>() else {
                    return;
                };

                let Some(input) = ctx.resource_mut::<KeyboardInput>() else {
                    return;
                };

                for event in reader.read() {
                    input.process_event(event);
                }
            },
        )
        .expect("keyboard input processing system must be registered once");
        // Apply input events to TextInput.
        app.add_systems_in_set(
            ScheduleStage::Input,
            InputProcessingSet,
            |ctx: &mut SystemContext<'_>| {
                let Some(mut reader) = ctx.message_reader::<InputEvent>() else {
                    return;
                };

                let Some(input) = ctx.resource_mut::<TextInput>() else {
                    return;
                };

                for event in reader.read() {
                    input.process_event(event);
                }
            },
        )
        .expect("text input processing system must be registered once");
    }
}
