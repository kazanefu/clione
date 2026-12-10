# clione_aa_editor

A terminal ASCII-art editor for Clione `ImageSource` assets. It uses Clione's
default input and rendering plugins and stores images as RON in `.climage`
files.

Install the published binary with:

```text
cargo install clione_aa_editor
```

Then launch it with:

```text
clione-aa-editor assets/ship.climage --width 10 --height 5
```

Or run it from the workspace:

```text
cargo run -p clione_aa_editor -- assets/ship.climage --width 10 --height 5
```

If the file does not exist, the editor creates and saves a blank canvas
immediately. New files default to 32x16. Existing files retain the dimensions
stored in the image. `--hight` is accepted as an alias for `--height`.

| Key | Action |
| --- | --- |
| Arrow keys | Move the cell cursor |
| Printable keys | Write a glyph in Text mode |
| Backspace / Delete | Clear the current glyph |
| Ctrl+M | Cycle Text, Foreground, and Background modes |
| `d`, `t`, `[` / `]` | Set Default/Transparent or cycle indexed color in a color mode |
| Ctrl+P | Open the command prompt |
| Ctrl+S | Save |
| Ctrl+Q | Quit; press again to discard unsaved changes |
| Ctrl+Z / Ctrl+Y | Undo / redo |
| Ctrl+L | Clear the command/status line |
| F1 | Toggle help |

Commands include `save`, `undo`, `redo`, `clear`, `mode text|fg|bg`, and color
assignments such as `fg rgb 255 80 20`, `bg indexed 42`, `fg default`, and
`bg transparent`. To enter an RGB color, press Ctrl+P, type `fg rgb R G B` or
`bg rgb R G B`, then press Enter. Each channel is a decimal value from 0 to 255.
The two instruction rows at the bottom wrap to the available editor width.
