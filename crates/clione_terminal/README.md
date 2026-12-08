# clione_terminal

Provides terminal input and output plugins for Clione.

## Raw input

Install `TerminalInputPlugin` to poll crossterm events without blocking the game
loop. Events are written to the `Messages<InputEvent>` queue; install
`clione_input::InputPlugin` as well to populate `KeyboardInput` and `TextInput`.

```rust,ignore
use clione_core::{App, InputEvent, Messages};
use clione_input::{InputMode, InputSettings};
use clione_terminal::{TerminalInput, TerminalInputPlugin};

let mut app = App::new();
app.add_plugins(TerminalInputPlugin);

// Switch modes at runtime. Line mode currently only restores canonical input;
// line editing and submission are planned separately.
app.world_mut()
    .resource_mut::<InputSettings>()
    .unwrap()
    .set_mode(InputMode::Raw);

// Read messages from a system using SystemContext::message_reader::<InputEvent>().
```

For mode changes during play, update the resource; the terminal is switched on
the next `PreInput` pass:

```rust,ignore
app.world_mut()
    .resource_mut::<InputSettings>()
    .unwrap()
    .set_mode(InputMode::Line);
```

`TerminalInput` owns raw-mode state and requests Kitty keyboard enhancement
flags and bracketed paste through crossterm when raw mode starts. Unsupported
terminals fall back to their ordinary crossterm key events. A maximum of 256 terminal events are
consumed per tick so a sustained input stream cannot monopolize an update.
Call `TerminalInput::shutdown()` for explicit restoration; its `Drop`
implementation also attempts to restore keyboard flags and raw mode.

The last I/O failure is exposed by `TerminalInput::last_error()` or
`TerminalInput::take_error()`. Character keys include both a keyboard event
and a `Text` event when they are not modified by Control or Alt. Raw mode also
maps Ctrl-C to `InputEvent::Quit`. The plugin also handles Ctrl-C process
signals and requests `AppExit`, allowing the terminal modes and screen to be
restored. An input I/O failure is reported and also requests `AppExit` rather
than leaving the application running without input.

When `TerminalRenderPlugin` is installed, shutdown prints the selected input
mode, whether raw mode was restored, the status of Kitty keyboard enhancement
and bracketed paste, Ctrl-C handler availability, and any final input error.
