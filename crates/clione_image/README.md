# clione_image

Serialize and deserialize `clione_render::ImageSource` values as RON.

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
errors from serialization and deserialization errors.
