# clione_aa_editor

A terminal ASCII-art editor for Clione `ImageSource` assets. It uses Clione's
default input and rendering plugins and stores images as RON in `.climage` or
run-length encoded binary in `.bclimg` files.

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

Set the terminal output frame size independently from the image canvas with
`--frame-width` and `--frame-height`:

```text
clione-aa-editor assets/ship.climage --frame-width 100 --frame-height 30
```

If the file does not exist, the editor creates and saves a blank canvas
immediately. New files default to 32x16. Existing files retain the dimensions
stored in the image. The frame defaults to 80 columns and an image-fitted
height (up to 24 rows); custom dimensions are bounded to 131072 total cells and
must be at least 6 rows tall. Large images use a scrollable viewport. The file
information row shows image/frame sizes and the zero-based cursor and camera
(viewport top-left) coordinates. `--hight` is accepted as an alias for
`--height`. Moving the cursor scrolls the viewport as needed; Ctrl+Arrow pans
it independently.

| Key | Action |
| --- | --- |
| Arrow keys | Move the cell cursor |
| Ctrl+Arrow keys | Pan the camera by one cell |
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
`bg transparent`. Use `resize WIDTH HEIGHT` to change the canvas while editing;
the overlapping top-left area is preserved, new cells are transparent, and
undo/redo restores previous dimensions. Use `format ron` or `format binary` to
switch the output format during editing. This changes the output extension to
`.climage` or `.bclimg` and marks the document modified; Ctrl+S writes the
current image to the new path without immediately modifying the previous file.
To enter an RGB color, press Ctrl+P, type `fg rgb R G B` or `bg rgb R G B`,
then press Enter. Each channel is a decimal value from 0 to 255. The two
instruction rows at the bottom wrap to the available editor width.
