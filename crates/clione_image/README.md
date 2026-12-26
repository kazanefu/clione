# clione_image

Loads and saves the images of the Clione game engine, including colors, transparent
cells, and image atlases.

Part of the [Clione](https://github.com/kazanefu/clione) game engine. The `clione`
crate re-exports this one.

| Format | Usual extension | Use |
|---|---|---|
| RON | `.climage` | Readable text that can be edited and compared |
| Binary | `.bclimg` | Compact files with run-length encoded cells |

```rust,no_run
use clione_image::{load_ron, save_ron};
use clione_render::{Image, ImageSource};

let source = ImageSource::Single(Image::from_raw_text("Hi!"));
save_ron("assets/title.climage", &source)?;
let loaded = load_ron("assets/title.climage")?;
# Ok::<(), clione_image::ImageSourceFileError>(())
```

`save_binary` and `load_binary` do the same for the binary format. To embed images in the
program, convert strings or bytes with `from_ron` and `from_binary`; `to_ron` and
`to_binary` are the reverse.

File functions return `ImageSourceFileError`, which distinguishes I/O errors from invalid
data. Loading does not check whether the number of cells matches the image size.

The [`clione_aa_editor`](https://crates.io/crates/clione_aa_editor) tool creates and edits
both formats in the terminal.

## Binary format

All integers are little-endian. A file consists of a header followed by runs of identical
cells.

| Header field | Type |
|---|---|
| Signature `CLIONIMG` | 8 bytes |
| Version, currently `1` | `u8` |
| Kind: `0` single image, `1` atlas | `u8` |
| Image width and height | `u16`, `u16` |
| Total number of cells | `u64` |
| Current image index, only for an atlas | `u64` |

| Run field | Type |
|---|---|
| Number of repetitions | `u64` |
| Unicode scalar value of the glyph, `u32::MAX` for none | `u32` |
| Foreground color | color |
| Background color | color |

| Color | Bytes |
|---|---|
| Default | `0` |
| Indexed | `1`, index |
| RGB | `2`, red, green, blue |
| Transparent | `3` |

Files with an unknown version are rejected.

## License

Licensed under either of the [Apache License, Version 2.0] or the [MIT license], at
your option.

[Apache License, Version 2.0]: https://github.com/kazanefu/clione/blob/main/LICENSE-APACHE
[MIT license]: https://github.com/kazanefu/clione/blob/main/LICENSE-MIT
