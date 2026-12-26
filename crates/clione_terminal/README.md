# clione_terminal

Terminal input and output for the Clione game engine, built on
[crossterm](https://crates.io/crates/crossterm).

Part of the [Clione](https://github.com/kazanefu/clione) game engine. `clione::DefaultPlugin`
includes both plugins.

```rust,no_run
use clione_core::{App, OutputFrame, Size};
use clione_input::InputPlugin;
use clione_terminal::{TerminalInputPlugin, TerminalRenderPlugin};

let mut app = App::new();
app.insert_resource(OutputFrame::new(Size::new(80, 24)));
app.add_plugins(InputPlugin)
    .add_plugins(TerminalInputPlugin)
    .add_plugins(TerminalRenderPlugin);
app.run();
```

## Output

`TerminalRenderPlugin` displays the `OutputFrame` resource, which
`clione_render::DefaultRenderPlugin` normally provides. Adding the plugin switches to the
alternate screen, hides the cursor, and disables line wrapping. After the first frame,
only cells that changed are written.

- Frames are written on a separate thread. If the terminal is slower than the game, frames
  are skipped, and the latest one is always shown. The `TerminalOutput` resource controls
  the thread.
- Every frame is a synchronized update, so terminals that support it show no tearing.
- Cells outside the terminal are not written, and a resized terminal is redrawn.
- Characters that are two columns wide cover the next cell, which must have no glyph or
  `Cell::WIDE_TAIL`.
- Panic messages are printed after the terminal is restored, so they stay readable.

`terminal_size` returns the size of the terminal, for example for the output frame.

`TerminalRenderer` can also be used on its own with any `std::io::Write`.

## Input

`TerminalInputPlugin` polls the terminal in every `PreInput` stage without blocking and
sends `InputEvent` messages. Add `clione_input::InputPlugin` before it to get the
`KeyboardInput`, `MouseInput`, and `TextInput` resources.

- A typed character produces a keyboard event and, unless Control or Alt is held, a
  `Text` event.
- At most 256 terminal events are handled per tick, so sustained input cannot block the
  game.
- The mouse is reported while `InputSettings::mouse_capture` is enabled.
- Focus changes are reported, and held keys are released when the focus is lost.
- Kitty keyboard enhancement and bracketed paste are requested when raw mode starts.
  Terminals without them still report ordinary key events. The terminal does not confirm
  the request, so `capabilities.key_code` in `InputSettings` may be too optimistic.
  `capabilities.key_release` is reliable: outside Windows, it is `Unknown` until the first
  release arrives.

### Input modes

`InputMode::Raw` is the default. `InputMode::Line` restores the ordinary terminal mode,
but reading lines is not implemented yet, so it produces no events. The mode can be
changed while the game is running and takes effect in the next `PreInput` stage:

```rust
use clione_core::App;
use clione_input::{InputMode, InputSettings};

fn use_line_mode(app: &mut App) {
    app.world_mut()
        .resource_mut::<InputSettings>()
        .unwrap()
        .set_mode(InputMode::Line);
}
```

### Ctrl-C and errors

In raw mode, Ctrl-C is an ordinary key that additionally sends `InputEvent::Quit`. The
game decides what to do, for example by checking `KeyboardInput::quit_requested`. If
Ctrl-C arrives as a process signal instead, the plugin also requests `AppExit` so that
the terminal is restored.

A failure to read input requests `AppExit` as well. The error is available from
`TerminalInput::last_error` and `TerminalInput::take_error`.

## Restoring the terminal

The terminal is restored when `App::run` returns, and also when the resources are
dropped. After restoring the screen, the render plugin prints a one-line input status to
standard error: the input mode, the state of each terminal feature, and the last error.

## License

Licensed under either of the [Apache License, Version 2.0] or the [MIT license], at
your option.

[Apache License, Version 2.0]: https://github.com/kazanefu/clione/blob/main/LICENSE-APACHE
[MIT license]: https://github.com/kazanefu/clione/blob/main/LICENSE-MIT
