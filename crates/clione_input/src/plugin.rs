use clione_core::{App, InputEvent, Plugin, ScheduleStage, SystemContext, SystemSet};

use crate::{keyboard::KeyboardInput, mouse::MouseInput, settings::InputSettings, text::TextInput};

/// Systems that clear per-tick input state, in `PreInput`.
pub struct InputResetSet;

impl SystemSet for InputResetSet {}

/// Systems that translate input events into input state, in `Input`.
pub struct InputProcessingSet;

impl SystemSet for InputProcessingSet {}

/// Installs [`KeyboardInput`], [`MouseInput`], [`TextInput`], and [`InputSettings`]
/// and keeps them up to date.
///
/// It also registers the [`InputEvent`] message.
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(InputSettings::default());
        app.insert_resource(KeyboardInput::default());
        app.insert_resource(MouseInput::default());
        app.insert_resource(TextInput::default());

        // Register the input message queue.
        app.world_mut().add_messages::<InputEvent>();

        // Clear per-tick states before new events are processed.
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
                if let Some(input) = ctx.resource_mut::<MouseInput>() {
                    input.clear_frame();
                }
            },
        )
        .expect("mouse input reset system must be registered once");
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
                if let Some(settings) = ctx.resource::<InputSettings>() {
                    input.configure(settings);
                }

                for event in reader.read() {
                    input.process_event(event);
                }
            },
        )
        .expect("keyboard input processing system must be registered once");
        // Apply input events to MouseInput.
        app.add_systems_in_set(
            ScheduleStage::Input,
            InputProcessingSet,
            |ctx: &mut SystemContext<'_>| {
                let Some(mut reader) = ctx.message_reader::<InputEvent>() else {
                    return;
                };

                let Some(input) = ctx.resource_mut::<MouseInput>() else {
                    return;
                };

                for event in reader.read() {
                    input.process_event(event);
                }
                // A disabled mouse never reports the release of its buttons.
                if ctx
                    .resource::<InputSettings>()
                    .is_some_and(|settings| !settings.mouse_capture)
                {
                    input.release_all();
                }
            },
        )
        .expect("mouse input processing system must be registered once");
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
