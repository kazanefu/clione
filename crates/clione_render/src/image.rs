use clione_core::*;

/// A rectangular picture made of cells.
///
/// ```
/// use clione_render::Image;
///
/// let image = Image::from_raw_text(" ^ \n/|\\");
/// assert_eq!((image.size.width, image.size.height), (3, 2));
/// ```
#[derive(Debug, Clone, Default)]
pub struct Image {
    /// The width and height in cells.
    pub size: Size,
    /// The cells, row by row.
    pub cells: Vec<Cell>,
}

impl Image {
    /// Creates an image from text, using one row per line.
    ///
    /// Every character becomes one cell with default colors, so use characters
    /// that are one column wide. Spaces are opaque. Shorter lines are padded with
    /// transparent cells to match the longest line.
    pub fn from_raw_text(text: &str) -> Self {
        let lines: Vec<&str> = text.lines().collect();
        let height = lines.len() as u16;
        let width = lines
            .iter()
            .map(|line| line.chars().count())
            .max()
            .unwrap_or(0) as u16;

        let mut cells = Vec::with_capacity(usize::from(width) * usize::from(height));
        for line in lines {
            for ch in line.chars() {
                cells.push(Cell::new(ch));
            }
            // Pad shorter lines to the image width.
            for _ in line.chars().count()..width as usize {
                cells.push(Cell::transparent());
            }
        }

        Self {
            size: Size { width, height },
            cells,
        }
    }
}

/// Several equally sized images, such as animation frames, stored one after another.
///
/// [`Sprite::atlas_index`](crate::Sprite::atlas_index) selects the image that a
/// sprite shows. The [`index`](Self::index) of the atlas itself does not affect
/// sprites.
#[derive(Debug, Clone, Default)]
pub struct ImageAtlas {
    /// The current image, as used by [`ImageAtlas::current_cells`].
    pub index: usize,
    /// The size of each image in the atlas, in cells.
    pub size: Size,
    /// The cells of all images, one image after another and each row by row.
    pub cells: Vec<Cell>,
}

impl ImageAtlas {
    /// Creates an atlas from pre-packed cells.
    ///
    /// `cells` should contain a whole number of images of `size`.
    pub fn new(index: usize, size: Size, cells: Vec<Cell>) -> Self {
        Self { index, size, cells }
    }

    /// Creates an atlas that contains one image.
    pub fn from_image(index: usize, image: &Image) -> Self {
        Self {
            index,
            size: image.size,
            cells: image.cells.clone(),
        }
    }

    /// Adds an image to the end of the atlas.
    ///
    /// An atlas without cells takes over the size of the image.
    ///
    /// # Panics
    ///
    /// Panics if the size of the image differs from the existing images.
    pub fn add_image(&mut self, image: &Image) {
        if self.cells.is_empty() {
            self.size = image.size;
        } else {
            assert_eq!(
                self.size, image.size,
                "all images in an atlas must have the same size"
            );
        }
        self.cells.extend_from_slice(&image.cells);
    }

    /// Creates an atlas from equally sized images.
    ///
    /// An empty slice creates an empty atlas.
    ///
    /// # Panics
    ///
    /// Panics if the image sizes differ.
    pub fn from_images(index: usize, images: &[Image]) -> Self {
        let Some(first) = images.first() else {
            return Self::new(index, Size::default(), Vec::new());
        };
        let mut atlas = Self::new(index, first.size, Vec::new());
        for image in images {
            atlas.add_image(image);
        }
        atlas
    }

    /// Returns the cells of the image at `index`, or `None` if it is out of range.
    pub fn cells_at(&self, index: usize) -> Option<&[Cell]> {
        let image_size = usize::from(self.size.width) * usize::from(self.size.height);
        if image_size == 0 {
            return None;
        }
        let image_count = self.cells.len() / image_size;
        if index >= image_count {
            return None;
        }
        let start = index * image_size;
        let end = start + image_size;
        Some(&self.cells[start..end])
    }

    /// Returns the cells of the image at the current index, or `None` if it is out
    /// of range.
    pub fn current_cells(&self) -> Option<&[Cell]> {
        self.cells_at(self.index)
    }

    /// Moves the current index to the next image, wrapping to the first after the
    /// last.
    ///
    /// Does nothing if the atlas contains no complete images.
    pub fn step_index(&mut self) {
        let image_size = usize::from(self.size.width) * usize::from(self.size.height);
        if image_size == 0 {
            return;
        }
        let image_count = self.cells.len() / image_size;
        if image_count == 0 {
            return;
        }
        self.index = if self.index >= image_count - 1 {
            0
        } else {
            self.index + 1
        };
    }

    /// Moves the current index to the previous image, wrapping to the last before
    /// the first.
    ///
    /// Does nothing if the atlas contains no complete images.
    pub fn back_index(&mut self) {
        let image_size = usize::from(self.size.width) * usize::from(self.size.height);
        if image_size == 0 {
            return;
        }
        let image_count = self.cells.len() / image_size;
        if image_count == 0 {
            return;
        }
        if self.index == 0 || self.index >= image_count {
            self.index = image_count - 1;
        } else {
            self.index -= 1;
        }
    }

    /// Iterates over the cells of every complete image.
    pub fn iter(&self) -> impl Iterator<Item = &[Cell]> {
        let image_size = usize::from(self.size.width) * usize::from(self.size.height);
        let image_count = if image_size == 0 {
            0
        } else {
            self.cells.len() / image_size
        };
        (0..image_count).map(move |i| self.cells_at(i).unwrap())
    }
}

/// Either a single image or an atlas. This is the asset type shown by
/// [`Sprite`](crate::Sprite).
#[derive(Debug, Clone)]
pub enum ImageSource {
    /// A single image.
    Single(Image),
    /// Several images of the same size.
    Atlas(ImageAtlas),
}

impl Default for ImageSource {
    fn default() -> Self {
        Self::Single(Image::default())
    }
}

impl ImageSource {
    /// Returns the size of one image in cells.
    pub fn size(&self) -> Size {
        match self {
            ImageSource::Single(image) => image.size,
            ImageSource::Atlas(atlas) => atlas.size,
        }
    }

    /// Returns the cells of the single image or of the current image in the atlas.
    pub fn cells(&self) -> Option<&[Cell]> {
        match self {
            ImageSource::Single(image) => Some(&image.cells),
            ImageSource::Atlas(atlas) => atlas.current_cells(),
        }
    }

    /// Returns the cells of the image at `index`, or `None` if it is out of range.
    ///
    /// A single image has index 0.
    pub fn cells_at(&self, index: usize) -> Option<&[Cell]> {
        match self {
            ImageSource::Single(image) => {
                if index == 0 {
                    Some(&image.cells)
                } else {
                    None
                }
            }
            ImageSource::Atlas(atlas) => atlas.cells_at(index),
        }
    }
}
