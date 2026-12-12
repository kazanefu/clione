# clione_image

Serialize and deserialize Clione `ImageSource` values as RON or as a compact
versioned binary format with run-length encoded cells, including single-cell
images, image atlases, glyphs, colors, and transparent cells.

Add `clione_image` and `clione_render` to your dependencies:

```toml
[dependencies]
clione_image = "0.1.12"
clione_render = "0.1.12"
```

```rust,no_run
use clione_image::{load_ron, save_ron};
use clione_render::{Image, ImageSource};

let source = ImageSource::Single(Image::from_raw_text("Hi!"));
save_ron("assets/title.ron", &source)?;
let loaded = load_ron("assets/title.ron")?;
# Ok::<(), clione_image::ImageSourceFileError>(())
```

Use `to_ron` and `from_ron` to convert between an image source and an in-memory
RON string, or `to_binary` and `from_binary` for the binary format. The binary
format stores consecutive identical cells as a run length and includes a
signature and version byte for forward compatibility. Both formats preserve an
atlas's current index and every cell's glyph and foreground/background color.
File operations return `ImageSourceFileError`, distinguishing I/O errors from
format-specific serialization and deserialization errors.

The binary file starts with the 8-byte `CLIONIMG` signature, a version byte,
source-kind byte, `u16` little-endian width/height, `u64` little-endian cell
count, and (for atlases) a `u64` little-endian frame index. Each run stores a
`u64` little-endian run length, a `u32` Unicode scalar (`u32::MAX` means no
glyph), and foreground/background colors. Color tags are `0` for default, `1`
plus one byte for indexed, `2` plus three bytes for RGB, and `3` for
transparent. The format is versioned; incompatible future layouts will use a
new version.
