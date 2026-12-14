use clione_core::{App, InputEvent, Plugin, ScheduleStage, SystemContext, SystemSet};
use clione_input::{InputMode, InputSettings};
use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};

use super::TerminalInput;

static CTRL_C_REQUESTED: AtomicBool = AtomicBool::new(false);
static CTRL_C_HANDLER: OnceLock<Result<(), String>> = OnceLock::new();

/// The set containing terminal input polling.
pub struct TerminalInputSet;

impl SystemSet for TerminalInputSet {}

/// A plugin that reads terminal input and publishes [`InputEvent`] messages.
///
/// The plugin applies the selected input mode on its first `PreInput` run
/// (`Raw` by default). `InputMode::Line` restores canonical mode, but line
/// collection is not yet implemented.
pub struct TerminalInputPlugin;

impl Plugin for TerminalInputPlugin {
    fn build(&self, app: &mut App) {
        CTRL_C_REQUESTED.store(false, Ordering::SeqCst);
        let ctrl_c_handler_result = install_ctrl_c_handler();
        if app.world().resource::<InputSettings>().is_none() {
            app.insert_resource(InputSettings::default());
        }
        let mut input = TerminalInput::default();
        input.set_ctrl_c_handler_result(ctrl_c_handler_result);
        app.insert_resource(input);
        app.add_message::<InputEvent>();
        app.add_systems_in_set(
            ScheduleStage::PreInput,
            TerminalInputSet,
            poll_terminal_input,
        )
        .expect("terminal input polling system must be registered once");
        app.add_exit_hook(|world| {
            if let Some(input) = world.resource_mut::<TerminalInput>()
                && let Err(error) = input.shutdown()
            {
                input.record_error(error);
            }
        });
    }
}

fn poll_terminal_input(context: &mut SystemContext<'_>) {
    let ctrl_c_requested = CTRL_C_REQUESTED.swap(false, Ordering::SeqCst);
    let mode = context
        .resource::<InputSettings>()
        .map_or(InputMode::Raw, |settings| settings.mode);

    let Some(input) = context.resource_mut::<TerminalInput>() else {
        return;
    };
    let result = input.set_mode(mode).and_then(|()| input.poll_events());
    let events = match result {
        Ok(events) => events,
        Err(error) => {
            input.record_error(error);
            if let Some(exit) = context.resource_mut::<clione_core::AppExit>() {
                exit.request();
            }
            return;
        }
    };

    let mut events = events;
    if ctrl_c_requested {
        events.push(InputEvent::Quit);
        if let Some(exit) = context.resource_mut::<clione_core::AppExit>() {
            exit.request();
        }
    }
    write_events(context, events);
}

fn write_events(context: &mut SystemContext<'_>, events: Vec<InputEvent>) {
    if !events.is_empty() {
        let mut writer = context.message_writer::<InputEvent>();
        for event in events {
            writer.write(event);
        }
    }
}

fn install_ctrl_c_handler() -> Result<(), String> {
    CTRL_C_HANDLER
        .get_or_init(|| {
            ctrlc::set_handler(|| CTRL_C_REQUESTED.store(true, Ordering::SeqCst))
                .map_err(|error| error.to_string())
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_registers_input_resources_without_touching_the_terminal() {
        let mut app = App::new();
        app.add_plugins(TerminalInputPlugin);

        assert!(app.world().resource::<InputSettings>().is_some());
        assert!(app.world().resource::<TerminalInput>().is_some());
        assert!(app.world().messages::<InputEvent>().is_some());
    }
}
