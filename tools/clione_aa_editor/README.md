# clione_aa_editor

A terminal ASCII-art editor for the image files of the
[Clione](https://github.com/kazanefu/clione) game engine.

## Usage

Install the editor and open a file:

```sh
cargo install clione_aa_editor
clione-aa-editor assets/ship.climage --width 10 --height 5
```

Or run it from the workspace:

```sh
cargo run -p clione_aa_editor -- assets/ship.climage --width 10 --height 5
```

If the file does not exist, a transparent canvas is created and saved immediately, along
with missing directories. The extension selects the format:

| Extension | Format |
| --- | --- |
| `.climage` (default) | RON text |
| `.bclimg` | Run-length encoded binary |

| Option | Meaning | Default |
| --- | --- | --- |
| `--width N`, `--height N` | Canvas size of a new file; existing files keep their size | 32x16 |
| `--frame-width N` | Width of the editor in the terminal | 80 |
| `--frame-height N` | Height of the editor in the terminal, at least 6 | Image height + 5, up to 24 |
| `--help` | Show the usage | |

An image can have up to 65,536 cells and the frame up to 131,072. For an atlas, only the
current image is shown and edited.

## Screen

The second row shows the file, the image and frame sizes, the mode, and the zero-based
positions of the cursor and the view. Images that are larger than the frame scroll with the
cursor.

## Keys

| Key | Action |
| --- | --- |
| Arrow keys | Move the cursor |
| Ctrl+Arrow keys | Scroll the view without moving the cursor |
| Enter | Move to the start of the next row |
| Ctrl+M | Switch between Text, Foreground, and Background mode |
| Ctrl+P | Open the command prompt; Escape closes it |
| Ctrl+Z / Ctrl+Y | Undo / redo, up to 100 steps |
| Ctrl+S | Save |
| Ctrl+Q | Quit; press again to discard unsaved changes |
| Ctrl+L | Clear the status line |
| F1 or Ctrl+H | Toggle help |

In Text mode:

| Key | Action |
| --- | --- |
| Printable keys | Write a glyph and advance |
| Backspace | Move back and clear that glyph |
| Delete | Clear the glyph under the cursor |

In Foreground and Background mode, these keys change the color of the current cell:

| Key | Action |
| --- | --- |
| `d` | Use the default color |
| `t` | Make the color transparent |
| `[` / `]` | Select the previous / next indexed color |

Some terminals send Enter for Ctrl+M. Use the `mode` command there.

## Commands

Press Ctrl+P, type a command, and press Enter.

| Command | Action |
| --- | --- |
| `save` | Save the file |
| `quit`, `quit!` | Quit; `quit!` discards unsaved changes |
| `undo`, `redo` | Undo or redo a change |
| `clear` | Make the whole canvas transparent |
| `resize WIDTH HEIGHT` | Change the canvas size, keeping the top-left part |
| `mode text\|fg\|bg` | Switch the mode |
| `fg COLOR`, `bg COLOR` | Set the color of the current cell |
| `format ron\|binary` | Change the format and file extension |
| `help` | Toggle help |

`COLOR` is `default`, `transparent`, `indexed N`, or `rgb R G B`, with numbers from 0 to
255. For example, `fg rgb 255 80 20`.

After `format`, the next save writes a new file. The previous file is left unchanged.

## License

Licensed under either of the [Apache License, Version 2.0] or the [MIT license], at
your option.

[Apache License, Version 2.0]: https://github.com/kazanefu/clione/blob/main/LICENSE-APACHE
[MIT license]: https://github.com/kazanefu/clione/blob/main/LICENSE-MIT
