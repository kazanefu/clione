# clione_image

Serialize and deserialize Clione `ImageSource` values as RON, including
single-cell images, image atlases, glyphs, colors, and transparent cells.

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
RON string. File operations return `ImageSourceFileError`, distinguishing I/O
errors from serialization and deserialization errors. The RON representation
preserves an atlas's current index and each cell's foreground/background color.
