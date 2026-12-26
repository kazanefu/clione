# clione_audio

Audio playback for the Clione game engine, built on
[rodio](https://crates.io/crates/rodio).

Part of the [Clione](https://github.com/kazanefu/clione) game engine. It is not
included in the `clione` crate, so add both to your dependencies.

WAV, Ogg Vorbis, FLAC, and MP3 files are supported, as well as raw samples
created with `AudioSource::from_samples`.

```rust,no_run
use clione_audio::{AudioPlayer, AudioPlugin, AudioSource};
use clione_core::{App, Assets};

let mut app = App::new();
app.add_plugins(AudioPlugin);

let assets = app
    .world_mut()
    .resource_mut::<Assets<&'static str, AudioSource>>()
    .unwrap();
assets.insert("music", AudioSource::load("music.ogg").unwrap());
let music = assets.get(&"music").unwrap();

let entity = app.world_mut().spawn();
app.world_mut()
    .insert(entity, AudioPlayer::new(music).with_looped(true).with_volume(0.5));
app.run();
```

`AudioPlugin` is not part of `clione::DefaultPlugin`; add it next to it.

## Playing sounds

- Insert an `AudioPlayer` component for sounds that need control while playing.
  Changing its `volume`, `speed`, `looped`, or `paused` field affects the
  current playback, `restart()` plays it from the beginning, and removing the
  component or despawning the entity stops it.
- Send a `PlaySound` message for short sound effects that may overlap.

When an `AudioPlayer` reaches its end, an `AudioFinished` message is sent and its
`on_finish` action keeps the component, removes it, or despawns the entity.
`AudioSettings` controls the master volume and mute for every sound.

Sounds are updated in the `PostUpdate` stage, in `AudioSet`.

## Output device

If no output device can be opened, the plugin falls back to a silent output on
which sounds still advance and finish. Check `AudioOutput::is_silent()` and
`AudioOutput::last_error()` to detect this. The device is only opened at startup;
a device that is disconnected later is not reopened.

For tests, insert `AudioOutput::silent()` before adding `AudioPlugin`.

Building on Linux requires the ALSA development files, such as `libasound2-dev`
on Debian and Ubuntu.

## Example

Run the interactive demo from the repository, optionally with your own music:

```sh
cargo run -p sandbox_audio
cargo run -p sandbox_audio -- path/to/music.ogg
```

## License

Licensed under either of the [Apache License, Version 2.0] or the [MIT license], at
your option.

[Apache License, Version 2.0]: https://github.com/kazanefu/clione/blob/main/LICENSE-APACHE
[MIT license]: https://github.com/kazanefu/clione/blob/main/LICENSE-MIT
