# clione_input

Keyboard and text input state for the Clione game engine.

Part of the [Clione](https://github.com/kazanefu/clione) game engine. `clione::DefaultPlugin`
includes this plugin.

`InputPlugin` turns `InputEvent` messages into resources that systems can query:

- `KeyboardInput` tells which keys are held, were just pressed, or were just released.
- `TextInput` contains the text typed or pasted in the current tick.
- `InputSettings` selects the input mode and lists the detected terminal features.

```rust
use clione_core::{
    App, ButtonState, InputEvent, Key, KeyboardEvent, KeyboardModifiers, ScheduleStage,
    SystemContext,
};
use clione_input::{InputPlugin, KeyboardInput};

let mut app = App::new();
app.add_plugins(InputPlugin);
app.add_systems(ScheduleStage::Update, |context: &mut SystemContext| {
    let input = context.resource::<KeyboardInput>().unwrap();
    assert!(input.just_pressed(Key::Char(' ')));
});

// Input sources send events. Tests can do the same.
app.world_mut().send_message(InputEvent::Keyboard(KeyboardEvent {
    key: Key::Char(' '),
    key_code: None,
    modifiers: KeyboardModifiers::default(),
    state: ButtonState::Pressed,
}));
app.update();
```

This crate does not read the terminal. Add `TerminalInputPlugin` from
`clione_terminal`, or send `InputEvent` messages from another source.

## Keys

Keys are identified by `Key`, the logical key, or by `KeyCode`. The terminal backend
provides no key codes for characters, so use `Key::Char` for them. `Key::Char('a')` and
`Key::Char('A')` are different keys.

Not every terminal reports key releases. Without them, `pressed` stays true after the
first press. `InputSettings::capabilities` tells what is known about the terminal;
`just_pressed` works everywhere.

## License

Licensed under either of the [Apache License, Version 2.0] or the [MIT license], at
your option.

[Apache License, Version 2.0]: https://github.com/kazanefu/clione/blob/main/LICENSE-APACHE
[MIT license]: https://github.com/kazanefu/clione/blob/main/LICENSE-MIT
