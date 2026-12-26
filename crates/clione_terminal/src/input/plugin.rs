use clione_core::{App, InputEvent, Plugin, ScheduleStage, SystemContext, SystemSet};
use clione_input::{InputMode, InputSettings, KeyCodeSupport};
use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};

use super::TerminalInput;

/// Set by the process-wide signal handler and consumed by the polling system.
static CTRL_C_REQUESTED: AtomicBool = AtomicBool::new(false);
/// The handler can only be installed once per process.
static CTRL_C_HANDLER: OnceLock<Result<(), String>> = OnceLock::new();

/// The set that polls terminal input, in `PreInput`.
pub struct TerminalInputSet;

/// The set that enables the input mode and detects terminal features, in `Startup`.
pub struct TerminalInputSetupSet;

impl SystemSet for TerminalInputSet {}
impl SystemSet for TerminalInputSetupSet {}

/// Reads terminal input and sends it as [`InputEvent`] messages.
///
/// The input mode is taken from [`InputSettings`]: [`InputMode::Raw`] by default,
/// applied during `Startup` and checked again in every `PreInput` stage.
/// [`InputMode::Line`] restores the ordinary terminal mode, but reading lines is not
/// implemented yet.
///
/// Ctrl-C sends [`InputEvent::Quit`]. If it arrives as a process signal instead of a
/// key, the plugin also requests [`AppExit`](clione_core::AppExit). A failure to read
/// input requests an exit as well; see [`TerminalInput::last_error`].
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
        app.add_systems_in_set(
            ScheduleStage::Startup,
            TerminalInputSetupSet,
            set_terminal_capabilities,
        )
        .expect("terminal input setup system must be registered once");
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

    match input.set_mode(mode).and_then(|()| input.poll_events()) {
        Ok(_) => {}
        Err(error) => {
            input.record_error(error);
            if let Some(exit) = context.resource_mut::<clione_core::AppExit>() {
                exit.request();
            }
            return;
        }
    }

    if ctrl_c_requested {
        input.event_buffer.push(InputEvent::Quit);
        if let Some(exit) = context.resource_mut::<clione_core::AppExit>() {
            exit.request();
        }
    }
    write_events(context, &input.event_buffer);
}

fn write_events(context: &mut SystemContext<'_>, events: &[InputEvent]) {
    if !events.is_empty() {
        let mut writer = context.message_writer::<InputEvent>();
        for event in events {
            writer.write(event.clone());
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

fn set_terminal_capabilities(ctx: &mut SystemContext) {
    let input_settings = ctx
        .resource_mut::<InputSettings>()
        .expect("Resource not found: InputSettings");
    let terminal_input = ctx
        .resource_mut::<TerminalInput>()
        .expect("Resource not found: TerminalInput");
    terminal_input
        .set_mode(input_settings.mode)
        .expect("failed to set terminal input mode");
    input_settings.capabilities.key_code = if terminal_input.mode.keyboard_enhancement_active {
        KeyCodeSupport::Supported
    } else {
        KeyCodeSupport::Unsupported
    };
    input_settings.capabilities.key_release = key_release_support();
    if input_settings.capabilities.key_release == KeyCodeSupport::Unknown
        && input_settings.capabilities.key_code == KeyCodeSupport::Supported
    {
        input_settings.capabilities.key_release = KeyCodeSupport::Supported;
    }
}

/// Windows always reports releases. Elsewhere it depends on the keyboard protocol.
fn key_release_support() -> KeyCodeSupport {
    if cfg!(windows) {
        KeyCodeSupport::Supported
    } else {
        KeyCodeSupport::Unknown
    }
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
